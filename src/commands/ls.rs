use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::utils::{permissions, time};

pub fn run(dir: &Path, _args: Vec<&str>) -> Result<()> {
    let entries = fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let name = entry.file_name().to_string_lossy().to_string();

        let perms = permissions::format(&metadata);
        let size = metadata.len();
        let modified = time::format(metadata.modified()?);

        println!("{} {:>6} {} {}", perms, size, modified, name);
    }

    Ok(())
}
