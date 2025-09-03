use anyhow::Result;
use std::env;
use std::io::{self, Write};

mod commands;
mod utils;

fn main() -> Result<()> {
    let mut current_dir = env::current_dir()?; // start in current dir

    loop {
        // show prompt
        print!("{} > ", current_dir.display());
        io::stdout().flush()?; 

        // read user input
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }
        if input.eq_ignore_ascii_case("exit") {
            println!("👋 Exiting...");
            break;
        }

        // parse command
        let (cmd, args) = utils::input::parse(input);

        // match and execute
        match cmd {
            "ls" => commands::ls::run(&current_dir, args)?,
            "cd" => {
                commands::cd::run(&mut current_dir, args)?;
            }
            "cat" => commands::cat::run(&current_dir, args)?,
            _ => println!("❌ Unknown command: {}", cmd),
        }
    }

    Ok(())
}
