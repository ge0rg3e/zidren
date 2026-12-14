use super::{Error, Params, Result, invalid};
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct Form(BTreeMap<String, Vec<String>>);

pub enum Rule<'a> {
    Required,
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
        let mut take = |key| match input.remove(key)?.as_slice() {
            [one] => Some(one.clone()),
            _ => None,
        };
        let csrf = take("_csrf")?;
        let action = take("_action")?;
        if action.starts_with("auth.") && input.values().any(|values| values.len() != 1) {
            return None;
        }
        Some((csrf, action, Self(input)))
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
