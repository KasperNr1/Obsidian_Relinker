use std::fs;
use std::fs::File;
use std::io;
use std::io::Read;
use rfd::FileDialog;
use std::path::{Path, PathBuf};

fn read_File(path: &Path) -> io::Result<String> {
    let mut f = File::open(path)?;
    let mut s = String::new();

    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}

fn main() {
    let file = FileDialog::new()
        .add_filter("Text Files", &["txt", "md"])
        .add_filter("Rust Files", &["rs"])
        .set_directory("/") // Initial directory
        .pick_file();

    match file {
        Some(path) => {
            println!("Selected file: {}", path.display());
            match read_File(&path) {
                Ok(content) => print!("{}", content),
                Err(e) => eprintln!("Error reading the file: {}", e),
            }
        }
        None => println!("User canceled the operation."),
    }
}
