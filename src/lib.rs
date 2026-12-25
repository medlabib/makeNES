pub mod art;
pub mod build;
pub mod chr;
pub mod cli;
pub mod hardware;
pub mod level;
pub mod mcp;
pub mod palette;
pub mod png_import;
pub mod preview;
pub mod spec;
pub mod validate;

/// Convert a `std::io::Error` into a `String` without duplicating inline closures.
pub fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

/// Create parent directories for `path` when it has a non-empty parent component.
pub fn ensure_parent(path: &std::path::Path) -> Result<(), String> {
    if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(p).map_err(io_err)?;
    }
    Ok(())
}
