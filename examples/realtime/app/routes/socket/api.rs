use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Socket};

pub fn websocket(_ctx: &HttpContext) -> Result<Socket> {
    Ok(NEWS.socket(|text| {
        let message = text.trim();
        if message.is_empty() || message.chars().count() > 200 {
            return None;
        }
        Some(message.to_owned())
    }))
}
