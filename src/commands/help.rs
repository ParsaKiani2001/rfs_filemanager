pub fn usage(){
    println!("rfs - Rust FileSystem Tools");
    println!("");
    println!("Commands:");
    println!("  rfs ls [path] -<args> args => a: all file [show hidden file], s : size file p : permission file ");
    println!("  rfs pwd");
    println!("  rfs mنdir <directory>");
    println!("  rfs touch <file>");
    println!("  rfs cp <source> <destination>");
    println!("  rfs mv <source> <destination>");
    println!("  rfs rm <file>");
    println!("  rfs rmdir <directory>");
}
