use super::{Error, Result, invalid};
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub(super) fn verify_password(password: &str, hash: &str, message: &str) -> Result<()> {
    if password.len() > 512 {
        return Err(invalid(message));
    }
    let parsed = PasswordHash::new(hash)
        .map_err(|_| Error::Internal("Invalid stored password hash".into()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| invalid(message))
}

pub(super) fn validate_password(password: &str) -> Result<()> {
    if password.chars().count() < 12 || password.len() > 512 {
        return Err(invalid("Use at least 12 characters and at most 512 bytes."));
    }
    Ok(())
}

pub(super) fn normalize(email: &str) -> Result<String> {
    let email = email.trim().to_ascii_lowercase();
    if email.len() > 254
        || email.chars().any(char::is_whitespace)
        || !email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
    {
        return Err(invalid("Enter a valid email address."));
    }
    Ok(email)
}
