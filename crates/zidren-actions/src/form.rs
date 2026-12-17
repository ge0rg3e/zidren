use super::{Error, Params, Result, invalid};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Form(BTreeMap<String, Vec<String>>, BTreeMap<String, Vec<Upload>>);

pub const MAX_FILE: usize = 8 * 1024 * 1024;
pub(super) const MAX_BODY: usize = MAX_FILE + 64 * 1024;

pub struct Upload {
    pub(crate) name: String,
    pub(crate) bytes: axum::body::Bytes,
}

impl std::fmt::Debug for Upload {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("Upload")
            .field("size", &self.bytes.len())
            .finish()
    }
}

impl Upload {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn size(&self) -> usize {
        self.bytes.len()
    }
}

pub enum Rule<'a> {
    Required,
    Email,
    Url,
    Min(usize),
    Max(usize),
    OneOf(&'a [&'a str]),
    Integer(i64, i64),
    Matches(&'a str),
    Count(usize, usize),
}

impl Form {
    pub(super) fn decode(body: &[u8]) -> Option<(String, String, Self)> {
        let fields: Vec<(String, String)> = serde_urlencoded::from_bytes(body).ok()?;
        let mut input = BTreeMap::<String, Vec<String>>::new();
        for (name, value) in fields {
            input.entry(name).or_default().push(value);
        }
        Self::from_parts(input, BTreeMap::new())
    }

    pub fn file(&self, field: &str) -> Result<&Upload> {
        match self.files(field) {
            [file] => Ok(file),
            _ => Err(invalid("Choose one file.")),
        }
    }

    pub fn files(&self, field: &str) -> &[Upload] {
        self.1.get(field).map(Vec::as_slice).unwrap_or_default()
    }

    pub(super) async fn multipart(
        body: axum::body::Bytes,
        boundary: String,
    ) -> std::result::Result<(String, String, Self), axum::http::StatusCode> {
        use axum::http::StatusCode;
        if boundary.is_empty() || boundary.len() > 70 {
            return Err(StatusCode::BAD_REQUEST);
        }
        let stream = futures_util::stream::once(async { Ok::<_, std::io::Error>(body) });
        let mut parts = multer::Multipart::new(stream, boundary);
        let mut input = BTreeMap::<String, Vec<String>>::new();
        let mut files = BTreeMap::<String, Vec<Upload>>::new();
        let (mut text_size, mut file_size, mut count) = (0, 0, 0);
        while let Some(field) = parts
            .next_field()
            .await
            .map_err(|_| StatusCode::BAD_REQUEST)?
        {
            count += 1;
            let name = field.name().ok_or(StatusCode::BAD_REQUEST)?.to_owned();
            if name.is_empty() || name.len() > 128 || count > 128 {
                return Err(StatusCode::BAD_REQUEST);
            }
            let filename = field.file_name().map(str::to_owned);
            let bytes = field.bytes().await.map_err(|_| StatusCode::BAD_REQUEST)?;
            if let Some(filename) = filename {
                if name.starts_with('_') || input.contains_key(&name) {
                    return Err(StatusCode::BAD_REQUEST);
                }
                if filename.is_empty() && bytes.is_empty() {
                    continue;
                }
                file_size += bytes.len();
                if file_size > MAX_FILE {
                    return Err(StatusCode::PAYLOAD_TOO_LARGE);
                }
                let filename = filename
                    .rsplit(['/', '\\'])
                    .next()
                    .ok_or(StatusCode::BAD_REQUEST)?
                    .trim();
                if filename.is_empty()
                    || filename.len() > 200
                    || filename.chars().any(char::is_control)
                    || matches!(filename, "." | "..")
                {
                    return Err(StatusCode::BAD_REQUEST);
                }
                files.entry(name).or_default().push(Upload {
                    name: filename.into(),
                    bytes,
                });
            } else {
                text_size += name.len() + bytes.len();
                if text_size > 64 * 1024 {
                    return Err(StatusCode::PAYLOAD_TOO_LARGE);
                }
                if files.contains_key(&name) {
                    return Err(StatusCode::BAD_REQUEST);
                }
                input.entry(name).or_default().push(
                    std::str::from_utf8(&bytes)
                        .map_err(|_| StatusCode::BAD_REQUEST)?
                        .into(),
                );
            }
        }
        Self::from_parts(input, files).ok_or(StatusCode::BAD_REQUEST)
    }

