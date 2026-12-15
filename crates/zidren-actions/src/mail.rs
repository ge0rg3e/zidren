use crate::{Context, Error, Result, invalid};
use lettre::message::{MultiPart, SinglePart};
use lettre::transport::smtp::client::{Certificate, Tls, TlsParameters};
use lettre::{
    Address, Message, SmtpTransport, Transport, transport::smtp::authentication::Credentials,
};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(feature = "database")]
use std::sync::{
    Mutex,
    mpsc::{self, SyncSender},
};

#[derive(Clone)]
pub(super) enum Mailer {
    Off,
    Preview(PathBuf),
    Relay {
        from: Address,
        smtp: Arc<SmtpTransport>,
        #[cfg(feature = "database")]
        accounts: Arc<Mutex<Option<SyncSender<Mail>>>>,
        #[cfg(feature = "database")]
        thread: Arc<Mutex<Option<std::thread::JoinHandle<()>>>>,
    },
    #[cfg(all(feature = "database", test))]
    Capture(SyncSender<Mail>),
}

#[cfg(feature = "database")]
pub(super) struct Mail {
    pub to: Address,
    pub subject: &'static str,
    pub code: String,
    pub intro: Option<String>,
}

#[cfg(feature = "database")]
impl Mail {
    fn body(&self) -> String {
        format!(
            "{}\n\nCode: {}\n\nThis code expires in 15 minutes. If you did not request it, ignore this email.",
            self.intro.as_deref().unwrap_or(self.subject),
            self.code
        )
    }
}

