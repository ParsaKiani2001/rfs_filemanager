use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

#[derive(Default)]
pub struct CpOptions {
    pub recursive: bool,
}

pub fn parse_cp_args(args: &[String]) -> (CpOptions, Vec<String>, String) {
    let mut options = CpOptions::default();
    let mut sources = Vec::new();
    let mut destination = String::new();

    for arg in args {
        if arg.starts_with('-') {
            for flag in arg.chars().skip(1) {
                match flag {
                    'r' | 'R' => options.recursive = true,
                    _ => eprintln!("Unknown option: -{}", flag),
                }
            }
        } else {
            sources.push(arg.clone());
        }
    }

    if !sources.is_empty() {
        destination = sources.pop().unwrap();
    }

    (options, sources, destination)
}

pub fn copy(
    source: &Path,
    destination: &Path,
    recursive: bool,
) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;

    if metadata.is_dir() {
        if !recursive {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Cannot copy directory without -r: {}", source.display()),
            ));
        }

        copy_directory(source, destination)?;
    } else if metadata.is_file() {
        fs::copy(source, destination)?;
    } else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unsupported file type",
        ));
    }

    Ok(())
}

pub fn copy_all(
    sources: &[String],
    destination: &str,
    recursive: bool,
) -> io::Result<()> {
    let destination_path = Path::new(destination);

    // مقصد باید پوشه باشد، چون چند Source داریم
    if !destination_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Destination must be an existing directory",
        ));
    }

    for source in sources {
        let source_path = Path::new(source);

        if !source_path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Source does not exist: {}", source),
            ));
        }

        let file_name = source_path.file_name().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Invalid source path: {}", source),
            )
        })?;

        let final_destination = destination_path.join(file_name);

        if source_path.is_dir() {
            if !recursive {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("Cannot copy directory without -r: {}", source),
                ));
            }

            copy_directory(source_path, &final_destination)?;
        } else {
            fs::copy(source_path, &final_destination)?;
        }

        println!(
            "Copied: {} -> {}",
            source,
            final_destination.display()
        );
    }

    Ok(())
}

pub fn copy_directory(
    source: &Path,
    destination: &Path,
) -> io::Result<()> {
    fs::create_dir_all(destination)?;

    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_child = entry.path();
        let destination_child = destination.join(entry.file_name());

        copy(&source_child, &destination_child, true)?;
    }

    Ok(())
}