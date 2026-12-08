use std::{env, fs, process};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("Usage: envcheck <variables-file>")?;
    let contents = fs::read_to_string(path)?;
    let mut missing = false;
    for name in contents.lines().map(str::trim).filter(|s| !s.is_empty() && !s.starts_with('#')) {
        if env::var_os(name).map_or(true, |value| value.is_empty()) {
            println!("Missing: {name}");
            missing = true;
        }
    }
    if missing { process::exit(1); }
    println!("All variables are set.");
    Ok(())
}
