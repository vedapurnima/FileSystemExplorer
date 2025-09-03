use anyhow::{anyhow, Result};
use std::env;
use std::path::PathBuf;

pub fn run(current_dir: &mut PathBuf, args: Vec<&str>) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("cd: missing argument"));
    }

    let new_path = current_dir.join(args[0]);
    if new_path.is_dir() {
        env::set_current_dir(&new_path)?;
        *current_dir = env::current_dir()?;
    } else {
        return Err(anyhow!("cd: no such directory: {}", args[0]));
    }

    Ok(())
}
