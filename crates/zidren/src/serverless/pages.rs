use crate::{Site, optimize};
use anyhow::{Result, ensure};
use std::{fmt::Write, fs, path::Path};
use zidren_compiler::codegen::emit;

/// Freeze the same template instructions used by the native server. The
/// function never needs the compiler, the project tree or a writable disk.
pub(super) fn generate(site: &Site, dir: &Path, src: &mut String) -> Result<()> {
    let patterns: Vec<_> = site.routes.iter().filter(|r| r.contains('[')).collect();
    fs::write(
        dir.join("zidren-pages.json"),
        serde_json::to_vec(&patterns)?,
    )?;
    let (url, js) = optimize::dynamic_runtime(site)?;
    let asset = dir.join("public").join(&url[1..]);
    fs::create_dir_all(asset.parent().unwrap())?;
    if asset.try_exists()? {
        ensure!(
            fs::read(&asset)? == js.as_bytes(),
            "Runtime asset collision at {url}"
        );
    } else {
        fs::write(asset, js)?;
    }
    src.push_str("\nfn build_pages() -> zidren_server::Site {\n");
    src.push_str("#[allow(unused_imports)] use zidren_runtime::{Op, Expr, Value};\n");
    src.push_str("let mut site = zidren_server::Site::default();\n");
    writeln!(
        src,
        "site.runtime=Some({url:?}.into());site.prefetch_public=true;"
    )?;
    writeln!(
        src,
        "site.title={:?}.into();site.hints={:?}.into();site.transition_ms={:?};",
        site.title, site.hints, site.transition_ms
    )?;
    writeln!(
        src,
        "site.seo=zidren_runtime::Seo{{site_url:{:?}.into(),image:{:?}.into(),twitter_card:{:?}.into()}};",
        site.seo.site_url, site.seo.image, site.seo.twitter_card
    )?;
    for (field, json) in [
        ("routes", serde_json::to_string(&site.routes)?),
        ("layouts", serde_json::to_string(&site.layouts)?),
        ("locales", serde_json::to_string(&site.locales)?),
        ("islands", serde_json::to_string(&site.islands)?),
    ] {
        writeln!(src, "site.{field}=serde_json::from_str({json:?}).unwrap();")?;
    }
    writeln!(src, "site.styles={:?}.into();", site.styles)?;
    for route in patterns {
        if let Some(css) = site.route_styles.get(route) {
            writeln!(
                src,
                "site.route_styles.insert({route:?}.into(),{css:?}.into());"
            )?;
        }
        if let Some(mode) = site.render_modes.get(route) {
            writeln!(
                src,
                "site.render_modes.insert({route:?}.into(),zidren_runtime::RenderMode::{mode:?});"
            )?;
        }
    }
    for (name, ops) in &site.templates {
        if !name.starts_with('/') || name.contains('[') {
            writeln!(src, "site.templates.insert({name:?}.into(),{});", emit(ops))?;
        }
    }
    src.push_str("site\n}\n");
    Ok(())
}
