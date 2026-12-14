use std::fs::Metadata;

pub fn get_permissions(metadata: &Metadata) -> String {
    if metadata.permissions().readonly() {
        String::from("READ ONLY")
    } else {
        String::from("READ WRITE")
    }
}