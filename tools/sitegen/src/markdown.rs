use crate::highlight::highlight;
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SearchSection {
    pub title: String,
    pub heading: String,
    pub url: String,
    pub text: String,
}

#[derive(Default)]
pub struct Outline {
    pub toc: String,
    pub sections: Vec<SearchSection>,
}

pub struct DocMeta<'a> {
    pub slug: &'a str,
    pub group: &'a str,
    pub title: &'a str,
    pub url: &'a str,
    pub raw_map: &'a HashMap<String, String>,
}

pub struct RenderResult {
    pub html: String,
    pub toc: String,
    pub sections: Vec<SearchSection>,
}

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(c),
        }
    }
    out
}

pub fn escape_zidren(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '{' => out.push_str("&#123;"),
            '}' => out.push_str("&#125;"),
            _ => out.push(c),
        }
    }
    out
}

fn attr_escape(s: &str) -> String {
    escape_zidren(s).replace('"', "&quot;")
}

fn slugify(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.chars() {
        let low = c.to_ascii_lowercase();
        if low.is_ascii_lowercase() || low.is_ascii_digit() {
            if dash && !out.is_empty() {
                out.push('-');
            }
            dash = false;
            out.push(low);
        } else {
            dash = true;
        }
    }
    out
}

fn heading_number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    Heading,
    Paragraph,
    Endpoint,
    Code,
    Quote,
    List,
    Table,
    Rule,
    Tabs,
}

#[derive(Clone)]
struct Block {
    html: String,
    plain: String,
    kind: BlockKind,
    strong_label: Option<String>,
    level: u8,
    step: Option<String>,
    id: String,
}

impl Block {
    fn new(html: String, plain: String, kind: BlockKind) -> Self {
        Self {
            html,
            plain,
            kind,
            strong_label: None,
            level: 0,
            step: None,
            id: String::new(),
        }
    }
}

pub fn render_document(md: &str, meta: &DocMeta) -> RenderResult {
    let mut renderer = DocRenderer {
        pages_by_raw: meta.raw_map.clone(),
        components: Vec::new(),
    };
    let mut outline = Outline::default();
    let normalized = md.replace("\r\n", "\n").replace('\r', "\n");
    let html = renderer.render_markdown(&normalized, Some((meta, &mut outline)));
    let html = renderer.replace_placeholders(html);
    RenderResult {
        html,
        toc: outline.toc,
        sections: outline.sections,
    }
}

struct DocRenderer {
    pages_by_raw: HashMap<String, String>,
    components: Vec<String>,
}

impl DocRenderer {
    fn render_markdown_fragment(&mut self, md: &str) -> String {
        let html = self.render_markdown(md, None);
        self.replace_placeholders(html)
    }

    fn render_inline_fragment(&mut self, md: &str) -> String {
        let preprocessed = self.extract_components(md);
        let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let parser = Parser::new_ext(&preprocessed, options);
        let events: Vec<Event> = parser.collect();
        let (html, _) = self.render_inline(&events);
        self.replace_placeholders(html)
    }

    fn replace_placeholders(&self, mut html: String) -> String {
        for (index, component) in self.components.iter().enumerate() {
            let token = format!("@@ZIDREN_COMPONENT_{}@@", index);
            html = html
                .replace(&format!("<p>{}</p>", token), component)
                .replace(&token, component);
        }
        html
    }

    fn render_markdown(
        &mut self,
        md: &str,
        outline: Option<(&DocMeta, &mut Outline)>,
    ) -> String {
        let preprocessed = self.extract_components(md);
        let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
        let parser = Parser::new_ext(&preprocessed, options);
        let events: Vec<Event> = parser.collect();
        let blocks = {
            let mut event_parser = EventParser {
                renderer: self,
                events,
                pos: 0,
            };
            event_parser.parse_blocks_until(None)
        };
        let blocks = transform_tabs(blocks);
        emit_blocks(blocks, outline)
    }

