use super::*;
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

/// Only explicitly selected public pages can enter this cache. Requests never
/// supply loader data, cookies, headers or query parameters to the renderer.
pub struct Prerender {
    pub source: Option<PathBuf>,
    pub seconds: u64,
    entry: Mutex<(Instant, String)>,
}

impl Prerender {
    pub fn new(source: Option<PathBuf>, seconds: u64, html: String) -> Self {
        Self {
            source,
            seconds,
            entry: Mutex::new((Instant::now(), html)),
        }
    }

    pub fn snapshot(&self) -> String {
        self.entry.lock().unwrap().1.clone()
    }

    pub fn data(source: Option<&std::path::Path>) -> Result<ParamsData, String> {
        let mut data = ParamsData::new();
        if let Some(path) = source {
            let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
            let value: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            data.insert("data".into(), zidren_runtime::Value::try_from(value)?);
        }
        Ok(data)
    }

    pub fn render(
        site: &Site,
        path: &str,
        source: Option<&std::path::Path>,
    ) -> Result<String, String> {
        let (route, params) = site.resolve(path).ok_or("Unknown prerender route")?;
        let mut fragment = site.render_fragment(
            route,
            &params,
            Self::data(source)?,
            &Query::default(),
            false,
        )?;
        if !fragment.program.is_empty() || fragment.mode == RenderMode::Client {
            return Err(format!(
                "Use a server-rendered page for hybrid.paths: {path}"
            ));
        }
        fragment.mode = RenderMode::Server;
        Ok(site.page_html(route, fragment))
    }

    pub fn response(&self, site: &Site, path: &str) -> Response {
        let mut entry = self.entry.lock().unwrap();
        let mut status = "hit";
        if self.seconds > 0 && entry.0.elapsed() >= Duration::from_secs(self.seconds) {
            match Self::render(site, path, self.source.as_deref()) {
                Ok(html) => {
                    entry.1 = html;
                    status = "regenerated";
                }
                Err(e) => {
                    eprintln!("Keeping previous page for {path}: {e}");
                    status = "stale";
                }
            }
            entry.0 = Instant::now();
        }
        (
            [("x-zidren-cache", status), ("cache-control", "no-cache")],
            Html(entry.1.clone()),
        )
            .into_response()
    }
}
