use std::collections::BTreeSet;

pub const KEYS: &[&str] = &[
    "Enter",
    "Escape",
    "Tab",
    "Space",
    "Backspace",
    "Delete",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "Insert",
];
pub const EVENT_MODIFIERS: &[&str] = &["preventDefault", "stopPropagation", "self", "once"];
pub const KEY_MODIFIERS: &[&str] = &["ctrl", "alt", "shift", "meta", "exact", "noRepeat"];

pub(super) fn validate(spec: &str) -> Result<(), String> {
    let mut parts = spec.split('|');
    let trigger = parts.next().unwrap();
    let (event, key) = trigger
        .split_once(':')
        .map_or((trigger, None), |(event, key)| (event, Some(key)));
    let keyboard = matches!(event, "keydown" | "keyup");
    if !keyboard
        && !matches!(
            event,
            "click"
                | "input"
                | "change"
                | "focus"
                | "blur"
                | "dblclick"
                | "contextmenu"
                | "toggle"
                | "reset"
                | "submit"
        )
    {
        return Err(format!("Unsupported event '{event}'"));
    }
    if let Some(key) = key {
        if !keyboard {
            return Err("Key filters require onkeydown or onkeyup".into());
        }
        if !KEYS.contains(&key) && !(key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric()) {
            return Err(format!("Unknown key '{key}' for on{event}"));
        }
    }
    let mut seen = BTreeSet::new();
    for modifier in parts {
        if !(EVENT_MODIFIERS.contains(&modifier) || keyboard && KEY_MODIFIERS.contains(&modifier)) {
            return Err(format!("Unsupported modifier '{modifier}' for on{event}"));
        }
        if !seen.insert(modifier) {
            return Err(format!("Duplicate modifier '{modifier}' for on{event}"));
        }
    }
    Ok(())
}
