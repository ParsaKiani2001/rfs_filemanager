mod commands;
mod platform;
use std::env;
use std::io;
use commands::lists::{list, parse_ls_args};
use commands::help::usage;

use commands::copy::{copy_all, parse_cp_args};
use commands::moveing::move_all;

use commands::remove::{parse_rm_args, remove_all};
use commands::removedir::remove_directories;
use commands::makefolder::{parse_mkdir_args, create_directories};
use commands::makefile::{parse_touch_args, create_file};

use commands::pwd::print_working_directory;

fn parse_args(args: Vec<String>) -> io::Result<()> {
    match args.get(1).map(String::as_str) {
        Some("ls") => {
            let (options, path) = parse_ls_args(&args[2..]);
            list(&path, &options)?;
        }
        Some("cp") => {
            let (options, sources, destination) =
                parse_cp_args(&args[2..]);
            if sources.is_empty() || destination.is_empty() {
                eprintln!("Usage: rfs cp [-r] <source...> <destination>");
                return Ok(());
            }
            copy_all(&sources, &destination, options.recursive)?;
        }
        Some("mv") => {
            let arguments = &args[2..];
            if arguments.len() < 2 {
                eprintln!("Usage: rfs mv <source...> <destination>");
                return Ok(());
            }
            let mut sources = arguments.to_vec();
            let destination = sources.pop().unwrap();
            move_all(&sources, &destination)?;
        }
        Some("rm") => {
            let (options, targets) = parse_rm_args(&args[2..]);
            remove_all(&targets, &options)?;
        }
        Some("mkdir") => {
            let (options, directories) = parse_mkdir_args(&args[2..]);

            create_directories(&directories, &options)?;
        }
        Some("rmdir") => {
            remove_directories(&args[2..])?;
        }
        Some("touch") => {
            let (options, files) =
                parse_touch_args(&args[2..]);

            create_file(&files, options.parents)?;
        }
        Some("pwd") => {
            print_working_directory()?;
        }
        Some("help") => {
            usage();
        }
        Some(command) => {
            eprintln!("Unknown command: {}", command);
            usage();
        }
        None => { usage(); }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {usage();return Ok(());}
    return parse_args(args);
}
