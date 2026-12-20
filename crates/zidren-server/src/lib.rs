//! Page rendering shared by native HTTP servers and WebAssembly Workers.
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

use std::collections::BTreeMap;
use zidren_router::{Params, resolve};
pub use zidren_runtime::escape as html_text;
use zidren_runtime::{Fragment, ParamsData, Query, RenderMode, Renderer, Templates, escape};

#[derive(Default)]
pub struct Site {
    pub locales: BTreeMap<String, BTreeMap<String, String>>,
    pub title: String,
    pub seo: zidren_runtime::Seo,
    pub islands: BTreeMap<String, String>,
    pub navigation: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub prerender: BTreeMap<String, Prerender>,
    pub hints: String,
    pub prefetch_public: bool,
    pub transition_ms: Option<u16>,
    pub render_modes: BTreeMap<String, RenderMode>,
    pub upload_routes: BTreeMap<String, std::collections::BTreeSet<String>>,
    pub http_auth: std::collections::BTreeSet<String>,
    pub auth_routes: BTreeMap<String, std::collections::BTreeSet<String>>,
    pub organization_routes: BTreeMap<String, bool>,
    pub organization_audit_routes: std::collections::BTreeSet<String>,
    pub invitation_routes: std::collections::BTreeSet<String>,
    pub passkey_routes: std::collections::BTreeSet<String>,
    pub session_routes: std::collections::BTreeSet<String>,
    pub subscription_routes: std::collections::BTreeSet<String>,
    pub plan_routes: std::collections::BTreeSet<String>,
    pub credit_routes: std::collections::BTreeSet<String>,
    pub invoice_routes: std::collections::BTreeSet<String>,
    pub dev_revision: Option<u128>,
    pub templates: Templates,
    pub routes: Vec<String>,
    pub layouts: BTreeMap<String, Vec<String>>,
    pub assets: BTreeMap<String, (String, Vec<u8>)>,
    pub asset_tags: BTreeMap<String, String>,
    pub gzip: BTreeMap<String, &'static [u8]>,
    pub styles: String,
    pub route_styles: BTreeMap<String, String>,
    pub route_stylesheets: BTreeMap<String, String>,
    pub immutable_assets: std::collections::BTreeSet<String>,
    pub runtime: Option<String>,
    pub actions_runtime: Option<String>,
    pub stylesheet: Option<String>,
}
impl Site {
    pub fn resolve(&self, path: &str) -> Option<(&str, Params)> {
        resolve(&self.routes, path).filter(|(_, params)| {
            self.locales.is_empty()
                || params
                    .get("locale")
                    .is_none_or(|key| self.locales.contains_key(key))
        })
    }

    pub fn render(&self, route: &str, params: &Params) -> Result<String, String> {
        Ok(self.document(self.fragment(route, params, ParamsData::new())?))
    }
    fn document(&self, fragment: Fragment) -> String {
        if let Some(revision) = self.dev_revision {
            return fragment.development(self.navigation, revision);
        }
        fragment.page(
            self.runtime.as_deref(),
            self.actions_runtime.as_deref(),
            self.navigation,
        )
    }
    pub fn fragment(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
    ) -> Result<zidren_runtime::Fragment, String> {
        self.fragment_for(route, params, data, &Query::default())
    }

    pub fn fragment_for(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
        query: &Query,
    ) -> Result<Fragment, String> {
        self.render_fragment(route, params, data, query, self.dev_revision.is_some())
    }

    fn render_fragment(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
        query: &Query,
        inspect: bool,
    ) -> Result<Fragment, String> {
        let renderer = Renderer {
            templates: &self.templates,
            params,
        };
        let locale = if self.locales.is_empty() {
            None
        } else if let Some(key) = params.get("locale") {
            Some(self.locales.get_key_value(key).ok_or("Unknown locale")?)
        } else {
            self.locales
                .get_key_value("en")
                .or_else(|| self.locales.first_key_value())
        };
        let mut fragment = renderer.render_islands(
            route,
            "",
            self.layouts
                .get(route)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            data,
            self.render_modes.get(route).copied().unwrap_or_default(),
            query,
            inspect,
            locale.map(|(_, messages)| messages),
            &self.islands,
        )?;
        fragment.lang = locale.map(|(key, _)| key.clone());
        self.seo.apply(&mut fragment, &self.title, route, params);
        Ok(fragment)
    }

    fn page_styles(&self, template: &str) -> (Option<&str>, &str) {
        let stylesheet = self
            .route_stylesheets
            .get(template)
            .or(self.stylesheet.as_ref());
        let inline = self.route_styles.get(template).unwrap_or(&self.styles);
        (stylesheet.map(String::as_str), inline)
    }

    pub fn page_html(&self, template: &str, page: Fragment) -> String {
        self.page_html_with_preload(template, page, true)
    }

    /// Browsers block anonymous font preloads from opaque file origins.
    pub fn page_html_with_preload(
        &self,
        template: &str,
        page: Fragment,
        preload_fonts: bool,
    ) -> String {
        let metadata = page.metadata(&self.title);
        let lang = escape(page.lang.as_deref().unwrap_or("en"));
        let html = self.document(page);
        let icon = if self.assets.contains_key("/favicon.svg") {
            r#"<link rel="icon" href="/favicon.svg">"#
        } else {
            ""
        };
        let (stylesheet, inline) = self.page_styles(template);
        let css = stylesheet
            .and_then(|path| self.assets.get(path))
            .and_then(|(_, data)| std::str::from_utf8(data).ok())
            .unwrap_or(inline);
        // Fetch at most one local face before the body is parsed. Respect
        // custom preloads and leave remote origins alone.
        let preload = css.split("@font-face").skip(1)
            .filter_map(|block| block.split_once('}').map(|(face, _)| face))
            .flat_map(|face| face.split("url(").skip(1))
            .filter_map(|part| part.split_once(')').map(|(url, _)| url.trim().trim_matches(['\'', '"'])))
            .find(|url| url.ends_with(".woff2") && self.assets.contains_key(*url))
            .filter(|_| preload_fonts && !html.contains("as=\"font\""))
            .map(|url| format!(r#"<link rel="preload" as="font" type="font/woff2" crossorigin="anonymous" href="{}">"#, escape(url)))
            .unwrap_or_default();
        let transitions = if self.transition_ms == Some(0) {
            r#"<meta name="zidren-no-transition">"#.to_owned()
        } else if css.contains("@view-transition") {
            String::new()
        } else {
            r#"<style data-zidren-navigation>@media(prefers-reduced-motion:no-preference){@view-transition{navigation:auto}::view-transition-group(root){animation-duration:.12s}}</style>"#.replace(".12s",&format!("{}ms", self.transition_ms.unwrap_or(120)))
        };
        let router =
            self.navigation && self.render_modes.get(template) != Some(&RenderMode::Server);
        let hints = self.hints.replacen(
            "ROUTER_MODE",
            if !self.prefetch_public {
                "backend"
            } else if router {
                "yes"
            } else {
                "no"
            },
            1,
        );
        let styles = if let Some(path) = stylesheet {
            format!(r#"<link rel="stylesheet" href="{}">"#, escape(path))
        } else if inline.is_empty() {
            String::new()
        } else {
            format!("<style>{inline}</style>")
        };
        format!(
            r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">{metadata}{preload}{icon}{transitions}{styles}{hints}</head><body>{html}</body></html>"#
        )
    }
}
