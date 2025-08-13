// File operations module - will be expanded with more functionality
use std::path::Path;
use std::fs;

pub fn ensure_directory_exists(path: &Path) -> Result<(), std::io::Error> {
    if !path.exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}