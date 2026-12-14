use std::fs::Metadata;
use std::os::unix::fs::PermissionsExt;

pub fn get_permissions(metadata: &Metadata) -> String {
    let mode = metadata.permissions().mode();

    let flags = [
        0o400, 0o200, 0o100,
        0o040, 0o020, 0o010,
        0o004, 0o002, 0o001,
    ];

    let chars = ['r', 'w', 'x'];
    let mut result = String::new();

    for (i, flag) in flags.iter().enumerate() {
        if mode & flag != 0 {
            result.push(chars[i % 3]);
        } else {
            result.push('-');
        }
    }

    result
}