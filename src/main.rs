use rfd::FileDialog;

fn main() {
    let file = FileDialog::new()
        .add_filter("Text Files", &["txt", "md"])
        .add_filter("Rust Files", &["rs"])
        .set_directory("/") // Initial directory
        .pick_file();

    match file {
        Some(path) => println!("Selected file: {}", path.display()),
        None => println!("User canceled the operation."),
    }
}