impl Mailer {
    pub fn configure(dev: bool, loopback: bool) -> io::Result<Self> {
        if dev {
            return Ok(if loopback {
                Self::Preview(".zidren/mail".into())
            } else {
                Self::Off
            });
        }
        let keys = [
            "ZIDREN_SMTP_HOST",
            "ZIDREN_SMTP_USER",
            "ZIDREN_SMTP_PASSWORD",
            "ZIDREN_MAIL_FROM",
        ];
        if keys
            .iter()
            .chain(["ZIDREN_SMTP_PORT", "ZIDREN_SMTP_TLS", "ZIDREN_SMTP_CA"].iter())
            .all(|key| std::env::var_os(key).is_none())
        {
            return Ok(Self::Off);
        }
        let required = |key: &str| {
            std::env::var(key)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| io::Error::other(format!("Missing {key}")))
        };
        let from = address(&required(keys[3])?)
            .map_err(|_| io::Error::other("Invalid ZIDREN_MAIL_FROM"))?;
        let host = required(keys[0])?;
        let tls = std::env::var_os("ZIDREN_SMTP_TLS").unwrap_or_else(|| "implicit".into());
        let (relay, default_port) = match tls.to_str() {
            Some("implicit") => (SmtpTransport::relay(&host), 465),
            Some("starttls") => (SmtpTransport::starttls_relay(&host), 587),
            _ => {
                return Err(io::Error::other(
                    "ZIDREN_SMTP_TLS must be implicit or starttls",
                ));
            }
        };
        let port = if std::env::var_os("ZIDREN_SMTP_PORT").is_some() {
            required("ZIDREN_SMTP_PORT")?
                .parse::<u16>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or_else(|| io::Error::other("Invalid ZIDREN_SMTP_PORT"))?
        } else {
            default_port
        };
        let mut relay = relay.map_err(|_| io::Error::other("Invalid ZIDREN_SMTP_HOST"))?;
        if let Some(path) = std::env::var_os("ZIDREN_SMTP_CA") {
            let bad_ca = || io::Error::other("Invalid ZIDREN_SMTP_CA");
            let pem = std::fs::read(path).map_err(|_| bad_ca())?;
            let cert = Certificate::from_pem(&pem).map_err(|_| bad_ca())?;
            let params = TlsParameters::builder(host)
                .add_root_certificate(cert)
                .build()
                .map_err(|_| bad_ca())?;
            relay = relay.tls(if tls == "starttls" {
                Tls::Required(params)
            } else {
                Tls::Wrapper(params)
            });
        }
        let smtp = Arc::new(
            relay
                .port(port)
                .credentials(Credentials::new(required(keys[1])?, required(keys[2])?))
                .timeout(Some(std::time::Duration::from_secs(10)))
                .build(),
        );
        #[cfg(feature = "database")]
        let (accounts, thread) = Self::account_queue(from.clone(), smtp.clone())?;
        Ok(Self::Relay {
            #[cfg(feature = "database")]
            accounts: Arc::new(Mutex::new(Some(accounts))),
            #[cfg(feature = "database")]
            thread: Arc::new(Mutex::new(Some(thread))),
            smtp,
            from,
        })
    }

    pub(super) fn worker(dev: bool) -> Result<Self> {
        let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let local = host == "localhost"
            || host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback());
        Self::configure(dev, local).map_err(|e| Error::Internal(e.to_string()))
    }

    #[cfg(feature = "database")]
    fn account_queue(
        from: Address,
        smtp: Arc<SmtpTransport>,
    ) -> io::Result<(SyncSender<Mail>, std::thread::JoinHandle<()>)> {
        let (tx, rx) = mpsc::sync_channel::<Mail>(64);
        let thread = std::thread::Builder::new()
            .name("zidren-mail".into())
            .spawn(move || {
                for mail in rx {
                    let message = Message::builder()
                        .from(from.clone().into())
                        .to(mail.to.clone().into())
                        .subject(mail.subject)
                        .body(mail.body());
                    if !message.is_ok_and(|msg| smtp.send(&msg).is_ok()) {
                        eprintln!("Zidren could not deliver an account email");
                    }
                }
            })?;
        Ok((tx, thread))
    }

    #[cfg(feature = "database")]
    pub fn send(&self, mail: Mail) -> io::Result<()> {
        match self {
            Self::Off => Err(io::Error::other("Mail is disabled")),
            #[cfg(test)]
            Self::Capture(tx) => tx
                .try_send(mail)
                .map_err(|_| io::Error::other("Mail queue unavailable")),
            Self::Relay { accounts, .. } => accounts
                .lock()
                .map_err(|_| io::Error::other("Mail queue unavailable"))?
                .as_ref()
                .ok_or_else(|| io::Error::other("Mail queue unavailable"))?
                .try_send(mail)
                .map_err(|_| io::Error::other("Mail queue unavailable")),
            Self::Preview(dir) => preview(dir, &format!("To: {}\n{}", mail.to, mail.body())),
        }
    }

    /// Stop accepting account mail, drain accepted messages, then join the
    /// delivery thread. Application messages are sent synchronously.
    pub(super) fn shutdown(&self) {
        let Self::Relay {
            #[cfg(feature = "database")]
            accounts,
            #[cfg(feature = "database")]
            thread,
            ..
        } = self
        else {
            return;
        };
        #[cfg(feature = "database")]
        {
            if let Ok(mut sender) = accounts.lock() {
                sender.take();
            }
            if let Ok(mut handle) = thread.lock()
                && let Some(handle) = handle.take()
            {
                let _ = handle.join();
            }
        }
    }
}

fn preview(dir: &Path, content: &str) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for entry in std::fs::read_dir(dir)?.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|s| s == "txt")
            && path
                .file_stem()
                .and_then(|v| v.to_str())
                .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            && entry
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|time| time.elapsed().is_ok_and(|age| age.as_secs() >= 900))
        {
            let _ = std::fs::remove_file(path);
        }
    }
    let path = dir.join(format!("{}.txt", crate::transient::random_token()));
    let mut options = std::fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    writeln!(options.open(path)?, "{content}")
}

impl Context {
    /// Compose one application email. Delivery happens only on send().
    pub fn mail(&self) -> Email<'_> {
        Email {
            mailer: &self.mailer,
            to: String::new(),
            reply_to: None,
            subject: String::new(),
            text: None,
            html: None,
        }
    }
    pub fn mail_enabled(&self) -> bool {
        !matches!(self.mailer, Mailer::Off)
    }
    pub fn mail_preview(&self) -> bool {
        matches!(self.mailer, Mailer::Preview(_))
    }
}

/// One recipient per message. The sender always comes from server configuration.
#[must_use = "call send() to deliver the email"]
pub struct Email<'a> {
    mailer: &'a Mailer,
    to: String,
    reply_to: Option<String>,
    subject: String,
    text: Option<String>,
    html: Option<String>,
}

