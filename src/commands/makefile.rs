
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::path::PathBuf;

#[derive(Default)]
pub struct TouchOptions {
    pub parents: bool,
}

pub fn parse_touch_args(
    args: &[String],
) -> (TouchOptions, Vec<String>) {
    let mut options = TouchOptions::default();
    let mut files = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for flag in arg.chars().skip(1) {
                match flag {
                    'p' => options.parents = true,
                    _ => eprintln!("Unknown option: -{}", flag),
                }
            }
        } else {
            files.push(arg.clone());
        }
    }

    (options, files)
}

pub fn create_file(
    files: &[String],
    parents: bool,
) -> io::Result<()> {
    if files.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No file specified",
        ));
    }

    for file in files {
        let path = Path::new(file);

        if parents {
            if let Some(parent) = path.parent() {
                if !parent.as_os_str().is_empty() {
                    fs::create_dir_all(parent)?;
                }
            }
        }

        OpenOptions::new()
            .write(true)
            .create(true)
            .open(path)?;

        println!("File created: {}", file);
    }

    Ok(())
}
