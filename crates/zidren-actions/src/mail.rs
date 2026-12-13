use super::*;
use lettre::{
    Address, Message, SmtpTransport, Transport, transport::smtp::authentication::Credentials,
};
use std::io::{self, Write};
use std::sync::mpsc::{self, SyncSender};

#[derive(Clone)]
pub(super) enum Mailer {
    Off,
    Preview(PathBuf),
    Smtp(SyncSender<Mail>),
}

pub(super) struct Mail {
    pub to: Address,
    pub subject: &'static str,
    pub code: String,
    pub invitation: Option<String>,
}

impl Mail {
    fn body(&self) -> String {
        format!(
            "{}\n\nCode: {}\n\nThis code expires in 15 minutes. If you did not request it, ignore this email.",
            self.invitation.as_deref().unwrap_or(self.subject),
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
        if keys.iter().all(|key| std::env::var_os(key).is_none()) {
            return Ok(Self::Off);
        }
        let required = |key: &str| {
            std::env::var(key)
                .ok()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| io::Error::other(format!("Missing {key}")))
        };
        let from: Address = required(keys[3])?
            .parse()
            .map_err(|_| io::Error::other("Invalid ZIDREN_MAIL_FROM"))?;
        let smtp = SmtpTransport::relay(&required(keys[0])?)
            .map_err(|_| io::Error::other("Invalid ZIDREN_SMTP_HOST"))?
            .credentials(Credentials::new(required(keys[1])?, required(keys[2])?))
            .timeout(Some(std::time::Duration::from_secs(10)))
            .build();
        let (tx, rx) = mpsc::sync_channel::<Mail>(64);
        std::thread::Builder::new()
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
        Ok(Self::Smtp(tx))
    }

    pub fn send(&self, mail: Mail) -> io::Result<()> {
        match self {
            Self::Off => Err(io::Error::other("Mail is disabled")),
            Self::Smtp(tx) => tx
                .try_send(mail)
                .map_err(|_| io::Error::other("Mail queue unavailable")),
            Self::Preview(dir) => {
                std::fs::create_dir_all(dir)?;
                for entry in std::fs::read_dir(dir)?.flatten() {
                    let path = entry.path();
                    if path.extension().is_some_and(|s| s == "txt")
                        && path.file_stem().and_then(|v| v.to_str()).is_some_and(|s| {
                            s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
                        })
                        && entry
                            .metadata()
                            .and_then(|m| m.modified())
                            .is_ok_and(|time| time.elapsed().is_ok_and(|age| age.as_secs() >= 900))
                    {
                        let _ = std::fs::remove_file(path);
                    }
                }
                let path = dir.join(format!("{}.txt", super::auth::random_token()));
                let mut options = std::fs::OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                writeln!(options.open(path)?, "To: {}\n{}", mail.to, mail.body())
            }
        }
    }
}

impl Context {
    pub fn mail_enabled(&self) -> bool {
        !matches!(self.mailer, Mailer::Off)
    }
    pub fn mail_preview(&self) -> bool {
        matches!(self.mailer, Mailer::Preview(_))
    }
}
