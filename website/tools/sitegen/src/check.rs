use crate::markdown::{escape_html, SearchSection};
use std::collections::{BTreeSet, HashSet};
use std::fs;
use std::path::Path;

fn get(root: &str, path: &str) -> Result<String, String> {
    let url = format!("{}{}", root, path);
    match ureq::get(&url).call() {
        Ok(response) => {
            if path.ends_with(".md") {
                let content_type = response.header("content-type").unwrap_or("");
                if !content_type.starts_with("text/markdown") {
                    return Err(format!("{path}: expected text/markdown, got {content_type}"));
                }
            }
            response
                .into_string()
                .map_err(|e| format!("{path}: {e}"))
        }
        Err(ureq::Error::Status(code, _)) => Err(format!("{path}: HTTP {code}")),
        Err(error) => Err(format!("{path}: {error}")),
    }
}

fn ensure(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn collect_sources(dir: &Path, base: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    entries.sort_by_key(|entry| entry.path());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_sources(&path, base, out)?;
        } else if path.extension().is_some_and(|ext| ext == "md") {
            let relative = path
                .strip_prefix(base)
                .map_err(|e| e.to_string())?
                .to_string_lossy()
                .replace('\\', "/");
            out.push(relative);
        }
    }
    Ok(())
}

fn parse_fences(md: &str) -> Vec<(String, String)> {
    let mut fences = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for line in md.split('\n') {
        if let Some((_, content)) = current.as_mut() {
            if line.trim_start().starts_with("```") {
                let (lang, lines) = current.take().unwrap();
                fences.push((lang, lines.join("\n")));
            } else {
                content.push(line.to_string());
            }
        } else if line.starts_with("```") {
            let info = line.trim_start_matches('`').trim();
            let lang = info
                .split_whitespace()
                .next()
                .filter(|v| !v.is_empty())
                .unwrap_or("text")
                .to_string();
            current = Some((lang, Vec::new()));
        }
    }
    if let Some((lang, lines)) = current {
        fences.push((lang, lines.join("\n")));
    }
    fences
}

