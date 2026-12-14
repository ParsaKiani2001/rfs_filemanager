
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

pub fn move_all(
    sources: &[String],
    destination: &str,
) -> io::Result<()> {
    if sources.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No source specified",
        ));
    }

    let destination_path = Path::new(destination);

    if sources.len() > 1 && !destination_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "Destination must be an existing directory",
        ));
    }

    for source in sources {
        let source_path = Path::new(source);

        let final_destination = if destination_path.is_dir() {
            let file_name = source_path.file_name().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Invalid source path",
                )
            })?;

            destination_path.join(file_name)
        } else {
            destination_path.to_path_buf()
        };

        if source_path == final_destination {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Source and destination are identical",
            ));
        }

        fs::rename(source_path, &final_destination)?;

        println!(
            "Moved: {} -> {}",
            source,
            final_destination.display()
        );
    }

    Ok(())
}
