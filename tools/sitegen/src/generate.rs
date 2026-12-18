use crate::config;
use crate::markdown::{self, DocMeta, SearchSection};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

struct Page {
    group: String,
    slug: String,
    url: String,
    raw: String,
    md: String,
    title: String,
}

fn save(root: &Path, relative: &str, text: &str) -> Result<(), String> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(&path, text.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))
}

fn icon_for(page: &Page) -> &'static str {
    let id = page.slug.split('/').nth(1);
    match page.slug.as_str() {
        "deployment/docker" => return "/deployment/docker.svg",
        "deployment/native" => return "/deployment/native.svg",
        "deployment/static" => return "/deployment/static.svg",
        _ => {}
    }
    if page.slug == "serverless/vercel" {
        return "/serverless/vercel.svg";
    }
    if page.slug == "serverless/cloudflare" {
        return "/storage/r2.svg";
    }
    if page.slug == "payments/stripe" {
        return "/payments/stripe.svg";
    }
    if page.group == "Storage" {
        if let Some(id) = id {
            if config::STORAGE_PROVIDERS.contains(&id) {
                return match id {
                    "local" => "/storage/local.svg",
                    "s3" => "/storage/s3.svg",
                    "r2" => "/storage/r2.svg",
                    "minio" => "/storage/minio.svg",
                    _ => "",
                };
            }
        }
    }
    if let Some(id) = id {
        if config::PROVIDERS.contains(&id) {
            return match id {
                "discord" => "/auth/discord.svg",
                "dropbox" => "/auth/dropbox.svg",
                "github" => "/auth/github.svg",
                "gitlab" => "/auth/gitlab.svg",
                "google" => "/auth/google.svg",
                "linkedin" => "/auth/linkedin.svg",
                "slack" => "/auth/slack.svg",
                "oidc" => "/auth/openid.svg",
                _ => "",
            };
        }
    }
    ""
}

fn sidebar_link(page: &Page, current: &Page) -> String {
    let asset = icon_for(page);
    let icon = if asset.is_empty() {
        String::new()
    } else {
        format!(
            "<img alt=\"\" width=\"15\" height=\"15\" src=\"{}\" />",
            asset
        )
    };
    let label = if matches!(page.slug.as_str(), "authentication" | "payments" | "storage" | "deployment" | "serverless") {
        "Overview".to_string()
    } else {
        page.title.clone()
    };
    let current_attr = if page.slug == current.slug {
        " aria-current=\"page\""
    } else {
        ""
    };
    let link = format!(
        "<a href=\"{}\"{}>{}{}</a>",
        page.url,
        current_attr,
        icon,
        markdown::escape_html(&label)
    );
    let id = page.slug.split('/').nth(1);
    if page.slug == "deployment/docker" {
        return format!("<span class=\"subgroup\">Targets</span>{}", link);
    }
    if matches!(page.slug.as_str(), "payments/stripe" | "serverless/vercel") || page.slug == format!("storage/{}", config::STORAGE_PROVIDERS[0]) {
        return format!("<span class=\"subgroup\">Providers</span>{}", link);
    }
    if id == Some(config::PROVIDERS[0]) {
        return format!("<span class=\"subgroup\">Social sign-in</span>{}", link);
    }
    link
}

fn sidebar(pages: &[Page], groups: &[(&str, Vec<&str>)], current: &Page) -> String {
    let mut out = String::new();
    for (group, _) in groups {
        if !out.is_empty() {
            out.push('\n');
        }
        let asset = match *group {
            "Getting started" => "/categories/compass.svg",
            "Building your app" => "/categories/layers.svg",
            "Backend" => "/categories/server.svg",
            "Authentication" => "/categories/shield.svg",
            "Reference" => "/categories/book.svg",
            "Deploy" => "/deployment/deploy.svg",
            "Serverless deploy" => "/serverless/cloud.svg",
            "Payments" => "/payments/card.svg",
            "Storage" => "/storage/storage.svg",
            _ => "",
        };
        let icon = if asset.is_empty() {
            String::new()
        } else {
            format!("<img src=\"{}\" alt=\"\" width=\"16\" height=\"16\" />", asset)
        };
        out.push_str(&format!(
            "<details class=\"docs-group\" data-group=\"{}\" open><summary>{}{}<Chevron /></summary>",
            markdown::escape_html(group),
            icon,
            markdown::escape_html(group)
        ));
        for page in pages.iter().filter(|page| page.group == *group) {
            out.push_str(&sidebar_link(page, current));
        }
        out.push_str("</details>");
    }
    out
}

