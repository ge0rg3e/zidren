use anyhow::{Result, ensure};
use image::{
    DynamicImage, ImageDecoder, ImageEncoder, ImageReader, codecs::avif::AvifEncoder,
    codecs::webp::WebPEncoder,
};
use sha2::{Digest, Sha256};
use std::path::Path;
use zidren_server::Site;

pub fn component(path: &Path, name: &str, site: &mut Site) -> Result<String> {
    let mut reader = ImageReader::open(path)?;
    ensure!(
        matches!(
            reader.format(),
            Some(image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP)
        ),
        "Expected PNG, JPEG or WebP"
    );
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    ensure!(
        (1..=12_000_000).contains(&(u64::from(w) * u64::from(h))),
        "Expected an image up to 12 megapixels"
    );
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let width = image.width();
    let height = image.height();
    let max = width.min(1920);
    let mut avif = Vec::new();
    let mut webp = Vec::new();
    let mut src = String::new();
    for w in [320, 640, 960, 1280, 1600]
        .into_iter()
        .filter(|w| *w < max)
        .chain([max])
    {
        let pixels = image
            .resize(w, height, image::imageops::FilterType::Lanczos3)
            .into_rgba8();
        let h = pixels.height();
        for (ext, set) in [("webp", &mut webp), ("avif", &mut avif)] {
            let mut bytes = Vec::new();
            let color = image::ExtendedColorType::Rgba8;
            if ext == "webp" {
                WebPEncoder::new_lossless(&mut bytes).write_image(&pixels, w, h, color)?;
            } else {
                AvifEncoder::new_with_speed_quality(&mut bytes, 8, 78)
                    .with_num_threads(Some(2))
                    .write_image(&pixels, w, h, color)?;
            }
            let hash = format!("{:x}", Sha256::digest(&bytes));
            let url = format!("/_zidren/{name}-{w}-{}.{ext}", &hash[..16]);
            if ext == "webp" {
                src = url.clone();
            }
            set.push(format!("{url} {w}w"));
            site.assets.insert(url, (format!("image/{ext}"), bytes));
        }
    }
    Ok(format!(
        r#"<script>
prop alt
prop sizes = "100vw"
</script>
<picture><source type="image/avif" srcset="{}" sizes={{sizes}} /><img src="{src}" srcset="{}" sizes={{sizes}} width="{width}" height="{height}" alt={{alt}} /></picture>"#,
        avif.join(", "),
        webp.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn responsive_component_uses_real_widths_without_upscaling() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("app/routes")).unwrap();
        fs::create_dir_all(root.join("app/images")).unwrap();
        fs::write(root.join("zidren.toml"), "name='demo'").unwrap();
        fs::write(
            root.join("app/routes/page.zidren"),
            r#"<Cover alt="View" sizes="50vw" />"#,
        )
        .unwrap();
        DynamicImage::new_rgb8(400, 40)
            .save(root.join("app/images/Cover.png"))
            .unwrap();
        let site = crate::load(root).unwrap();
        let html = site.render("/", &Default::default()).unwrap();
        assert_eq!(site.assets.len(), 4);
        assert_eq!(html.matches("50vw").count(), 2);
        assert!(html.contains("alt=\"View\""));
        for (url, (mime, bytes)) in site.assets {
            let w = if url.contains("-320-") { 320 } else { 400 };
            assert!(html.contains(&format!("{url} {w}w")));
            if mime == "image/webp" {
                let img = image::load_from_memory(&bytes).unwrap();
                assert_eq!((img.width(), img.height()), (w, w / 10));
            } else {
                assert_eq!(mime, "image/avif");
                assert_eq!(&bytes[4..12], b"ftypavif");
            }
        }
    }
}