fn address(value: &str) -> Result<Address> {
    if value.len() > 254 || value.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(invalid("Expected one email address."));
    }
    value
        .parse()
        .map_err(|_| invalid("Expected one email address."))
}

type TemplateLoader = fn(&str) -> std::result::Result<zidren_runtime::MailTemplate, String>;
static TEMPLATES: std::sync::OnceLock<TemplateLoader> = std::sync::OnceLock::new();

#[doc(hidden)]
pub fn register_mail_templates(loader: TemplateLoader) {
    TEMPLATES
        .set(loader)
        .expect("Mail templates already registered");
}

fn template(name: &str) -> std::result::Result<zidren_runtime::MailTemplate, String> {
    if !zidren_runtime::MailTemplate::valid_name(name) {
        return Err("Invalid email template name".into());
    }
    TEMPLATES.get().ok_or("No email templates registered")?(name)
}

// Local sample data only. The preview never reads the inbox or makes a delivery.
pub(super) fn preview_template(name: &str) -> crate::Response {
    use axum::{
        http::{StatusCode, header},
        response::{Html, IntoResponse},
    };
    let render = || -> std::result::Result<String, String> {
        let template = template(name)?;
        let sample = Path::new("app/emails").join(format!("{name}.json"));
        let props = match std::fs::symlink_metadata(&sample) {
            Ok(m) if m.is_file() && m.len() <= 256 * 1024 => {
                let raw = std::fs::read(sample).map_err(|_| "Cannot read sample props")?;
                serde_json::from_slice(&raw).map_err(|e| format!("Invalid sample props: {e}"))?
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => serde_json::json!({}),
            _ => return Err("Use a regular JSON sample up to 256 KiB".into()),
        };
        Ok(template.render(props)?.html)
    };
    let mut response = match render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => (StatusCode::UNPROCESSABLE_ENTITY, e).into_response(),
    };
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    let policy = "default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; sandbox";
    headers.insert(header::CONTENT_SECURITY_POLICY, policy.parse().unwrap());
    response
}

