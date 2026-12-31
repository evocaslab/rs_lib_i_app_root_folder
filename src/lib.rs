//! Get the root folder of the app.
//!
//! Useful when the current working directory is not enough and `CARGO_MANIFEST_DIR` (a compile-time value of one
//! crate, not of the workspace or the installed app) is the wrong answer. Like `BASE_DIR` / `ROOT_DIR` in Python
//! projects, the path can be used to find files that live next to the app.
//!
//! The rule: take the folder of the running executable. If it is in a cargo build folder (`target/debug`,
//! `target/release`, `target/<triple>/debug`, ... or a subfolder of one; recognised by the `.cargo-lock` file cargo puts
//! in the build folder), go up to the folder that contains `target`. So `cargo run`, `cargo test` and a binary copied
//! out of `target` all give the folder where the app's files are. A build folder with another name than `target` is not
//! supported.
//!
//! ```rust
//! let root = app_root_folder::get_app_root_folder();
//! assert!(root.exists());
//! ```
//!
//! Functions:
//!
//! - [`get_app_root_folder()`]: the root folder of the running app.
//! - [`get_app_root_folder_by_executable()`]: the same for a given executable path.
//! - [`get_executable_path()`]: the path of the running executable.

pub use get_app_root_folder::{
    AppRootFolderPath, get_app_root_folder, get_app_root_folder_by_executable,
    try_get_app_root_folder, try_get_app_root_folder_by_executable,
};
pub use get_executable_path::{
    AppRootFolderError, ExecutablePath, get_executable_path, try_get_executable_path,
};

pub mod get_app_root_folder;
pub mod get_executable_path;

/// Runs the README's Rust example as a doc test, so the published front door cannot rot.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