    fn extract_components(&mut self, md: &str) -> String {
        let lines: Vec<&str> = md.split_inclusive('\n').collect();
        let mut out = String::new();
        let mut i = 0;
        let mut fence: Option<(char, usize)> = None;
        while i < lines.len() {
            let line = lines[i];
            let no_nl = line.strip_suffix('\n').unwrap_or(line);
            let trimmed = no_nl.trim_start_matches([' ', '\t']);
            if let Some((ch, n)) = fence {
                out.push_str(line);
                let count = trimmed.chars().take_while(|c| *c == ch).count();
                if count >= n && trimmed.chars().skip(n).all(|c| c == ' ' || c == '\t') {
                    fence = None;
                }
                i += 1;
                continue;
            }
            if let Some(ch) = trimmed.chars().next() {
                if ch == '`' || ch == '~' {
                    let count = trimmed.chars().take_while(|c| *c == ch).count();
                    if count >= 3 {
                        fence = Some((ch, count));
                        out.push_str(line);
                        i += 1;
                        continue;
                    }
                }
            }
            if trimmed.starts_with('<') {
                let rest: String = lines[i..].concat();
                let start = rest.len() - rest.trim_start().len();
                if let Some((consumed, token)) = self.parse_component_at(&rest, start, false) {
                    let end = start + consumed;
                    let newlines = rest[..end].matches('\n').count();
                    out.push('\n');
                    out.push_str(&token);
                    out.push_str("\n\n");
                    let line_end = rest[end..]
                        .find('\n')
                        .map(|p| end + p)
                        .unwrap_or(rest.len());
                    let trailing = rest[end..line_end].trim();
                    if !trailing.is_empty() {
                        let trailing = self.scan_inline_components(trailing);
                        out.push_str(&trailing);
                        out.push('\n');
                    }
                    i += newlines + 1;
                    continue;
                }
            }
            let scanned = self.scan_inline_components(no_nl);
            out.push_str(&scanned);
            if line.ends_with('\n') {
                out.push('\n');
            }
            i += 1;
        }
        out
    }

    fn scan_inline_components(&mut self, line: &str) -> String {
        let mut out = String::new();
        let mut pos = 0;
        while pos < line.len() {
            let next_tag = line[pos..].find('<').map(|p| pos + p);
            let next_code = line[pos..].find('`').map(|p| pos + p);
            match (next_tag, next_code) {
                (None, None) => {
                    out.push_str(&line[pos..]);
                    break;
                }
                (Some(tag_pos), Some(code_pos)) if code_pos < tag_pos => {
                    out.push_str(&line[pos..code_pos]);
                    let ticks = line[code_pos..]
                        .bytes()
                        .take_while(|b| *b == b'`')
                        .count();
                    let run = &line[code_pos..code_pos + ticks];
                    let after = code_pos + ticks;
                    if let Some(close_rel) = line[after..].find(run) {
                        let close_end = after + close_rel + ticks;
                        out.push_str(&line[code_pos..close_end]);
                        pos = close_end;
                    } else {
                        out.push_str(&line[code_pos..]);
                        break;
                    }
                }
                (Some(tag_pos), _) => {
                    out.push_str(&line[pos..tag_pos]);
                    let escaped = tag_pos > 0 && line.as_bytes()[tag_pos - 1] == b'\\';
                    if !escaped {
                        if let Some((consumed, token)) =
                            self.parse_component_at(line, tag_pos, true)
                        {
                            out.push_str(&token);
                            pos = tag_pos + consumed;
                            continue;
                        }
                    }
                    out.push('<');
                    pos = tag_pos + 1;
                }
                (None, Some(code_pos)) => {
                    out.push_str(&line[pos..code_pos]);
                    let ticks = line[code_pos..]
                        .bytes()
                        .take_while(|b| *b == b'`')
                        .count();
                    let run = &line[code_pos..code_pos + ticks];
                    let after = code_pos + ticks;
                    if let Some(close_rel) = line[after..].find(run) {
                        let close_end = after + close_rel + ticks;
                        out.push_str(&line[code_pos..close_end]);
                        pos = close_end;
                    } else {
                        out.push_str(&line[code_pos..]);
                        break;
                    }
                }
            }
        }
        out
    }

