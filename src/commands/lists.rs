use std::fs;
use std::env;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::cmp;

#[derive(Default)]
pub struct LsOptions {
    all: bool,
    permissions: bool,
    size: bool,
}
impl LsOptions {
    pub fn new() -> Self{
        Self{
            all :false,
            permissions:false,
            size:false,
        }
    }
}

pub fn parse_ls_args(args: &[String]) -> (LsOptions, String) {
    let mut options = LsOptions::default();
    let mut path = String::from(".");

    for arg in args {
        if arg.starts_with('-') {
            for flag in arg.chars().skip(1) {
                match flag {
                    'a' => options.all = true,
                    'p' => options.permissions = true,
                    's' => options.size = true,
                    _ => println!("Unknown option: -{}", flag),
                }
            }
        } else {
            path = arg.clone();
        }
    }

    (options, path)
}

fn permission_to_rwx(mode: u32) -> String {
    let mut result = String::new();

    let flags = [
        0o400, 0o200, 0o100,
        0o040, 0o020, 0o010,
        0o004, 0o002, 0o001,
    ];

    let chars = ['r', 'w', 'x'];

    for (i, flag) in flags.iter().enumerate() {
        if mode & flag != 0 {
            result.push(chars[i % 3]);
        } else {
            result.push('-');
        }
    }

    result
}

pub fn list(path:&str,options: &LsOptions)-> io::Result<()> {
    let reader:Vec<_> = if path == "." { fs::read_dir(env::current_dir()?)?}
    else { fs::read_dir(path)? }.collect::<Result<Vec<_>,_>>()?;
    let mut max_ch = 0;
    for ent in &reader{
        let name = ent.file_name();
        max_ch = cmp::max(name.len(), max_ch);
    }
    for ent in &reader {
        let name = ent.file_name();
        let name_str = name.to_string_lossy();
        if !options.all && name_str.starts_with('.'){continue;}
        let f_type = ent.file_type()?;
        let mdata = ent.metadata()?;
        let mut output = String::new();
        if f_type.is_dir() {output.push_str(&format!("[DIR]  {}",name.to_string_lossy()));}
        else if f_type.is_file() {output.push_str(&format!("[FILE] {}",name.to_string_lossy()));}
        else if f_type.is_symlink()  {output.push_str(&format!("[LINK] {}",name.to_string_lossy()));}
        let cot = max_ch.saturating_sub(name_str.len());
        output.push_str(&" ".repeat(cot));
        output.push('\t');
        if options.permissions {
            let mode = mdata.permissions().mode();
            let rwx = permission_to_rwx(mode);
            output.push_str(&format!("{}\t", rwx));
        }
        if options.size {
            output.push_str(&format!("{} bytes \t", mdata.len()));
        }
        println!("{}",output);
    }
    return Ok(());
}