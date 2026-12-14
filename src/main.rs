mod commands;
use std::env;
use std::io;
use commands::lists::{list,parse_ls_args};
use commands::help::usage;

fn parse_args(args : Vec<String>) -> io::Result<()> {
    match args[1].as_str() {
        "ls" => {
            let (options, path) = parse_ls_args(&args[2..]);
            list(&path, &options)?;
        }
        "cp" => {}
        "mv" => {}
        "del" => {}
        "mdir" => {}
        "rmdir" => {}
        "tc" => {}
        "pwa" => {}
        "help" => {usage();}
        _ => {
            println!("Unknow Command");
        }
    };
    return Ok(());
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {usage();return Ok(());}
    return parse_args(args);
}
