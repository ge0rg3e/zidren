use super::{Op, Params, RenderMode, Renderer, Result, Templates, Value, escape};

/// Server-only view, separate from the site's public route templates.
pub struct MailTemplate {
    pub props: Vec<(String, bool)>,
    pub ops: Vec<Op>,
    pub css: String,
}

pub struct RenderedMail {
    pub subject: String,
    pub text: Option<String>,
    pub html: String,
}

impl MailTemplate {
    pub fn valid_name(name: &str) -> bool {
        (1..=64).contains(&name.len())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    }

    pub fn render(self, props: serde_json::Value) -> Result<RenderedMail> {
        let Value::Object(props) = Value::try_from(props)? else {
            return Err("Supply email props as an object".into());
        };
        for (key, required) in &self.props {
            if *required && !props.contains_key(key) {
                return Err(format!("Missing required email prop '{key}'"));
            }
        }
        for key in props.keys() {
            if !self.props.iter().any(|(name, _)| name == key) {
                return Err(format!("Unknown email prop '{key}'"));
            }
        }
        let templates = Templates::from([("mail".into(), self.ops)]);
        let view = Renderer {
            templates: &templates,
            params: &Params::new(),
        }
        .fragment_in("mail", "", &[], props, RenderMode::Server)?;
        let subject = view.title.ok_or("Missing email subject")?;
        if subject.len() > 255 || subject.chars().any(char::is_control) {
            return Err("Invalid email subject".into());
        }
        if view.html.trim().is_empty() {
            return Err("Empty email body".into());
        }
        let style = if self.css.is_empty() {
            String::new()
        } else {
            format!("<style>{}</style>", self.css)
        };
        let html = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>{}</title>{style}</head><body>{}</body></html>",
            escape(&subject),
            view.html
        );
        if html.len() + view.description.as_deref().map_or(0, str::len) > 256 * 1024 {
            return Err("Rendered message exceeds 256 KiB".into());
        }
        Ok(RenderedMail {
            subject,
            text: view.description,
            html,
        })
    }
}
