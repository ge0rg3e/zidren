use std::sync::OnceLock;

#[derive(Default)]
pub(crate) struct RequestAuth {
    pub token: Option<String>,
    pub output: OnceLock<String>,
    secure: bool,
}

impl RequestAuth {
    pub fn new(cookies: &str, secure: bool) -> Self {
        let name = Self::name(secure);
        let mut values = cookies.split(';').filter_map(|pair| {
            let (key, value) = pair.trim().split_once('=')?;
            (key == name).then_some(value)
        });
        let token = values
            .next()
            .filter(|v| {
                values.next().is_none() && v.len() == 64 && v.bytes().all(|c| c.is_ascii_hexdigit())
            })
            .map(str::to_owned);
        Self {
            token,
            secure,
            output: OnceLock::new(),
        }
    }

    fn name(secure: bool) -> &'static str {
        if secure {
            "__Host-zidren-auth"
        } else {
            "zidren_auth"
        }
    }

    pub fn set(&self, token: &str) {
        let name = Self::name(self.secure);
        let flags = if self.secure { "; Secure" } else { "" };
        let age = if token.is_empty() { 0 } else { 604800 };
        let _ = self.output.set(format!(
            "{name}={token}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{flags}"
        ));
    }
}
