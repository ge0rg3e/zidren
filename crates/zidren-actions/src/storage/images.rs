use crate::{Result, Upload, invalid};
use image::{DynamicImage, ImageDecoder, ImageEncoder, ImageReader, codecs::avif::AvifEncoder};
use std::io::Cursor;

#[derive(Clone, Copy)]
pub enum ImageFormat {
    WebP,
    Avif,
}

pub(super) fn convert(
    file: &Upload,
    side: u32,
    format: ImageFormat,
) -> Result<(String, &'static str, Vec<u8>)> {
    if !(1..=1600).contains(&side) {
        return Err(invalid("Choose an image size between 1 and 1600."));
    }
    let bad = || invalid("Choose a valid PNG, JPEG or WebP image up to 12 megapixels.");
    let input = image::guess_format(file.bytes()).map_err(|_| bad())?;
    if !matches!(
        input,
        image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP
    ) {
        return Err(bad());
    }
    let mut reader = ImageReader::with_format(Cursor::new(file.bytes()), input);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| bad())?;
    let (w, h) = decoder.dimensions();
    if !(1..=12_000_000).contains(&(u64::from(w) * u64::from(h)))
        || decoder.total_bytes() > 48 * 1024 * 1024
    {
        return Err(bad());
    }
    let orientation = decoder.orientation().map_err(|_| bad())?;
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| bad())?;
    img.apply_orientation(orientation);
    if w.max(h) > side {
        img = img.resize(side, side, image::imageops::FilterType::Triangle);
    }
    let pixels = img.into_rgba8();
    let mut out = Vec::new();
    let (ext, mime) = match format {
        ImageFormat::WebP => {
            image::codecs::webp::WebPEncoder::new_lossless(&mut out)
                .write_image(
                    &pixels,
                    pixels.width(),
                    pixels.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|_| bad())?;
            ("webp", "image/webp")
        }
        ImageFormat::Avif => {
            AvifEncoder::new_with_speed_quality(&mut out, 10, 78)
                .with_num_threads(Some(2))
                .write_image(
                    &pixels,
                    pixels.width(),
                    pixels.height(),
                    image::ExtendedColorType::Rgba8,
                )
                .map_err(|_| bad())?;
            ("avif", "image/avif")
        }
    };
    let stem = file
        .name()
        .rsplit_once('.')
        .map_or(file.name(), |(name, _)| name);
    Ok((format!("{stem}.{ext}"), mime, out))
}
