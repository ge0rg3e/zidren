//! Language support for .zidren buffers.
pub mod format;
mod symbols;
use anyhow::Result;
use lsp_server::{Message, Notification, Response};
use serde_json::{Value as Json, json};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use url::Url;
use walkdir::WalkDir;
use zidren_compiler::{
    Contracts, Diagnostic, Signatures, SlotIndex, compile, compile_with_contracts, signature,
    validate_slots,
};

struct Document {
    uri: String,
    text: String,
    version: Json,
    root: PathBuf,
}

#[derive(Default)]
struct Project {
    pages: Vec<String>,
    signatures: Signatures,
    contracts: Contracts,
    slots: SlotIndex,
    components: BTreeMap<String, PathBuf>,
}

#[derive(Default)]
struct Server {
    open: BTreeMap<PathBuf, Document>,
    projects: BTreeMap<PathBuf, Project>,
}

fn project_root(path: &Path) -> PathBuf {
    path.ancestors()
        .skip(1)
        .find(|p| p.join("zidren.toml").is_file())
        .unwrap_or_else(|| path.parent().unwrap_or(path))
        .to_owned()
}

fn document_path(params: &Json) -> Option<PathBuf> {
    let url = Url::parse(params["textDocument"]["uri"].as_str()?).ok()?;
    (url.scheme() == "file")
        .then(|| url.to_file_path().ok())
        .flatten()
}

// Protocol positions count UTF-16 code units, compiler offsets count bytes.
fn position(text: &str, byte: usize) -> Json {
    let prefix = &text[..byte];
    json!({"line":prefix.matches('\n').count(),
        "character":prefix.rsplit('\n').next().unwrap().encode_utf16().count()})
}

fn offset(text: &str, pos: &Json) -> Option<usize> {
    let line = usize::try_from(pos["line"].as_u64()?).ok()?;
    let col = usize::try_from(pos["character"].as_u64()?).ok()?;
    let start = if line == 0 {
        0
    } else {
        text.match_indices('\n').nth(line - 1)?.0 + 1
    };
    let mut units = 0;
    let mut byte = start;
    for ch in text[start..].chars() {
        if ch == '\r' || ch == '\n' || units + ch.len_utf16() > col {
            break;
        }
        units += ch.len_utf16();
        byte += ch.len_utf8();
    }
    Some(byte)
}

fn range(text: &str, start: usize, end: usize) -> Json {
    json!({"start":position(text,start), "end":position(text,end)})
}

