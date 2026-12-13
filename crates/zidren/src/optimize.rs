//! Release-only transforms. The standalone server never parses JS or CSS.
use anyhow::{Context, Result, bail, ensure};
use flate2::{Compression, write::GzEncoder};
use lightningcss::stylesheet::{ParserOptions, PrinterOptions, StyleSheet};
use oxc_allocator::Allocator;
use oxc_codegen::{Codegen, CodegenOptions};
use oxc_minifier::{Minifier, MinifierOptions};
use oxc_parser::Source;
use oxc_span::SourceType;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use std::io::Write as _;
use std::path::Path;
use zidren_server::Site;

fn javascript(input: &str, runtime: bool) -> Result<String> {
    let arena = Allocator::default();
    let kind = if runtime {
        SourceType::mjs()
    } else {
        SourceType::unambiguous()
    };
    let parsed = Source::from_str(input, kind, &arena).parse();
    if let Some(error) = parsed.diagnostics.into_iter().next() {
        bail!("{}", error.render_with_source_code(input));
    }
    let mut program = parsed.program;
    // Public scripts may expose globals to other scripts, so only rename and
    // eliminate unused bindings in the generated, self-contained module.
    let mut options = CodegenOptions::minify();
    options.comments.legal = Default::default();
    let mut generator = Codegen::new().with_options(options);
    if runtime {
        let result = Minifier::new(MinifierOptions::default()).minify(&arena, &mut program);
        generator = generator.with_scoping(result.scoping);
    }
    Ok(generator.build(&program).code)
}

fn css(input: &str) -> Result<String> {
    let mut sheet =
        StyleSheet::parse(input, ParserOptions::default()).map_err(|e| anyhow::anyhow!("{e}"))?;
    sheet
        .minify(Default::default())
        .map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(sheet
        .to_css(PrinterOptions {
            minify: true,
            ..Default::default()
        })?
        .code)
}

pub fn public(path: &str, bytes: &[u8]) -> Result<Vec<u8>> {
    let ext = path
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let result = match ext.as_str() {
        "js" | "mjs" | "cjs" => javascript(std::str::from_utf8(bytes)?, false)?,
        "css" => css(std::str::from_utf8(bytes)?)?,
        _ => return Ok(bytes.to_vec()),
    };
    Ok(result.into_bytes())
}

pub fn gzip(dir: &Path, src: &mut String, path: &str, bytes: &[u8]) -> Result<usize> {
    if bytes.len() < 256 {
        return Ok(bytes.len());
    }
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    let compressed = encoder.finish()?;
    if compressed.len() >= bytes.len() {
        return Ok(bytes.len());
    }
    let file = format!("asset-{:x}.gz", Sha256::digest(bytes));
    super::build::write(&dir.join("src").join(&file), &compressed)?;
    writeln!(
        src,
        "site.gzip.insert({path:?}.into(),include_bytes!({file:?}));"
    )?;
    Ok(compressed.len())
}

fn asset(
    dir: &Path,
    site: &Site,
    src: &mut String,
    field: &str,
    content: &str,
    ext: &str,
) -> Result<usize> {
    let digest = format!("{:x}", Sha256::digest(content));
    let path = format!("/_zidren/{}-{}.{}", field, &digest[..20], ext);
    ensure!(
        !site.assets.contains_key(&path) && !site.routes.contains(&path),
        "Generated asset conflicts with {path}"
    );
    let mime = if ext == "js" {
        "text/javascript"
    } else {
        "text/css"
    };
    writeln!(src, "site.{field}=Some({path:?}.into());")?;
    writeln!(
        src,
        "site.assets.insert({path:?}.into(),({mime:?}.into(),{content:?}.as_bytes().to_vec()));"
    )?;
    gzip(dir, src, &path, content.as_bytes())
}

pub fn frontend(dir: &Path, site: &Site, src: &mut String) -> Result<()> {
    let bindings = include_str!("../../zidren-runtime/src/bindings.js");
    let actions = include_str!("../../zidren-runtime/src/actions.js");
    for (field, extra) in [("runtime", ""), ("actions_runtime", actions)] {
        let source = format!("{bindings}\n{extra}\nexport {{mount}};");
        let output = javascript(&source, true).context("Cannot optimize Zidren runtime")?;
        let sent = asset(dir, site, src, field, &output, "js")?;
        println!(
            "  {field}  {} -> {} bytes ({sent} over gzip)",
            source.len(),
            output.len()
        );
    }
    if !site.styles.is_empty() {
        let output = css(&site.styles).context("Cannot optimize component styles")?;
        println!("  styles  {} -> {} bytes", site.styles.len(), output.len());
        // Relative URLs in inline styles resolve against the document path.
        let relative = output.to_ascii_lowercase().split("url(").skip(1).any(|s| {
            let url = s.trim_start_matches(['\'', '"']);
            !url.starts_with('/') && !url.starts_with("https:") && !url.starts_with("data:")
        });
        if relative {
            ensure!(
                !output.to_ascii_lowercase().contains("</style"),
                "Unsafe inline style"
            );
            writeln!(src, "site.styles={output:?}.into();")?;
        } else {
            let sent = asset(dir, site, src, "stylesheet", &output, "css")?;
            println!("  styles  {sent} bytes over gzip");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_scripts_keep_globals_strings_and_licenses() {
        let js = "/*! license */\nfunction shared() { /* removed */ return 'a   b'; }";
        let result = javascript(js, false).unwrap();
        assert!(
            result.contains("license") && result.contains("shared") && result.contains("a   b")
        );
        assert!(!result.contains("removed"));
        assert!(javascript("let = ;", false).is_err());
    }
    #[test]
    fn styles_preserve_text_and_calc_spaces() {
        let result = css("a::before { content: 'a  b'; width: calc(100% - 1px); }").unwrap();
        assert!(result.contains("a  b") && result.contains("100% - 1px"));
        assert!(!result.contains(" {"));
    }
}
