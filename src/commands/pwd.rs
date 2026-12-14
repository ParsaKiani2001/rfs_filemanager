
use std::env;
use std::io;

pub fn print_working_directory() -> io::Result<()> {
    let path = env::current_dir()?;

    println!("{}", path.display());

    Ok(())
}
