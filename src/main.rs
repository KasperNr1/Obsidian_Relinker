use walkdir::{DirEntry, WalkDir};
use std::fs::File;
use std::io;
use std::io::Read;
use rfd::FileDialog;
use std::path::{Path, PathBuf};

/// Open a file Dialouge in the current directory and return the selected folder or Nothing.
fn show_folder_dialouge() -> Option<PathBuf> {
    let cwd = std::env::current_dir().unwrap();
    let folder = FileDialog::new()
        .set_directory(cwd)
        .pick_folder();
    return folder;
}

/// Return File Contents as a String
fn read_file(path: &Path) -> io::Result<String> {
    let mut f = File::open(path)?;
    let mut s = String::new();

    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}

/// Determines if a Filepath leads to a 'hidden' File by checking the filename
fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_str().map(|s| s.starts_with('.')).unwrap_or(false)
}

fn get_absolute_files_in_dir(exclude_hidden_files: bool) -> io::Result<Vec<PathBuf>> {
    Ok(Vec::new())
}

fn main() {
    let folder = show_folder_dialouge();

    match folder {
        Some(path) => {
            println!("Selected file: {}", path.display());
            match read_file(&path) {
                Ok(content) => print!("{}", content),
                Err(e) => eprintln!("Error reading the file: {}", e),
            }
        }
        None => println!("User canceled the operation."),
    }
}