fn decode_code(markup: &str) -> String {
    let mut out = String::new();
    let mut rest = markup;
    while let Some(index) = rest.find('<') {
        out.push_str(&rest[..index]);
        if let Some(end) = rest[index..].find('>') {
            rest = &rest[index + end + 1..];
        } else {
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out.replace("&#123;", "{")
        .replace("&#125;", "}")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

fn extract_snippets(html: &str) -> Result<Vec<(String, String)>, String> {
    let mut snippets = Vec::new();
    let mut rest = html;
    while let Some(index) = rest.find("<pre") {
        let after_pre = &rest[index + 4..];
        let pre_end = after_pre
            .find('>')
            .ok_or_else(|| "snippet pre tag end missing".to_string())?;
        rest = &after_pre[pre_end + 1..];
        let code_start = rest
            .find("<code")
            .ok_or_else(|| "snippet code tag missing".to_string())?;
        let after_code = &rest[code_start + 5..];
        let code_end = after_code
            .find('>')
            .ok_or_else(|| "snippet code tag end missing".to_string())?;
        let code_attrs = &after_code[..code_end];
        let marker = "class=\"language-";
        let class_start = code_attrs
            .find(marker)
            .ok_or_else(|| "snippet language class missing".to_string())?
            + marker.len();
        let lang_end = code_attrs[class_start..]
            .find('"')
            .ok_or_else(|| "snippet language quote missing".to_string())?;
        let lang = code_attrs[class_start..class_start + lang_end].to_string();
        let body = &after_code[code_end + 1..];
        let close = body
            .find("</code>")
            .ok_or_else(|| "snippet closing tag missing".to_string())?;
        snippets.push((lang, body[..close].to_string()));
        rest = &body[close + "</code>".len()..];
    }
    Ok(snippets)
}

fn collect_links(html: &str) -> BTreeSet<String> {
    let mut links = BTreeSet::new();
    let mut rest = html;
    while let Some(index) = rest.find('<') {
        rest = &rest[index + 1..];
        let name_len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(0);
        if name_len == 0 {
            continue;
        }
        let name = &rest[..name_len];
        if !matches!(name, "a" | "link" | "img" | "form" | "source") {
            continue;
        }
        let tag_end = rest.find('>').unwrap_or(rest.len());
        let attrs = &rest[name_len..tag_end];
        for attr in ["href=\"", "src=\"", "action=\""] {
            let mut attr_rest = attrs;
            while let Some(attr_index) = attr_rest.find(attr) {
                attr_rest = &attr_rest[attr_index + attr.len()..];
                if let Some(end) = attr_rest.find('"') {
                    let value = &attr_rest[..end];
                    if value.starts_with('/') && !value.starts_with("//") {
                        links.insert(value.to_string());
                    }
                    attr_rest = &attr_rest[end + 1..];
                } else {
                    break;
                }
            }
        }
        rest = &rest[tag_end.min(rest.len())..];
    }
    links
}

fn words_of(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_string())
        .collect()
}

fn search_top(sections: &[SearchSection], query: &str) -> Option<String> {
    let words: Vec<String> = query
        .trim()
        .to_lowercase()
        .split_whitespace()
        .filter(|word| !word.is_empty())
        .map(|word| word.to_string())
        .collect();
    let mut ranked: Vec<(usize, usize)> = Vec::new();
    for (index, item) in sections.iter().enumerate() {
        if words.is_empty() {
            if !item.url.contains('#') {
                ranked.push((0, index));
            }
            continue;
        }
        let title = item.title.to_lowercase();
        let heading = item.heading.to_lowercase();
        let text = item.text.to_lowercase();
        let title_words = words_of(&title);
        let heading_words = words_of(&heading);
        let mut total = 0usize;
        let mut ok = true;
        for word in &words {
            let score = if title_words.iter().any(|w| w == word) {
                12
            } else if heading_words.iter().any(|w| w == word) {
                10
            } else if title.contains(word) {
                8
            } else if heading.contains(word) {
                5
            } else if text.contains(word) {
                1
            } else {
                0
            };
            if score == 0 {
                ok = false;
                break;
            }
            total += score;
        }
        if ok {
            ranked.push((total, index));
        }
    }
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    ranked.first().map(|(_, index)| sections[*index].url.clone())
}

pub fn run(root_dir: &Path, root_url: &str) -> Result<(), String> {
    let search_text = get(root_url, "/search.json")?;
    let index: Vec<SearchSection> =
        serde_json::from_str(&search_text).map_err(|e| format!("search.json: {e}"))?;
    let sections: HashSet<String> = index.iter().map(|section| section.url.clone()).collect();
    let mut page_set: HashSet<String> = ["/", "/pricing"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for section in &index {
        page_set.insert(section.url.split('#').next().unwrap().to_string());
    }
    let pages: Vec<String> = page_set.iter().cloned().collect();

    let manual = get(root_url, "/docs.md")?;
    ensure(
        manual == get(root_url, "/llms-full.txt")?,
        "/docs.md and /llms-full.txt differ",
    )?;
    let list = get(root_url, "/llms.txt")?;
    let mut sources = Vec::new();
    collect_sources(&root_dir.join("content"), &root_dir.join("content"), &mut sources)?;
    let providers = ["google", "github", "gitlab", "discord", "dropbox", "linkedin", "slack", "oidc"];
    for provider in providers {
        let path = format!("/docs/authentication/{provider}");
        let id = if provider == "oidc" { "work" } else { provider };
        ensure(sections.contains(&path), format!("{path}: missing search section"))?;
        let html = get(root_url, &path)?;
        ensure(
            html.contains(&format!("/_zidren/auth/{id}/callback")),
            format!("{path}: callback URL missing"),
        )?;
        ensure(
            html.contains(&format!("ZIDREN_{}_CLIENT_SECRET", id.to_uppercase())),
            format!("{path}: secret variable missing"),
        )?;
        ensure(
            html.contains("class=\"auth-example\""),
            format!("{path}: auth-example missing"),
        )?;
        ensure(
            html.contains(&format!("href=\"{path}\" aria-current=\"page\"")),
            format!("{path}: current sidebar link missing"),
        )?;
    }
    let storage = get(root_url, "/docs/storage")?;
    ensure(storage.contains("data-group=\"Storage\" open"), "/docs/storage: group missing")?;
    ensure(storage.contains("src=\"/storage/storage.svg\""), "/docs/storage: storage icon missing")?;
    ensure(
        storage.contains("href=\"/docs/storage\" aria-current=\"page\">Overview"),
        "/docs/storage: overview current link missing",
    )?;
    for id in ["local", "s3", "r2", "minio"] {
        let path = format!("/docs/storage/{id}");
        let html = get(root_url, &path)?;
        ensure(
            sections.contains(&format!("{path}#configure-zidren"))
                && sections.contains(&format!("{path}#verify-the-setup")),
            format!("{path}: missing setup sections"),
        )?;
        ensure(
            html.contains(&format!("href=\"{path}\" aria-current=\"page\"")),
            format!("{path}: current sidebar link missing"),
        )?;
        ensure(
            html.contains(&format!("src=\"/storage/{id}.svg\"")),
            format!("{path}: icon missing"),
        )?;
        ensure(
            html.contains("class=\"auth-example\"") && html.contains("ZIDREN_STORAGE_DRIVER"),
            format!("{path}: example missing"),
        )?;
        ensure(
            storage
                .split("<article")
                .nth(1)
                .is_some_and(|article| article.contains(&format!("href=\"{path}\""))),
            format!("{path}: not linked from overview article"),
        )?;
    }
    let payments = get(root_url, "/docs/payments/stripe")?;
    ensure(payments.contains("data-group=\"Payments\" open"), "payments group missing")?;
    ensure(payments.contains("src=\"/payments/card.svg\""), "payments group icon missing")?;
    ensure(payments.contains("src=\"/payments/stripe.svg\""), "stripe icon missing")?;
    ensure(
        payments.contains("href=\"/docs/payments/stripe\" aria-current=\"page\""),
        "stripe current link missing",
    )?;

    let required_sections = [
        "/docs/payments/stripe#try-the-demo",
        "/docs/payments/stripe#signed-webhooks",
        "/docs/payments/stripe#promotion-codes-and-coupons",
        "/docs/payments#promotion-codes-and-coupons",
        "/docs/payments/stripe#refunds",
        "/docs/payments/stripe#disputes",
        "/docs/payments#refunds-and-disputes",
        "/docs/payments/stripe#credit-packs",
        "/docs/payments#credit-packs",
        "/docs/payments/stripe#invoice-history",
        "/docs/payments#invoice-history",
        "/docs/payments/stripe#plan-access-and-limits",
        "/docs/payments/stripe#trials-and-plan-changes",
        "/docs/payments/stripe#organization-billing",
        "/docs/payments/stripe#subscription-synchronization",
        "/docs/payments#checkout-and-portal",
        "/docs/payments#rust-api",
        "/docs/payments#signed-webhooks",
        "/docs/mail",
        "/docs/mail#dynamic-props",
        "/docs/mail#local-inbox",
        "/docs/mail#smtp-delivery",
        "/docs/cache",
        "/docs/cache#choose-a-driver",
        "/docs/cache#cache-api",
        "/docs/cache#redis-setup",
        "/docs/cache#worker-behavior-and-limits",
        "/docs/scheduler",
        "/docs/scheduler#timing-rules",
        "/docs/scheduler#read-schedule-status",
        "/docs/jobs",
        "/docs/jobs#dispatch-a-job",
        "/docs/jobs#run-workers",
        "/docs/jobs#live-status",
        "/docs/requests#poll-for-updates",
        "/docs/storage",
        "/docs/storage#upload-a-file",
        "/docs/storage#resize-images",
        "/docs/storage#manage-private-files",
        "/docs/storage#providers",
        "/docs/storage#limits-and-deployment",
        "/docs/api",
        "/docs/orm",
        "/docs/context",
        "/docs/editors",
        "/docs/state#keyed-lists",
        "/docs/navigation#url-filters",
        "/docs/handlers#redirect-after-an-action",
        "/docs/requests#http-client",
        "/docs/requests#try-all-five-methods",
        "/docs/requests#external-apis",
        "/docs/requests#direct-calls-and-base-urls",
        "/docs/requests#check-requests-before-running",
        "/docs/requests#request-a-quote",
        "/docs/requests#cache-and-invalidation",
        "/docs/stores#lifecycle-hooks",
        "/docs/state#mutable-lists",
        "/docs/handlers#field-validation",
        "/docs/middleware#intercept-requests",
        "/docs/orm#unified-storage",
        "/docs/orm#relations-aggregates-and-transactions",
    ];
    for path in required_sections {
        ensure(sections.contains(path), format!("Missing topic {path}"))?;
    }

    for name in &sources {
        let raw = format!("/docs/{name}");
        let text = get(root_url, &raw)?;
        ensure(
            list.contains(&raw) && manual.contains(&text),
            format!("{raw}: missing from llms.txt or full manual"),
        )?;
        ensure(
            !text.contains("](../"),
            format!("{raw}: contains a repository-relative link"),
        )?;
        let expected = fs::read_to_string(root_dir.join("content").join(name))
            .map_err(|e| format!("content/{name}: {e}"))?
            .replace('\r', "");
        ensure(text == expected, format!("{raw}: raw Markdown differs from content"))?;
    }

    let mut links_to_check: BTreeSet<String> = BTreeSet::new();
    for path in &pages {
        let html = get(root_url, path)?;
        let head = html.split("</head>").next().unwrap_or("");
        ensure(
            head.contains("<meta name=\"description\" content=\"")
                && !head.contains("<meta name=\"description\" content=\"\""),
            format!("{path}: missing description"),
        )?;
        // The shared layout loads one platform-specific installer hint.
        let installer = r#"<script src="/install-command.js" type="module" defer></script>"#;
        let remaining = html.replacen(installer, "", 1);
        ensure(
            !remaining.contains("<script") && !html.contains("javascript:"),
            format!("{path}: unexpected JavaScript outside the CLI installer helper"),
        )?;
        if path.starts_with("/docs") {
            let raw = if path == "/docs" {
                "/docs/introduction.md".to_string()
            } else {
                format!("{path}.md")
            };
            let md = get(root_url, &raw)?;
            let title = md
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_string();
            ensure(
                head.contains(&format!(
                    "<title>{} \u{00b7} Zidren</title>",
                    escape_html(&title)
                )),
                format!("{path}: title mismatch"),
            )?;
            ensure(
                head.contains(&format!(
                    "<link rel=\"alternate\" type=\"text/markdown\" href=\"{raw}\">"
                )),
                format!("{path}: markdown alternate link missing"),
            )?;
            let fences = parse_fences(&md);
            let snippets = extract_snippets(&html)?;
            ensure(
                snippets.len() == fences.len(),
                format!("{path}: expected {} snippets, found {}", fences.len(), snippets.len()),
            )?;
            for (i, ((lang, source), (snippet_lang, markup))) in
                fences.iter().zip(snippets.iter()).enumerate()
            {
                ensure(
                    lang == snippet_lang,
                    format!("{path}: snippet {i} language mismatch"),
                )?;
                ensure(
                    decode_code(markup) == *source,
                    format!("{path}: snippet {i} source mismatch"),
                )?;
                if lang == "zidren" {
                    ensure(
                        markup.contains("style=\"color:#"),
                        format!("{path}: snippet {i} is not highlighted"),
                    )?;
                }
            }
        }
        ensure(html.contains("<h1"), format!("{path}: missing h1"))?;
        for link in collect_links(&html) {
            links_to_check.insert(link);
        }
        for item in index.iter().filter(|s| {
            s.url.starts_with(&format!("{}#", path))
        }) {
            let id = item.url.split('#').nth(1).unwrap_or("");
            ensure(
                html.contains(&format!("id=\"{id}\"")),
                format!("{}: missing heading id {id}", item.url),
            )?;
        }
    }
    for link in &links_to_check {
        let base = link.split('#').next().unwrap_or(link);
        if link.starts_with("/docs/") && link.contains('#') {
            ensure(
                sections.contains(link),
                format!("{link}: linked section missing from index"),
            )?;
        }
        if !pages.iter().any(|page| page == base) {
            get(root_url, base)?;
        }
    }
    let _ = root_url;

    let queries = [
        ("link prefetching", "/docs/navigation#link-prefetching"),
        ("streaming html", "/docs/realtime#streaming-html"),
        ("openapi and swagger ui", "/docs/api#openapi-and-swagger-ui"),
        ("typed routes and link checks", "/docs/routing#typed-routes-and-link-checks"),
        ("declarative validation", "/docs/handlers#declarative-validation"),
        ("google", "/docs/authentication/google"),
        ("github", "/docs/authentication/github"),
        ("oidc", "/docs/authentication/oidc"),
        ("orm", "/docs/orm"),
        ("postgresql", "/docs/orm"),
        ("mariadb", "/docs/orm"),
        ("json api", "/docs/api"),
        ("keyed lists", "/docs/state#keyed-lists"),
        ("zed", "/docs/editors#zed"),
        ("email templates", "/docs/mail"),
        ("smtp delivery", "/docs/mail#smtp-delivery"),
        ("cache and server state", "/docs/cache"),
        ("redis setup", "/docs/cache#redis-setup"),
        ("task scheduling", "/docs/scheduler"),
        ("background jobs", "/docs/jobs"),
        ("poll for updates", "/docs/requests#poll-for-updates"),
        ("local disk", "/docs/storage/local"),
        ("amazon s3", "/docs/storage/s3"),
        ("cloudflare r2", "/docs/storage/r2"),
        ("cloudflare workers", "/docs/serverless/cloudflare"),
        ("minio", "/docs/storage/minio"),
        ("server functions", "/docs/requests"),
        ("middleware", "/docs/middleware"),
        ("stores", "/docs/stores"),
        ("field validation", "/docs/handlers#field-validation"),
        ("unified storage", "/docs/orm#unified-storage"),
    ];
    for (term, expected) in queries {
        let actual = search_top(&index, term).unwrap_or_default();
        ensure(
            actual.starts_with(expected),
            format!("search {term:?} returned {actual:?}, expected {expected}"),
        )?;
    }
    ensure(
        search_top(&index, "nonexistent-search-123").is_none(),
        "search for nonexistent term returned a result",
    )?;

    println!(
        "{} pages, {} Markdown files, {} indexed sections, script checks and all internal links OK",
        pages.len(),
        sources.len(),
        index.len()
    );
    Ok(())
}
