
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

pub fn remove_directories(
    targets: &[String],
) -> io::Result<()> {
    if targets.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "No directory specified",
        ));
    }

    for target in targets {
        let path = Path::new(target);

        let metadata = fs::symlink_metadata(path)?;

        if !metadata.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("Not a directory: {}", target),
            ));
        }

        fs::remove_dir(path)?;

        println!("Directory removed: {}", target);
    }

    Ok(())
}