fn diagnostics(path: &Path, doc: &Document, project: &Project) -> Json {
    let text = &doc.text;
    let file = path
        .strip_prefix(&doc.root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    let error = match compile_with_contracts(&file, text, &project.signatures, &project.contracts)
        .and_then(|unit| validate_slots(&file, text, &unit.slot_uses, &project.slots))
    {
        Ok(()) => return json!([]),
        Err(error) => error,
    };
    let (start, message) = error
        .downcast_ref::<Diagnostic>()
        .map(|d| (d.offset, d.message.clone()))
        .unwrap_or((0, error.to_string()));
    let tail = &text[start..];
    let end = start
        + tail
            .find(|c: char| !symbols::ident(c))
            .unwrap_or(tail.len())
            .max(tail.chars().next().map_or(0, char::len_utf8));
    json!([{"range":range(text,start,end),"severity":1,"source":"zidren","message":message}])
}

impl Server {
    fn index(&mut self, root: &Path) {
        let dir = root.join("app/components");
        let mut project = Project::default();
        let mut slot_sources = BTreeMap::new();
        let files = WalkDir::new(&dir)
            .follow_root_links(false)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path());
        let buffers = self.open.keys().filter(|p| p.starts_with(&dir)).cloned();
        for path in files.chain(buffers) {
            if path.extension().is_none_or(|e| e != "zidren") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|v| v.to_str()) else {
                continue;
            };
            let source;
            let text = if let Some(doc) = self.open.get(&path) {
                &doc.text
            } else if let Ok(content) = fs::read_to_string(&path) {
                source = content;
                &source
            } else {
                continue;
            };
            project
                .signatures
                .insert(name.into(), signature(name, text).unwrap_or_default());
            if text.contains("<slot") {
                slot_sources.insert(name.to_owned(), text.to_owned());
            } else {
                project.slots.insert(name.into(), Default::default());
            }
            project.components.insert(name.into(), path);
        }
        for (name, text) in slot_sources {
            if let Ok(unit) = compile(&name, &text, &project.signatures) {
                project.slots.insert(name, unit.slots);
            }
        }
        let routes = root.join("app/routes");
        for entry in WalkDir::new(&routes)
            .follow_root_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            let path = entry.path();
            if entry.file_type().is_file()
                && (path.ends_with("page.zidren") || path.ends_with("page.md"))
                && let Some(dir) = path.parent().and_then(|p| p.strip_prefix(&routes).ok())
            {
                let segments = dir
                    .iter()
                    .filter_map(|s| s.to_str())
                    .filter(|s| !s.starts_with('('))
                    .collect::<Vec<_>>();
                project.pages.push(format!("/{}", segments.join("/")));
            }
            if !entry.file_type().is_file() || !path.ends_with("api.rs") {
                continue;
            }
            if let Ok(source) = fs::read_to_string(path)
                && let Some(parent) = path.parent()
                && let Ok(dir) = parent.strip_prefix(&routes)
            {
                let route = format!("/{}", dir.to_string_lossy().replace('\\', "/"));
                // Rust diagnostics belong to the Rust editor. A half-written
                // handler must not break completion for other routes.
                let _ = project
                    .contracts
                    .insert_project(&route, &source, root, path);
            }
        }
        self.projects.insert(root.to_owned(), project);
    }

    fn publish(&self, path: &Path, out: &mut impl io::Write) -> Result<()> {
        let doc = &self.open[path];
        let list = diagnostics(path, doc, &self.projects[&doc.root]);
        publish(&doc.uri, &doc.version, list, out)
    }

    fn refresh(&mut self, root: &Path, out: &mut impl io::Write) -> Result<()> {
        self.index(root);
        for (path, doc) in &self.open {
            if doc.root == root {
                self.publish(path, out)?;
            }
        }
        Ok(())
    }

    fn notify(&mut self, method: &str, params: Json, out: &mut impl io::Write) -> Result<()> {
        if method == "workspace/didChangeWatchedFiles" {
            for root in self.projects.keys().cloned().collect::<Vec<_>>() {
                self.refresh(&root, out)?;
            }
            return Ok(());
        }
        let Some(path) = document_path(&params) else {
            return Ok(());
        };
        let item = &params["textDocument"];
        match method {
            "textDocument/didOpen" => {
                let Some(text) = item["text"].as_str() else {
                    return Ok(());
                };
                let root = project_root(&path);
                self.open.insert(
                    path.clone(),
                    Document {
                        uri: item["uri"].as_str().unwrap().into(),
                        text: text.into(),
                        version: item["version"].clone(),
                        root,
                    },
                );
            }
            "textDocument/didChange" => {
                let Some(doc) = self.open.get_mut(&path) else {
                    return Ok(());
                };
                if let Some(text) = params["contentChanges"]
                    .as_array()
                    .and_then(|a| a.last())
                    .and_then(|c| c["text"].as_str())
                {
                    doc.text = text.into();
                    doc.version = item["version"].clone();
                }
            }
            "textDocument/didClose" => {
                if let Some(doc) = self.open.remove(&path) {
                    publish(&doc.uri, &doc.version, json!([]), out)?;
                    if !self.open.values().any(|d| d.root == doc.root) {
                        self.projects.remove(&doc.root);
                    } else if path.starts_with(doc.root.join("app/components")) {
                        self.refresh(&doc.root, out)?;
                    }
                }
                return Ok(());
            }
            "textDocument/didSave" => {}
            _ => return Ok(()),
        }
        let Some(doc) = self.open.get(&path) else {
            return Ok(());
        };
        let root = doc.root.clone();
        if method == "textDocument/didSave"
            || !self.projects.contains_key(&root)
            || path.starts_with(root.join("app/components"))
        {
            self.refresh(&root, out)
        } else {
            self.publish(&path, out)
        }
    }
}

fn publish(uri: &str, version: &Json, diagnostics: Json, out: &mut impl io::Write) -> Result<()> {
    Message::Notification(Notification::new(
        "textDocument/publishDiagnostics".into(),
        json!({"uri":uri,"version":version,"diagnostics":diagnostics}),
    ))
    .write(out)?;
    Ok(())
}

pub fn serve() -> Result<()> {
    let mut input = io::stdin().lock();
    let mut out = io::stdout().lock();
    let mut server = Server::default();
    let mut shutdown = false;
    while let Some(message) = Message::read(&mut input)? {
        match message {
            Message::Notification(n) if n.method == "exit" => break,
            Message::Notification(n) if !shutdown => {
                server.notify(&n.method, n.params, &mut out)?
            }
            Message::Request(r) => {
                let value = match r.method.as_str() {
                    "initialize" => Some(json!({
                        "serverInfo":{"name":"Zidren","version":env!("CARGO_PKG_VERSION")},
                        "capabilities":{
                            "textDocumentSync":{"openClose":true,"change":1,"save":true},
                            "completionProvider":{"triggerCharacters":["<","{",":",".","|","\"","'"]},
                            "documentFormattingProvider":true,"definitionProvider":true,"hoverProvider":true,"documentSymbolProvider":true
                        }
                    })),
                    "shutdown" => {
                        shutdown = true;
                        Some(Json::Null)
                    }
                    "textDocument/formatting" if !shutdown => {
                        let edits=document_path(&r.params).and_then(|path|server.open.get(&path)).and_then(|doc|{
                            let formatted=format::document(&doc.text,format::width(&doc.root).ok()?);
                            (formatted!=doc.text).then(||json!({"range":range(&doc.text,0,doc.text.len()),"newText":formatted}))
                        });
                        Some(json!(edits.into_iter().collect::<Vec<_>>()))
                    }
                    "textDocument/completion"
                    | "textDocument/hover"
                    | "textDocument/definition"
                    | "textDocument/documentSymbol"
                        if !shutdown =>
                    {
                        Some(symbols::answer(&server, &r.method, &r.params).unwrap_or(Json::Null))
                    }
                    _ => None,
                };
                let response = match value {
                    Some(value) => Response::new_ok(r.id, value),
                    None => Response::new_err(r.id, -32601, format!("Unknown method {}", r.method)),
                };
                Message::Response(response).write(&mut out)?;
            }
            _ => {}
        }
    }
    Ok(())
}