    fn parse_component_at(
        &mut self,
        s: &str,
        start: usize,
        inline_context: bool,
    ) -> Option<(usize, String)> {
        let bytes = s.as_bytes();
        if bytes.get(start) != Some(&b'<') {
            return None;
        }
        let first = *bytes.get(start + 1)?;
        if !first.is_ascii_uppercase() {
            return None;
        }
        let mut name_end = start + 2;
        while name_end < bytes.len()
            && (bytes[name_end].is_ascii_alphanumeric() || bytes[name_end] == b'_')
        {
            name_end += 1;
        }
        let name = &s[start + 1..name_end];
        let mut tag_end = None;
        let mut i = start;
        let mut quote: Option<u8> = None;
        let mut brace_depth = 0i32;
        while i < bytes.len() {
            let b = bytes[i];
            if let Some(q) = quote {
                if b == b'\\' {
                    i += 2;
                    continue;
                }
                if b == q {
                    quote = None;
                }
            } else {
                match b {
                    b'"' | b'\'' => quote = Some(b),
                    b'{' => brace_depth += 1,
                    b'}' => brace_depth -= 1,
                    b'>' if brace_depth == 0 => {
                        tag_end = Some(i);
                        break;
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        let tag_end = tag_end?;
        let open_tag = &s[start..=tag_end];
        let open_inner = &s[start..tag_end];
        let self_closing = open_inner.trim_end().ends_with('/');
        let (rendered, consumed) = if self_closing {
            (open_tag.to_string(), tag_end + 1 - start)
        } else {
            let closing = format!("</{}>", name);
            let after_open = tag_end + 1;
            let close_rel = s[after_open..].find(&closing)?;
            let inner_end = after_open + close_rel;
            let inner = &s[after_open..inner_end];
            let close_tag = &s[inner_end..inner_end + closing.len()];
            let inner_html = if inline_context {
                self.render_inline_fragment(inner)
            } else {
                self.render_markdown_fragment(inner)
            };
            (
                format!("{}{}{}", open_tag, inner_html, close_tag),
                inner_end + closing.len() - start,
            )
        };
        self.components.push(rendered);
        let id = self.components.len() - 1;
        Some((consumed, format!("@@ZIDREN_COMPONENT_{}@@", id)))
    }

    fn render_inline(&self, events: &[Event]) -> (String, String) {
        let mut out = String::new();
        let mut plain = String::new();
        let mut i = 0;
        while i < events.len() {
            match &events[i] {
                Event::Start(Tag::Emphasis) => out.push_str("<em>"),
                Event::End(TagEnd::Emphasis) => out.push_str("</em>"),
                Event::Start(Tag::Strong) => out.push_str("<strong>"),
                Event::End(TagEnd::Strong) => out.push_str("</strong>"),
                Event::Start(Tag::Strikethrough) => out.push_str("<s>"),
                Event::End(TagEnd::Strikethrough) => out.push_str("</s>"),
                Event::Start(Tag::Superscript) => out.push_str("<sup>"),
                Event::End(TagEnd::Superscript) => out.push_str("</sup>"),
                Event::Start(Tag::Subscript) => out.push_str("<sub>"),
                Event::End(TagEnd::Subscript) => out.push_str("</sub>"),
                Event::Start(Tag::Link { dest_url, .. }) => {
                    let resolved = self.resolve_url(dest_url);
                    out.push_str("<a href=\"");
                    out.push_str(&attr_escape(&resolved));
                    out.push_str("\">");
                }
                Event::End(TagEnd::Link) => out.push_str("</a>"),
                Event::Start(Tag::Image { dest_url, .. }) => {
                    let resolved = self.resolve_url(dest_url);
                    out.push_str("<img src=\"");
                    out.push_str(&attr_escape(&resolved));
                    out.push_str("\" alt=\"");
                }
                Event::End(TagEnd::Image) => out.push_str("\" />"),
                Event::Text(text) => {
                    out.push_str(&escape_zidren(text));
                    plain.push_str(text);
                }
                Event::Code(text) => {
                    out.push_str("<code>");
                    out.push_str(&escape_zidren(text));
                    out.push_str("</code>");
                    plain.push_str(text);
                }
                Event::Html(text) | Event::InlineHtml(text) => {
                    out.push_str(&escape_zidren(text));
                    plain.push_str(text);
                }
                Event::SoftBreak => {
                    out.push('\n');
                    plain.push(' ');
                }
                Event::HardBreak => {
                    out.push_str("<br />\n");
                    plain.push(' ');
                }
                Event::Rule => out.push_str("<hr />"),
                Event::TaskListMarker(checked) => {
                    out.push_str(if *checked {
                        "<input type=\"checkbox\" disabled checked /> "
                    } else {
                        "<input type=\"checkbox\" disabled /> "
                    });
                }
                Event::InlineMath(text) | Event::DisplayMath(text) => {
                    out.push_str(&escape_zidren(text));
                    plain.push_str(text);
                }
                Event::FootnoteReference(text) => {
                    out.push_str(&escape_zidren(text));
                    plain.push_str(text);
                }
                _ => {}
            }
            i += 1;
        }
        (out, plain)
    }

    fn resolve_url(&self, dest: &str) -> String {
        let (path, anchor) = match dest.split_once('#') {
            Some((path, anchor)) => (path, Some(anchor)),
            None => (dest, None),
        };
        if let Some(url) = self.pages_by_raw.get(path) {
            match anchor {
                Some(anchor) => format!("{}#{}", url, anchor),
                None => url.clone(),
            }
        } else {
            dest.to_string()
        }
    }
}

#[derive(Clone, Copy)]
enum Stop {
    BlockQuote,
    Item,
}

impl Stop {
    fn matches(self, end: &TagEnd) -> bool {
        match self {
            Stop::BlockQuote => matches!(end, TagEnd::BlockQuote(_)),
            Stop::Item => matches!(end, TagEnd::Item),
        }
    }
}

struct EventParser<'e, 'r> {
    renderer: &'r mut DocRenderer,
    events: Vec<Event<'e>>,
    pos: usize,
}

fn is_inline_event(event: &Event) -> bool {
    matches!(
        event,
        Event::Start(
            Tag::Emphasis
                | Tag::Strong
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript
                | Tag::Link { .. }
                | Tag::Image { .. }
        ) | Event::End(
            TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript
                | TagEnd::Link
                | TagEnd::Image
        ) | Event::Text(_)
            | Event::Code(_)
            | Event::Html(_)
            | Event::InlineHtml(_)
            | Event::SoftBreak
            | Event::HardBreak
            | Event::FootnoteReference(_)
            | Event::TaskListMarker(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
    )
}

impl<'e, 'r> EventParser<'e, 'r> {
    fn parse_blocks_until(&mut self, stop: Option<Stop>) -> Vec<Block> {
        let mut blocks = Vec::new();
        while self.pos < self.events.len() {
            if let Some(stop_kind) = stop {
                if let Event::End(end) = &self.events[self.pos] {
                    if stop_kind.matches(end) {
                        self.pos += 1;
                        break;
                    }
                }
            }
            let event = self.events[self.pos].clone();
            match event {
                Event::Start(Tag::Paragraph) => {
                    self.pos += 1;
                    let start = self.pos;
                    while self.pos < self.events.len()
                        && !matches!(self.events[self.pos], Event::End(TagEnd::Paragraph))
                    {
                        self.pos += 1;
                    }
                    let end = self.pos;
                    if self.pos < self.events.len() {
                        self.pos += 1;
                    }
                    let slice = &self.events[start..end];
                    let (inline_html, plain) = self.renderer.render_inline(slice);
                    let html = format!("<p>{}</p>", inline_html);
                    let mut block = Block::new(html.clone(), plain, BlockKind::Paragraph);
                    if slice.len() == 3 {
                        if let (
                            Event::Start(Tag::Strong),
                            Event::Text(label),
                            Event::End(TagEnd::Strong),
                        ) = (&slice[0], &slice[1], &slice[2])
                        {
                            block.strong_label = Some(label.to_string());
                        }
                    }
                    if slice.len() >= 4 {
                        if let (
                            Event::Start(Tag::Strong),
                            Event::Text(method),
                            Event::End(TagEnd::Strong),
                        ) = (&slice[0], &slice[1], &slice[2])
                        {
                            if method.as_ref() == "GET" || method.as_ref() == "POST" {
                                let rest = &slice[3..];
                                let (rest_html, rest_plain) = self.renderer.render_inline(rest);
                                let rest_html = rest_html.trim_start_matches(' ');
                                let rest_plain = rest_plain.trim_start_matches(' ');
                                let html = format!(
                                    "<div class=\"endpoint\"><b>{}</b>{}</div>",
                                    method, rest_html
                                );
                                let plain = format!("{} {}", method, rest_plain);
                                let mut endpoint =
                                    Block::new(html, plain, BlockKind::Endpoint);
                                endpoint.strong_label = None;
                                blocks.push(endpoint);
                                continue;
                            }
                        }
                    }
                    blocks.push(block);
                }
                Event::Start(Tag::Heading { level, .. }) => {
                    self.pos += 1;
                    let start = self.pos;
                    while self.pos < self.events.len()
                        && !matches!(self.events[self.pos], Event::End(TagEnd::Heading(_)))
                    {
                        self.pos += 1;
                    }
                    let end = self.pos;
                    if self.pos < self.events.len() {
                        self.pos += 1;
                    }
                    let slice = &self.events[start..end];
                    let (mut html, mut plain) = self.renderer.render_inline(slice);
                    let lvl = heading_number(level);
                    let mut step = None;
                    if lvl == 2 {
                        if let Some((num, rest)) = split_step(&plain) {
                            let prefix = format!("{}. ", num);
                            if html.starts_with(&prefix) {
                                html = html[prefix.len()..].to_string();
                            }
                            step = Some(num);
                            plain = rest;
                        }
                    }
                    let id = slugify(&plain);
                    blocks.push(Block {
                        html,
                        plain,
                        kind: BlockKind::Heading,
                        strong_label: None,
                        level: lvl,
                        step,
                        id,
                    });
                }
                Event::Start(Tag::CodeBlock(kind)) => {
                    self.pos += 1;
                    let mut source = String::new();
                    while self.pos < self.events.len()
                        && !matches!(self.events[self.pos], Event::End(TagEnd::CodeBlock))
                    {
                        if let Event::Text(text) = &self.events[self.pos] {
                            source.push_str(text);
                        }
                        self.pos += 1;
                    }
                    if self.pos < self.events.len() {
                        self.pos += 1;
                    }
                    if source.ends_with('\n') {
                        source.pop();
                    }
                    let lang = match kind {
                        CodeBlockKind::Fenced(info) => info
                            .split_whitespace()
                            .next()
                            .filter(|v| !v.is_empty())
                            .unwrap_or("text")
                            .to_string(),
                        CodeBlockKind::Indented => "text".to_string(),
                    };
                    let code_html = highlight(&source, &lang);
                    let html = format!(
                        "<div class=\"snippet\"><span class=\"lang\">{}</span><pre><code class=\"language-{}\">{}</code></pre></div>",
                        escape_html(&lang),
                        escape_html(&lang),
                        code_html
                    );
                    blocks.push(Block::new(html, source, BlockKind::Code));
                }
                Event::Start(Tag::List(start)) => {
                    let ordered = start.is_some();
                    let block = self.parse_list(ordered);
                    blocks.push(block);
                }
                Event::Start(Tag::BlockQuote(_)) => {
                    self.pos += 1;
                    let inner = self.parse_blocks_until(Some(Stop::BlockQuote));
                    let mut content = String::new();
                    let mut plain = String::new();
                    for (idx, block) in inner.iter().enumerate() {
                        if idx > 0 {
                            content.push(' ');
                            plain.push(' ');
                        }
                        let mut part = block.html.clone();
                        if part.starts_with("<p>") && part.ends_with("</p>") {
                            part = part[3..part.len() - 4].to_string();
                        }
                        content.push_str(&part);
                        plain.push_str(&block.plain);
                    }
                    let html = format!("<div class=\"auth-note\">{}</div>", content);
                    blocks.push(Block::new(html, plain, BlockKind::Quote));
                }
                Event::Start(Tag::Table(_)) => {
                    let block = self.parse_table();
                    blocks.push(block);
                }
                Event::Rule => {
                    self.pos += 1;
                    blocks.push(Block::new("<hr />".to_string(), String::new(), BlockKind::Rule));
                }
                Event::Html(text) | Event::InlineHtml(text) => {
                    self.pos += 1;
                    let html = format!("<p>{}</p>", escape_zidren(&text));
                    blocks.push(Block::new(html, text.to_string(), BlockKind::Paragraph));
                }
                _ if is_inline_event(&event) => {
                    let start = self.pos;
                    while self.pos < self.events.len()
                        && is_inline_event(&self.events[self.pos])
                    {
                        self.pos += 1;
                    }
                    let (html, plain) = self.renderer.render_inline(&self.events[start..self.pos]);
                    blocks.push(Block::new(
                        format!("<p>{}</p>", html),
                        plain,
                        BlockKind::Paragraph,
                    ));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        blocks
    }

    fn parse_list(&mut self, ordered: bool) -> Block {
        self.pos += 1;
        let mut items = String::new();
        let mut plain = String::new();
        while self.pos < self.events.len() {
            match self.events[self.pos].clone() {
                Event::Start(Tag::Item) => {
                    self.pos += 1;
                    let inner = self.parse_blocks_until(Some(Stop::Item));
                    let mut content = String::new();
                    for block in inner {
                        if !plain.is_empty() {
                            plain.push(' ');
                        }
                        plain.push_str(&block.plain);
                        let mut part = block.html;
                        if part.starts_with("<p>") && part.ends_with("</p>") {
                            part = part[3..part.len() - 4].to_string();
                        }
                        content.push_str(&part);
                    }
                    items.push_str("<li>");
                    items.push_str(&content);
                    items.push_str("</li>");
                }
                Event::End(TagEnd::List(_)) => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        let tag = if ordered { "ol" } else { "ul" };
        Block::new(
            format!("<{tag}>{items}</{tag}>"),
            plain,
            BlockKind::List,
        )
    }

    fn parse_table(&mut self) -> Block {
        self.pos += 1;
        let mut rows = String::new();
        let mut plain = String::new();
        while self.pos < self.events.len() {
            match self.events[self.pos].clone() {
                Event::Start(Tag::TableHead) => {
                    self.pos += 1;
                }
                Event::End(TagEnd::TableHead) => {
                    self.pos += 1;
                }
                Event::Start(Tag::TableRow) => {
                    rows.push_str("<tr>");
                    self.pos += 1;
                }
                Event::End(TagEnd::TableRow) => {
                    rows.push_str("</tr>");
                    self.pos += 1;
                }
                Event::Start(Tag::TableCell) => {
                    self.pos += 1;
                    let start = self.pos;
                    while self.pos < self.events.len()
                        && !matches!(self.events[self.pos], Event::End(TagEnd::TableCell))
                    {
                        self.pos += 1;
                    }
                    let end = self.pos;
                    if self.pos < self.events.len() {
                        self.pos += 1;
                    }
                    let (cell_html, cell_plain) =
                        self.renderer.render_inline(&self.events[start..end]);
                    rows.push_str("<td>");
                    rows.push_str(&cell_html);
                    rows.push_str("</td>");
                    plain.push(' ');
                    plain.push_str(&cell_plain);
                }
                Event::End(TagEnd::Table) => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    self.pos += 1;
                }
            }
        }
        Block::new(
            format!(
                "<div class=\"overflow-x-auto\"><table>{}</table></div>",
                rows
            ),
            plain,
            BlockKind::Table,
        )
    }
}

fn split_step(plain: &str) -> Option<(String, String)> {
    let bytes = plain.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && bytes.get(i) == Some(&b'.') && bytes.get(i + 1) == Some(&b' ') {
        Some((plain[..i].to_string(), plain[i + 2..].to_string()))
    } else {
        None
    }
}

fn transform_tabs(blocks: Vec<Block>) -> Vec<Block> {
    let mut out: Vec<Block> = Vec::new();
    let mut i = 0;
    let mut example_id = 0;
    while i < blocks.len() {
        let is_client = blocks[i].strong_label.as_deref() == Some("Client")
            && blocks[i].html == "<p><strong>Client</strong></p>";
        if is_client
            && i + 3 < blocks.len()
            && blocks[i + 1].kind == BlockKind::Code
            && blocks[i + 2].strong_label.as_deref() == Some("Server")
            && blocks[i + 2].html == "<p><strong>Server</strong></p>"
            && blocks[i + 3].kind == BlockKind::Code
        {
            let mut endpoint = String::new();
            let mut endpoint_plain = String::new();
            if let Some(last) = out.last() {
                if last.kind == BlockKind::Endpoint {
                    if let Some(last) = out.pop() {
                        endpoint = last.html;
                        endpoint_plain = last.plain;
                    }
                }
            }
            example_id += 1;
            let client = blocks[i + 1].html.clone();
            let server = blocks[i + 3].html.clone();
            let html = format!(
                "<div class=\"auth-example\">\
<input class=\"tab-input client\" type=\"radio\" name=\"example-{id}\" id=\"example-{id}-tab-0\" checked />\
<input class=\"tab-input server\" type=\"radio\" name=\"example-{id}\" id=\"example-{id}-tab-1\" />\
{endpoint}\
<div class=\"example-tabs\" role=\"tablist\" aria-label=\"Client and server examples\">\
<label class=\"tab-client\" for=\"example-{id}-tab-0\">Client</label>\
<label class=\"tab-server\" for=\"example-{id}-tab-1\">Server</label>\
</div>\
<div class=\"example-panel client\" role=\"tabpanel\"><b>Client</b>{client}</div>\
<div class=\"example-panel server\" role=\"tabpanel\"><b>Server</b>{server}</div>\
</div>",
                id = example_id,
                endpoint = endpoint,
                client = client,
                server = server,
            );
            let plain = format!(
                "{} Client {} Server {}",
                endpoint_plain, blocks[i + 1].plain, blocks[i + 3].plain
            );
            out.push(Block::new(html, plain, BlockKind::Tabs));
            i += 4;
            continue;
        }
        out.push(blocks[i].clone());
        i += 1;
    }
    out
}

fn emit_blocks(
    blocks: Vec<Block>,
    outline: Option<(&DocMeta, &mut Outline)>,
) -> String {
    let mut html = String::new();
    let mut steps_open = false;
    let mut outline = outline;
    for block in blocks {
        match block.kind {
            BlockKind::Heading => {
                if block.level == 1 {
                    if let Some((meta, out)) = outline.as_mut() {
                        out.sections.push(SearchSection {
                            title: meta.title.to_string(),
                            heading: meta.group.to_string(),
                            url: meta.url.to_string(),
                            text: String::new(),
                        });
                    }
                    html.push_str("<h1>");
                    html.push_str(&block.html);
                    html.push_str("</h1>\n");
                } else {
                    if let Some(step) = &block.step {
                        if !steps_open {
                            html.push_str("<div class=\"auth-steps\">");
                            steps_open = true;
                        }
                        html.push_str(&format!(
                            "<h2 id=\"{}\"><span class=\"step-number\">{}</span>{}</h2>\n",
                            attr_escape(&block.id),
                            escape_html(step),
                            block.html
                        ));
                    } else {
                        if steps_open {
                            html.push_str("</div>");
                            steps_open = false;
                        }
                        html.push_str(&format!(
                            "<h2 id=\"{}\">{}</h2>\n",
                            attr_escape(&block.id),
                            block.html
                        ));
                    }
                    if let Some((meta, out)) = outline.as_mut() {
                        out.toc.push_str(&format!(
                            "<a href=\"#{}\">{}</a>",
                            attr_escape(&block.id),
                            escape_html(&block.plain)
                        ));
                        out.sections.push(SearchSection {
                            title: meta.title.to_string(),
                            heading: block.plain.clone(),
                            url: format!("{}#{}", meta.url, block.id),
                            text: String::new(),
                        });
                    }
                }
            }
            _ => {
                if let Some((meta, out)) = outline.as_mut() {
                    if meta.slug != "features" {
                        if let Some(section) = out.sections.last_mut() {
                            if !block.plain.is_empty() {
                                section.text.push(' ');
                                section.text.push_str(&block.plain);
                            }
                        }
                    }
                }
                html.push_str(&block.html);
                html.push('\n');
            }
        }
    }
    if steps_open {
        html.push_str("</div>");
    }
    html
}


#[cfg(test)]
mod tests {
    use super::*;

    fn render(md: &str) -> String {
        let mut raw_map = HashMap::new();
        raw_map.insert("/docs/test.md".to_string(), "/docs/test".to_string());
        let meta = DocMeta {
            slug: "test",
            group: "Test",
            title: "Test",
            url: "/docs/test",
            raw_map: &raw_map,
        };
        render_document(md, &meta).html
    }

    #[test]
    fn renders_zidren_components_from_markdown() {
        let html = render(
            "# Test\n\n<Plan title=\"Starter\" rate={8} />\n\n<Card title=\"Featured\">\n\n**Bold** content with a [link](/docs/test.md).\n\n</Card>\n\nHello <Badge>New</Badge> world.\n\n```zidren\n<Plan title=\"Ignored\" rate={99} />\n```\n",
        );
        assert!(html.contains("<Plan title=\"Starter\" rate={8} />"));
        assert!(html.contains("<Card title=\"Featured\"><p><strong>Bold</strong> content with a <a href=\"/docs/test\">link</a>.</p>"));
        assert!(html.contains("</Card>"));
        assert!(html.contains("Hello <Badge>New</Badge> world."));
        assert!(html.contains("class=\"language-zidren\"") && html.contains("Ignored"));
        assert!(!html.contains("<Plan title=\"Ignored\""));
        assert!(!html.contains("@@ZIDREN_COMPONENT"));
    }

    #[test]
    fn ignores_components_in_inline_code() {
        let html = render("Write `<Plan title=\"Starter\" rate={8} />` in Markdown.");
        assert!(html.contains("&lt;Plan"));
        assert!(!html.contains("<Plan"));
    }
}