pub fn generate(root: &Path) -> Result<(), String> {
    let content_dir = root.join("content");
    let groups = config::groups();
    let mut pages = Vec::new();
    for (group, slugs) in &groups {
        for slug in slugs {
            let file = content_dir.join(format!("{}.md", slug));
            let raw_md = fs::read_to_string(&file)
                .map_err(|e| format!("{}: {e}", file.display()))?;
            let md = raw_md.replace('\r', "");
            let url = if *slug == "introduction" {
                "/docs".to_string()
            } else {
                format!("/docs/{}", slug)
            };
            let raw = format!("/docs/{}.md", slug);
            let title = md
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim()
                .to_string();
            save(root, &format!("public{}", raw), &md)?;
            pages.push(Page {
                group: group.to_string(),
                slug: slug.to_string(),
                url,
                raw,
                md,
                title,
            });
        }
    }

    let manual = format!(
        "# Zidren 0.3.0\n\n{}",
        pages
            .iter()
            .map(|page| page.md.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    );
    for name in ["docs.md", "llms-full.txt"] {
        save(root, &format!("public/{}", name), &manual)?;
    }
    let mut llms = String::from(
        "# Zidren 0.3.0\n\n> Full-stack Rust framework with server, client and hybrid rendering, JSON APIs and a multi-database ORM. Resolve links from the site root.\n\n- [Complete manual](/docs.md)\n",
    );
    for page in &pages {
        llms.push_str(&format!("- [{}]({})\n", page.title, page.raw));
    }
    save(root, "public/llms.txt", &llms)?;

    let raw_map: HashMap<String, String> = pages
        .iter()
        .map(|page| (page.raw.clone(), page.url.clone()))
        .collect();
    let mut search: Vec<SearchSection> = Vec::new();
    for (index, page) in pages.iter().enumerate() {
        let meta = DocMeta {
            slug: &page.slug,
            group: &page.group,
            title: &page.title,
            url: &page.url,
            raw_map: &raw_map,
        };
        let rendered = markdown::render_document(&page.md, &meta);
        search.extend(rendered.sections);
        let prev = if index > 0 { pages.get(index - 1) } else { None };
        let next = pages.get(index + 1);
        let mut pager = Vec::new();
        if let Some(prev) = prev {
            pager.push(format!(
                "<a href=\"{}\"><Arrow direction=\"left\" /> {}</a>",
                prev.url,
                markdown::escape_html(&prev.title)
            ));
        }
        if let Some(next) = next {
            pager.push(format!(
                "<a class=\"ml-auto\" href=\"{}\">{} <Arrow /></a>",
                next.url,
                markdown::escape_html(&next.title)
            ));
        }
        let description =
            config::description(&page.slug, &page.title, &page.group);
        let head_title = format!("{} \u{00b7} Zidren", page.title);
        let html = format!(
            "<zidren:head title={{{title}}} description={{{description}}} type=\"article\" markdown=\"{raw}\" />\n\
<main class=\"wrap docs\">\n\
    <aside>\n\
    <label class=\"docs-shade\" for=\"docs-toggle\" aria-hidden=\"true\"></label>\n\
    <div class=\"docs-drawer\"><div class=\"drawer-title\">Documentation<label for=\"docs-toggle\" class=\"drawer-close\" aria-label=\"Close menu\"><svg width=\"20\" height=\"20\" aria-hidden=\"true\" viewBox=\"0 0 24 24\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\"><path d=\"M5 5l14 14M19 5 5 19\" /></svg></label></div>\n\
    <nav id=\"docs-links\" aria-label=\"Documentation\" data-scroll-key=\"docs\">{sidebar}</nav></div></aside>\n\
    <article class=\"min-w-0\">\n\
      <div class=\"tools flex gap-3 items-center flex-wrap\"><span class=\"mr-auto\">{group}</span><a href=\"{raw}\">.md <Arrow direction=\"up-right\" /></a></div>\n\
      {content}\n\
      <div class=\"pager flex justify-between gap-5\">\n\
        {pager}\n\
      </div>\n\
    </article>\n\
    <nav class=\"toc\"><strong>On this page</strong>{toc}<a class=\"full\" href=\"/docs.md\">Full Markdown <Arrow direction=\"up-right\" /></a></nav>\n\
  </main>",
            title = serde_json::to_string(&head_title).unwrap(),
            description = serde_json::to_string(&description).unwrap(),
            raw = page.raw,
            sidebar = sidebar(&pages, &groups, page),
            group = markdown::escape_html(&page.group),
            content = rendered.html,
            pager = pager.join("\n        "),
            toc = rendered.toc,
        );
        let route_path = if page.url == "/docs" {
            "app/routes/docs/page.zidren".to_string()
        } else {
            format!("app/routes/{}/page.zidren", page.url.trim_start_matches('/'))
        };
        save(root, &route_path, &html)?;
    }
    let search_json = serde_json::to_string(&search).map_err(|e| e.to_string())?;
    save(root, "public/search.json", &search_json)?;
    generate_css(root)?;
    Ok(())
}

pub fn generate_css(root: &Path) -> Result<(), String> {
    let styles = fs::read_to_string(root.join("styles.css"))
        .map_err(|e| format!("styles.css: {e}"))?;
    let styles = styles.trim_start_matches('\u{feff}');
    let mut css = String::new();
    css.push_str("/* Generated by tools/sitegen. Do not edit. */\n");
    css.push_str(PREFLIGHT);
    css.push_str(UTILITIES);
    css.push_str(&styles);
    save(root, "app/global.css", &css)
}

const PREFLIGHT: &str = r#"
*,::after,::before,::backdrop,::file-selector-button{box-sizing:border-box;margin:0;padding:0;border:0 solid}
html,:host{line-height:1.5;-webkit-text-size-adjust:100%;tab-size:4;-webkit-tap-highlight-color:transparent}
hr{height:0;color:inherit;border-top-width:1px}
h1,h2,h3,h4,h5,h6{font-size:inherit;font-weight:inherit}
a{color:inherit;text-decoration:inherit}
b,strong{font-weight:bolder}
code,kbd,samp,pre{font-family:ui-monospace,SFMono-Regular,Menlo,Monaco,Consolas,"Liberation Mono","Courier New",monospace;font-size:1em}
small{font-size:80%}
sub,sup{font-size:75%;line-height:0;position:relative;vertical-align:baseline}
sub{bottom:-.25em}
sup{top:-.5em}
table{text-indent:0;border-color:inherit;border-collapse:collapse}
ol,ul,menu{list-style:none}
img,svg,video,canvas,audio,iframe,embed,object{display:block;vertical-align:middle}
img,video{max-width:100%;height:auto}
button,input,select,optgroup,textarea,::file-selector-button{font:inherit;letter-spacing:inherit;color:inherit;border-radius:0;background-color:transparent;opacity:1}
textarea{resize:vertical}
::-webkit-search-decoration{-webkit-appearance:none}
button,input:where([type='button'],[type='reset'],[type='submit']),::file-selector-button{appearance:button}
[hidden]:where(:not([hidden='until-found'])){display:none!important}
"#;

const UTILITIES: &str = r#"
.relative{position:relative}
.sticky{position:sticky}
.top-0{top:0}
.z-10{z-index:10}
.z-30{z-index:30}
.my-8{margin-block:2rem}
.mr-auto{margin-right:auto}
.ml-auto{margin-left:auto}
.flex{display:flex}
.grid{display:grid}
.inline-flex{display:inline-flex}
.min-w-0{min-width:0}
.flex-1{flex:1}
.flex-wrap{flex-wrap:wrap}
.items-center{align-items:center}
.justify-between{justify-content:space-between}
.gap-2{gap:.5rem}
.gap-3{gap:.75rem}
.gap-4{gap:1rem}
.gap-5{gap:1.25rem}
.overflow-hidden{overflow:hidden}
.overflow-x-auto{overflow-x:auto}
.p-4{padding:1rem}
@media (width >= 48rem){
  .md\:grid-cols-2{grid-template-columns:repeat(2,minmax(0,1fr))}
  .md\:grid-cols-3{grid-template-columns:repeat(3,minmax(0,1fr))}
}
"#;
