use std::{env, fs::File, io, path::Path};

/// Load project-local settings without replacing values supplied by the host.
///
/// # Safety
/// Call only at single-threaded startup, before creating the async runtime.
pub unsafe fn load_environment(root: &Path, production: bool) -> io::Result<()> {
    let profile = if production {
        ".env.production"
    } else {
        ".env.development"
    };
    // Keep host values immutable, but let later files override project defaults.
    let mut loaded = std::collections::BTreeSet::new();
    for name in [".env", profile, ".env.local"] {
        let path = root.join(name);
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(io::Error::new(e.kind(), format!("Cannot open {name}: {e}"))),
        };
        for entry in dotenvy::from_read_iter(file) {
            // Parser errors can contain the entire line, including credentials.
            let invalid = || {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Invalid setting in {name}"),
                )
            };
            let (key, value) = entry.map_err(|_| invalid())?;
            if key.is_empty() || key.contains(['=', '\0']) || value.contains('\0') {
                return Err(invalid());
            }
            let id = if cfg!(windows) {
                key.to_ascii_uppercase()
            } else {
                key.clone()
            };
            if id != "ZIDREN_DEV_CHILD" && (loaded.contains(&id) || env::var_os(&key).is_none()) {
                loaded.insert(id);
                // SAFETY: the caller guarantees single-threaded startup.
                unsafe { env::set_var(key, value) };
            }
        }
    }
    Ok(())
}
