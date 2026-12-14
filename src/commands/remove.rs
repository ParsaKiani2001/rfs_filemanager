
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

#[derive(Default)]
pub struct RmOptions {
    pub recursive: bool,
    pub force: bool,
}

pub fn parse_rm_args(
    args: &[String],
) -> (RmOptions, Vec<String>) {
    let mut options = RmOptions::default();
    let mut targets = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for flag in arg.chars().skip(1) {
                match flag {
                    'r' | 'R' => options.recursive = true,
                    'f' => options.force = true,
                    _ => eprintln!("Unknown option: -{}", flag),
                }
            }
        } else {
            targets.push(arg.clone());
        }
    }

    (options, targets)
}

pub fn remove_all(
    targets: &[String],
    options: &RmOptions,
) -> io::Result<()> {
    if targets.is_empty() && !options.force {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No target specified",
        ));
    }

    for target in targets {
        let path = Path::new(target);

        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if options.force && error.kind() == io::ErrorKind::NotFound => {
                continue;
            }
            Err(error) => return Err(error),
        };

        if metadata.is_dir() {
            if !options.recursive {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Cannot remove directory without -r: {}", target),
                ));
            }

            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }

        println!("Removed: {}", target);
    }

    Ok(())
}
