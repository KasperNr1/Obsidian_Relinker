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
/// Does not catch files that are inside a hidden folder. This effect can be achieved with a
/// recursive path-traversal like here: https://rust-lang-nursery.github.io/rust-cookbook/file/dir.html#traverse-directories-while-skipping-dotfiles
fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_str()
        .map(|s| s.starts_with('.'))
        .unwrap_or(false)
}

/// Takes a path to a folder and returns the absolute paths to all files within.
/// The second parameter determines, if hidden files are supposed to be included.
fn get_absolute_files_in_dir(dir_path: &Path, include_hidden_files: bool) -> io::Result<Vec<DirEntry>> {
    let absolute_root = dir_path.canonicalize()?;

    let mut result: Vec<DirEntry> = Vec::new();

    result.extend(WalkDir::new(absolute_root).into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| include_hidden_files || !is_hidden(e))
        .filter(|e| e.metadata().unwrap().is_file()));

    return Ok(result)
}

fn main() {
    let folder = show_folder_dialouge();

    match folder {
        Some(path) => {
            let all_files = get_absolute_files_in_dir(&path, false);

            println!("Selected folder: {}", path.display());

            match &all_files {
                Ok(filepaths) => {
                    println!("Contains {} Elements", filepaths.iter().len());
                    for entry in filepaths {
                        println!("{:?}", entry)
                    }
                }
                Err(e   ) => eprintln!("{}", e),
            }


            match read_file(&path) {
                Ok(content) => print!("{}", content),
                Err(e) => eprintln!("Error reading the file: {}", e),
            }
        }
        None => println!("User canceled the operation."),
    }
}
