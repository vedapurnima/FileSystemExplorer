use anyhow::{anyhow, Result};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub fn run(dir: &Path, args: Vec<&str>) -> Result<()> {
    if args.is_empty() {
        return Err(anyhow!("cat: missing filename"));
    }

    let path = dir.join(args[0]);
    if !path.is_file() {
        return Err(anyhow!("cat: no such file: {}", args[0]));
    }

    let file = File::open(path)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        println!("{}", line?);
    }

    Ok(())
}










