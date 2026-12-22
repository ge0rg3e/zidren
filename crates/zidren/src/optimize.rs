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

pub(crate) fn css(input: &str) -> Result<String> {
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

fn asset_path(field: &str, content: &str, ext: &str) -> String {
    let digest = format!("{:x}", Sha256::digest(content));
    format!("/_zidren/{}-{}.{}", field, &digest[..20], ext)
}

fn asset(
    dir: &Path,
    site: &Site,
    src: &mut String,
    path: &str,
    content: &str,
    mime: &str,
) -> Result<usize> {
    ensure!(
        !site.assets.contains_key(path) && !site.routes.iter().any(|route| route == path),
        "Generated asset conflicts with {path}"
    );
    writeln!(
        src,
        "site.assets.insert({path:?}.into(),({mime:?}.into(),{content:?}.as_bytes().to_vec()));"
    )?;
    gzip(dir, src, path, content.as_bytes())
}

pub(crate) fn uses(
    ops: &[zidren_runtime::Op],
    feature: impl Fn(&zidren_runtime::Op) -> bool + Copy,
) -> bool {
    use zidren_runtime::Op;
    ops.iter().any(|op| {
        feature(op)
            || match op {
                Op::Select { body, .. } => uses(body, feature),
                Op::If(_, yes, no) | Op::Boundary(yes, no) => {
                    uses(yes, feature) || uses(no, feature)
                }
                Op::Each { body, empty, .. } => uses(body, feature) || uses(empty, feature),
                Op::Component(_, _, slots) => slots.iter().any(|(_, body)| uses(body, feature)),
                Op::Slot(_, fallback) => uses(fallback, feature),
                _ => false,
            }
    })
}

fn bindings(site: &Site) -> String {
    runtime_features(&|feature| site.templates.values().any(|ops| uses(ops, feature)))
}

fn runtime_features(active: &dyn Fn(fn(&zidren_runtime::Op) -> bool) -> bool) -> String {
    use zidren_runtime::Op;
    let mut source = include_str!("../../zidren-runtime/src/bindings.js").to_owned();
    if !active(|op| matches!(op, Op::Poll(..))) {
        source = source.replace(
            "const enablePolling = true;",
            "const enablePolling = false;",
        );
    }
    if !active(|op| matches!(op, Op::Live(..))) {
        source = source.replace("const enableLive = true;", "const enableLive = false;");
    }
    if !active(|op| matches!(op, Op::Http(..))) {
        source = source.replace("const enableHttp = true;", "const enableHttp = false;");
    }
    if !active(|op| {
        matches!(
            op,
            Op::Resource(..) | Op::ReactiveResource(..) | Op::Http(..)
        )
    }) {
        source = source.replace(
            "const enableResources = true;",
            "const enableResources = false;",
        );
    }
    if !active(|op| matches!(op, Op::ReactiveResource(..))) {
        source = source.replace(
            "const enableDynamicUrls = true;",
            "const enableDynamicUrls = false;",
        );
    }
    if !active(|op| {
        matches!(
            op,
            Op::Each {
                list: zidren_runtime::Expr::Await(..),
                ..
            }
        )
    }) {
        source = source.replace("const enableAwait = true;", "const enableAwait = false;");
    }
    if !active(|op| matches!(op, Op::Each { .. })) {
        source = source.replace("const enableLists = true;", "const enableLists = false;");
    }
    if !active(|op| matches!(op, Op::CopyTarget(_))) {
        source = source.replace("const enableCopy = true;", "const enableCopy = false;");
    }
    if !active(|op| matches!(op, Op::FocusGroup(_))) {
        source = source.replace(
            "const enableFocusGroups = true;",
            "const enableFocusGroups = false;",
        );
    }
    if !active(|op| matches!(op, Op::Group { .. })) {
        source = source.replace("const enableGroups = true;", "const enableGroups = false;");
    }
    if !active(|op| matches!(op, Op::Event(name, _) if name.contains([':', '|']))) {
        source = source.replace(
            "const enableEventFilters = true;",
            "const enableEventFilters = false;",
        );
    }
    source
}

pub(crate) fn static_runtime(site: &Site, route: &str) -> Result<(String, String)> {
    fn required(site: &Site, key: &str, feature: fn(&zidren_runtime::Op) -> bool) -> bool {
        uses(&site.templates[key], |op| {
            feature(op)
                || matches!(op,zidren_runtime::Op::Component(name,..) if required(site,name,feature))
        })
    }
    let source = runtime_features(&|feature| {
        required(site, route, feature)
            || site
                .layouts
                .get(route)
                .into_iter()
                .flatten()
                .any(|key| required(site, key, feature))
    });
    runtime_bundle(source)
}

pub(crate) fn dynamic_runtime(site: &Site) -> Result<(String, String)> {
    runtime_bundle(bindings(site))
}

fn runtime_bundle(source: String) -> Result<(String, String)> {
    let source = format!("{source}\nexport {{mount,start}};");
    let output = javascript(&source, true).context("Cannot optimize static runtime")?;
    Ok((asset_path("runtime", &output, "js"), output))
}

pub fn frontend(dir: &Path, site: &Site, native: bool, src: &mut String) -> Result<()> {
    let bindings = bindings(site);
    let actions = include_str!("../../zidren-runtime/src/actions.js");
    let without_uploads;
    let actions = if site.upload_routes.is_empty() {
        without_uploads = actions.replace(
            "const enableUploads = true;",
            "const enableUploads = false;",
        );
        &without_uploads
    } else {
        actions
    };
    let without_stripe;
    let actions = if site.auth_routes.values().any(|names| {
        names.contains("stripe.checkout")
            || names.contains("stripe.portal")
            || names.contains("stripe.change_plan")
            || names.contains("stripe.invoice")
            || names.contains("stripe.invoice_pdf")
    }) {
        actions
    } else {
        without_stripe =
            actions.replace("const enableStripe = true;", "const enableStripe = false;");
        &without_stripe
    };
    let stripped;
    let actions = if site.auth_routes.values().any(|names| {
        names.contains("auth.register_passkey") || names.contains("auth.sign_in_passkey")
    }) {
        actions
    } else {
        stripped = actions.replace(
            "const enablePasskeys = true;",
            "const enablePasskeys = false;",
        );
        &stripped
    };
    let navigation = include_str!("../../zidren-runtime/src/navigation.js");
    // All pages in a client-routed application share one module. A static
    // entry page can later visit a page with bindings and server actions.
    let mut bundles = vec![("runtime", "", "")];
    if site.navigation {
        bundles[0] = ("runtime", if native { actions } else { "" }, navigation);
    } else if native {
        bundles.push(("actions_runtime", actions, ""));
    }
    let exports = if site
        .render_modes
        .values()
        .any(|mode| *mode == zidren_runtime::RenderMode::Client)
    {
        "mount,start"
    } else {
        "mount"
    };
    for (field, extra, router) in bundles {
        let source = format!("{bindings}\n{extra}\n{router}\nexport {{{exports}}};");
        let output = javascript(&source, true).context("Cannot optimize Zidren runtime")?;
        let path = asset_path(field, &output, "js");
        let sent = asset(dir, site, src, &path, &output, "text/javascript")?;
        writeln!(src, "site.{field}=Some({path:?}.into());")?;
        println!(
            "  {field}  {} -> {} bytes ({sent} over gzip)",
            source.len(),
            output.len()
        );
    }
    let mut emitted = std::collections::BTreeSet::new();
    let global = String::new();
    let fallback = (!site.styles.is_empty()).then_some((&global, &site.styles));
    for (route, styles) in site.route_styles.iter().chain(fallback) {
        let output = css(styles).with_context(|| format!("Cannot optimize styles for {route}"))?;
        if output.is_empty() {
            continue;
        }
        // Relative URLs in inline styles resolve against the document path.
        let relative = output.to_ascii_lowercase().split("url(").skip(1).any(|s| {
            let url = s.trim_start_matches(['\'', '"']);
            !url.starts_with('/') && !url.starts_with("https:") && !url.starts_with("data:")
        });
        if relative || !site.styles.is_empty() {
            ensure!(
                !output.to_ascii_lowercase().contains("</style"),
                "Unsafe inline style"
            );
            if route.is_empty() {
                writeln!(src, "site.styles={output:?}.into();")?;
            } else {
                writeln!(
                    src,
                    "site.route_styles.insert({route:?}.into(),{output:?}.into());"
                )?;
            }
            println!("  styles {route}  {} bytes inline", output.len());
            continue;
        }
        let path = asset_path("stylesheet", &output, "css");
        if emitted.insert(path.clone()) {
            let sent = asset(dir, site, src, &path, &output, "text/css")?;
            writeln!(src, "site.immutable_assets.insert({path:?}.into());")?;
            println!(
                "  styles {route}  {} -> {} bytes ({sent} over gzip)",
                styles.len(),
                output.len()
            );
        }
        if route.is_empty() {
            writeln!(src, "site.stylesheet=Some({path:?}.into());")?;
        } else {
            writeln!(
                src,
                "site.route_stylesheets.insert({route:?}.into(),{path:?}.into());"
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn prune_unused_uploads_from_release_runtime() {
        let actions = include_str!("../../zidren-runtime/src/actions.js").replace(
            "const enableUploads = true;",
            "const enableUploads = false;",
        );
        let output = javascript(&actions, true).unwrap();
        for marker in [
            "XMLHttpRequest",
            "data-dropzone",
            "createObjectURL",
            "data-progress",
        ] {
            assert!(!output.contains(marker), "retained {marker}");
        }
    }

    #[test]
    fn prune_unused_event_filters_from_release_runtime() {
        let output = javascript(
            &format!("{}\nexport {{mount}};", bindings(&Site::default())),
            true,
        )
        .unwrap();
        assert!(!output.contains("isComposing") && !output.contains("noRepeat"));
    }

    #[test]
    fn static_requests_skip_url_interpolation_and_await_branches() {
        let mut site = Site::default();
        site.templates.insert(
            "page".into(),
            vec![zidren_runtime::Op::Resource(
                "items".into(),
                "/api/items".into(),
                false,
                30,
            )],
        );
        let output = javascript(&format!("{}\nexport {{mount}};", bindings(&site)), true).unwrap();
        assert!(output.contains("Request failed"));
        assert!(!output.contains("Invalid resource parameter"));
        assert!(!output.contains("encodeURIComponent"));
        assert!(!output.contains("no-referrer"));
        assert!(!output.contains("setInterval"));
        assert!(!output.contains("\"await\""));
    }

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
