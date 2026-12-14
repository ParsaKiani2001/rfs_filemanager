
use std::fs;
use std::io;

#[derive(Default)]
pub struct MkdirOptions {
    pub parents: bool,
}

pub fn parse_mkdir_args(
    args: &[String],
) -> (MkdirOptions, Vec<String>) {
    let mut options = MkdirOptions::default();
    let mut directories = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for flag in arg.chars().skip(1) {
                match flag {
                    'p' => options.parents = true,
                    _ => eprintln!("Unknown option: -{}", flag),
                }
            }
        } else {
            directories.push(arg.clone());
        }
    }

    (options, directories)
}

pub fn create_directories(
    directories: &[String],
    options: &MkdirOptions,
) -> io::Result<()> {
    if directories.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No directory specified",
        ));
    }

    for directory in directories {
        if options.parents {
            fs::create_dir_all(directory)?;
        } else {
            fs::create_dir(directory)?;
        }

        println!("Directory created: {}", directory);
    }

    Ok(())
}
