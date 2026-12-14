use std::fs;
use std::io;
use std::cmp;

#[derive(Default)]
pub struct LsOptions {
    pub all: bool,
    pub permissions: bool,
    pub size: bool,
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

pub fn list(path: &str, options: &LsOptions) -> io::Result<()> {
    let reader: Vec<_> = fs::read_dir(path)?
        .collect::<Result<Vec<_>, _>>()?;

    let mut max_ch = 0;

    for ent in &reader {
        let name = ent.file_name();
        let name_str = name.to_string_lossy();

        if !options.all && name_str.starts_with('.') {
            continue;
        }

        max_ch = cmp::max(name_str.len(), max_ch);
    }

    for ent in &reader {
        let name = ent.file_name();
        let name_str = name.to_string_lossy();

        if !options.all && name_str.starts_with('.') {
            continue;
        }

        let f_type = ent.file_type()?;
        let mdata = ent.metadata()?;

        let mut output = String::new();

        if f_type.is_dir() {
            output.push_str(&format!("[DIR]  {}", name_str));
        } else if f_type.is_file() {
            output.push_str(&format!("[FILE] {}", name_str));
        } else if f_type.is_symlink() {
            output.push_str(&format!("[LINK] {}", name_str));
        }

        let cot = max_ch.saturating_sub(name_str.len());
        output.push_str(&" ".repeat(cot));
        output.push('\t');

        if options.permissions {
            let permissions = crate::platform::get_permissions(&mdata);
            output.push_str(&format!("{}\t", permissions));
        }

        if options.size {
            output.push_str(&format!("{} bytes\t", mdata.len()));
        }

        println!("{}", output);
    }

    Ok(())
}