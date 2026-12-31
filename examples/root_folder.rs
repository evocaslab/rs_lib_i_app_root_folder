//! Prints the app root folder: `cargo run --example root_folder`.

#[expect(clippy::print_stdout, reason = "the example shows the result")]
fn main() {
    println!("{}", app_root_folder::get_app_root_folder().display());
}