    fn from_parts(
        mut input: BTreeMap<String, Vec<String>>,
        files: BTreeMap<String, Vec<Upload>>,
    ) -> Option<(String, String, Self)> {
        let mut take = |key| match input.remove(key)?.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        };
        let csrf = take("_csrf")?;
        let action = take("_action")?;
        if action.starts_with("auth.") && input.values().any(|values| values.len() != 1) {
            return None;
        }
        Some((csrf, action, Self(input, files)))
    }

    pub fn all(&self, field: &str) -> &[String] {
        self.0.get(field).map(Vec::as_slice).unwrap_or_default()
    }

    pub fn get(&self, field: &str) -> Result<Option<&str>> {
        match self.all(field) {
            [] => Ok(None),
            [one] => Ok(Some(one)),
            _ => Err(invalid("Expected one value for this field.")),
        }
    }

    pub fn parse<T: DeserializeOwned>(&self) -> Result<T> {
        let mut fields = Params::new();
        for name in self.0.keys() {
            if let Some(value) = self.get(name)? {
                fields.insert(name.clone(), value.to_owned());
            }
        }
        let encoded =
            serde_urlencoded::to_string(fields).map_err(|e| Error::Internal(e.to_string()))?;
        serde_urlencoded::from_str(&encoded).map_err(|_| invalid("Check the submitted fields."))
    }

    /// Validate every submitted value and collect the first error per field.
    pub fn validate(&self, rules: &[(&str, Rule<'_>)]) -> Result<()> {
        let mut errors = Params::new();
        for &(name, ref rule) in rules {
            let values = self.all(name);
            let any = |test: &dyn Fn(&str) -> bool| values.iter().any(|s| test(s));
            let message = match rule {
                Rule::Required if values.is_empty() || any(&|s| s.trim().is_empty()) => {
                    "This field is required.".into()
                }
                Rule::Email
                    if any(&|s| {
                        !s.is_empty()
                            && (s.chars().any(char::is_whitespace)
                                || !s.split_once('@').is_some_and(|(local, domain)| {
                                    !local.is_empty()
                                        && !domain.contains('@')
                                        && domain.contains('.')
                                        && domain.split('.').all(|piece| !piece.is_empty())
                                }))
                    }) =>
                {
                    "Enter an email address.".into()
                }
                Rule::Url
                    if any(&|s| {
                        !s.is_empty() && (s.starts_with('/') || !zidren_runtime::seo_url(s))
                    }) =>
                {
                    "Enter an absolute HTTP or HTTPS URL.".into()
                }
                Rule::Min(n) if any(&|s| s.chars().count() < *n) => {
                    format!("Use at least {n} characters.")
                }
                Rule::Max(n) if any(&|s| s.chars().count() > *n) => {
                    format!("Use at most {n} characters.")
                }
                Rule::OneOf(options) if any(&|s| !options.contains(&s)) => {
                    "Choose a valid option.".into()
                }
                Rule::Integer(min, max)
                    if any(&|s| !s.parse::<i64>().is_ok_and(|n| (*min..=*max).contains(&n))) =>
                {
                    format!("Enter an integer from {min} to {max}.")
                }
                Rule::Matches(other) if values != self.all(other) => "Values must match.".into(),
                Rule::Count(min, max) if !(*min..=*max).contains(&values.len()) => {
                    format!("Choose between {min} and {max} values.")
                }
                _ => continue,
            };
            errors.entry(name.into()).or_insert(message);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(Error::Fields(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn multipart_files_stay_binary_and_field_types_are_unambiguous() {
        let parse = |extra: &str| {
            let body = format!(
                "--z\r\nContent-Disposition: form-data; name=\"_csrf\"\r\n\r\nc\r\n--z\r\nContent-Disposition: form-data; name=\"_action\"\r\n\r\nsave\r\n--z\r\nContent-Disposition: form-data; name=\"files\"; filename=\"../a.txt\"\r\n\r\nx\0y\r\n--z\r\nContent-Disposition: form-data; name=\"{extra}\"\r\n\r\nb\r\n--z--\r\n"
            );
            Form::multipart(body.into(), "z".into())
        };
        let (_, _, form) = parse("note").await.unwrap();
        assert_eq!(form.file("files").unwrap().name(), "a.txt");
        assert_eq!(form.file("files").unwrap().bytes(), b"x\0y");
        assert_eq!(form.get("note").unwrap(), Some("b"));
        assert!(parse("files").await.is_err());
        assert!(parse("_csrf").await.is_err());
        let (_, _, form) = parse("files\"; filename=\"b.txt").await.unwrap();
        assert_eq!(form.files("files").len(), 2);
        assert!(form.file("files").is_err());
    }

    #[test]
    fn repeated_values_are_explicit_and_reserved_fields_stay_unique() {
        let (_, _, form) = Form::decode(b"_csrf=c&_action=save&tag=A&tag=B&age=x").unwrap();
        assert_eq!(form.all("tag"), ["A", "B"]);
        assert!(form.get("tag").is_err());
        assert!(form.parse::<Params>().is_err());
        form.validate(&[
            ("tag", Rule::Count(2, 2)),
            ("tag", Rule::OneOf(&["A", "B"])),
        ])
        .unwrap();
        let Err(Error::Fields(errors)) = form.validate(&[
            ("tag", Rule::OneOf(&["A"])),
            ("title", Rule::Required),
            ("age", Rule::Integer(1, 18)),
        ]) else {
            panic!()
        };
        assert_eq!(errors.len(), 3);
        for extra in ["&_csrf=x", "&_action=delete"] {
            assert!(Form::decode(format!("_csrf=c&_action=save{extra}").as_bytes()).is_none());
        }
        assert!(Form::decode(b"_csrf=c&_action=auth.sign_in_email&email=a&email=b").is_none());
    }
}