impl Email<'_> {
    /// Render a named app/emails template with one JSON object and deliver it.
    pub fn send_template(mut self, name: &str, props: impl serde::Serialize) -> Result<()> {
        let props = serde_json::to_value(props)
            .map_err(|_| Error::Internal("Could not serialize email props.".into()))?;
        let rendered = template(name)
            .and_then(|view| view.render(props))
            .map_err(Error::Internal)?;
        if self.subject.is_empty() {
            self.subject = rendered.subject;
        }
        if self.text.is_none() {
            self.text = rendered.text;
        }
        self.html(rendered.html).send()
    }

    pub fn to(mut self, address: impl Into<String>) -> Self {
        self.to = address.into();
        self
    }

    pub fn reply_to(mut self, address: impl Into<String>) -> Self {
        self.reply_to = Some(address.into());
        self
    }

    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = subject.into();
        self
    }

    pub fn text(mut self, body: impl Into<String>) -> Self {
        self.text = Some(body.into());
        self
    }

    /// Accepts trusted HTML. Escape interpolated text with escape_html().
    pub fn html(mut self, body: impl Into<String>) -> Self {
        self.html = Some(body.into());
        self
    }

    fn validate(&self) -> Result<(Address, Option<Address>)> {
        let to = address(&self.to)?;
        let reply = self.reply_to.as_deref().map(address).transpose()?;
        if self.subject.trim().is_empty()
            || self.subject.len() > 255
            || self.subject.chars().any(char::is_control)
        {
            return Err(invalid("Use a single-line subject of 1 to 255 bytes."));
        }
        let bodies = [self.text.as_ref(), self.html.as_ref()];
        if bodies.iter().all(Option::is_none)
            || bodies
                .iter()
                .flatten()
                .any(|b| b.trim().is_empty() || b.contains('\0'))
            || bodies.iter().flatten().map(|b| b.len()).sum::<usize>() > 256 * 1024
        {
            return Err(invalid(
                "Supply non-empty text or HTML up to 256 KiB combined.",
            ));
        }
        Ok((to, reply))
    }

    fn message(self, from: Address, to: Address, reply: Option<Address>) -> Result<Message> {
        let mut builder = Message::builder()
            .from(from.into())
            .to(to.into())
            .subject(self.subject);
        if let Some(address) = reply {
            builder = builder.reply_to(address.into());
        }
        match (self.text, self.html) {
            (Some(plain), Some(html)) => {
                builder.multipart(MultiPart::alternative_plain_html(plain, html))
            }
            (Some(plain), None) => builder.singlepart(SinglePart::plain(plain)),
            (None, Some(html)) => builder.singlepart(SinglePart::html(html)),
            (None, None) => return Err(invalid("Missing email body.")),
        }
        .map_err(|_| invalid("Could not compose email."))
    }

    /// Write a local preview or wait for the SMTP relay to accept the message.
    /// A relay error is returned to the caller, including inside a background job.
    pub fn send(self) -> Result<()> {
        let (to, reply) = self.validate()?;
        match self.mailer {
            Mailer::Preview(dir) => {
                let mut out = format!("To: {to}\nSubject: {}\n", self.subject);
                if let Some(addr) = reply {
                    out.push_str(&format!("Reply-To: {addr}\n"));
                }
                if let Some(text) = self.text {
                    out.push_str(&format!("\n{text}\n"));
                }
                if let Some(html) = self.html {
                    out.push_str(&format!("\n[HTML]\n{html}"));
                }
                preview(dir, &out)
                    .map_err(|_| Error::Internal("Could not save mail preview.".into()))
            }
            Mailer::Relay { from, smtp, .. } => {
                let msg = self.message(from.clone(), to, reply)?;
                smtp.send(&msg)
                    .map(|_| ())
                    .map_err(|_| Error::Internal("SMTP delivery failed.".into()))
            }
            _ => Err(Error::Internal("Mail is disabled.".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(mailer: &Mailer) -> Email<'_> {
        Email {
            mailer,
            to: "team@example.org".into(),
            reply_to: None,
            subject: "Receipt".into(),
            text: None,
            html: None,
        }
    }

    #[test]
    fn local_mail_rejects_bad_headers_and_bodies_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let mailer = Mailer::Preview(dir.path().into());
        let email = || sample(&mailer).text("hello");
        for bad in [
            email().subject("hello\r\nBcc: other@example.org"),
            email().subject("a".repeat(256)),
            email().to("a@example.org,b@example.org"),
            email().to("bad"),
            email().reply_to("a@example.org\n"),
            email().text(" "),
            email().html("b".repeat(256 * 1024)),
            sample(&mailer),
        ] {
            assert!(matches!(bad.send(), Err(Error::Invalid(_))));
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        email()
            .reply_to("reply@example.org")
            .html("<b>hello</b>")
            .send()
            .unwrap();
        let entry = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap();
        let contents = std::fs::read_to_string(entry.path()).unwrap();
        assert!(contents.contains("Subject: Receipt\nReply-To: reply@example.org"));
        assert!(contents.contains("\nhello\n"));
        assert!(contents.contains("[HTML]\n<b>hello</b>"));
        assert!(!contents.contains("Code:"));
        assert!(matches!(
            sample(&Mailer::Off).text("hello").send(),
            Err(Error::Internal(_))
        ));
        assert!(matches!(
            Mailer::configure(true, false).unwrap(),
            Mailer::Off
        ));
    }

    #[test]
    fn compose_single_and_multipart_messages() {
        let mailer = Mailer::Off;
        let base = || sample(&mailer).reply_to("reply@example.org");
        for (msg, plain, html) in [
            (base().text("hello"), true, false),
            (base().html("<b>hello</b>"), false, true),
            (base().text("hello").html("<b>hello</b>"), true, true),
        ] {
            let (to, reply) = msg.validate().unwrap();
            let mime = msg
                .message(address("from@example.org").unwrap(), to, reply)
                .unwrap()
                .formatted();
            let text = String::from_utf8(mime).unwrap();
            assert!(text.contains("Reply-To: reply@example.org"));
            assert_eq!(text.contains("multipart/alternative"), plain && html);
            assert_eq!(text.contains("text/plain"), plain);
            assert_eq!(text.contains("text/html"), html);
        }
    }
}
