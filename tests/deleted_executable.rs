//! An executable deleted while it runs is reported, not returned as a path.
//!
//! Linux only: `current_exe` then answers `<path> (deleted)`, and a running file may be removed.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;
use std::process::Command;

use app_root_folder::{AppRootFolderError, get_executable_path, try_get_executable_path};

/// Set for the child: the copy of this test binary that removes itself.
const CHILD: &str = "APP_ROOT_FOLDER_DELETED_CHILD";

#[test]
fn a_deleted_executable_is_executable_missing() {
    if let Some(copy) = std::env::var_os(CHILD) {
        fs::remove_file(&copy).unwrap();
        let error = try_get_executable_path().unwrap_err();
        let AppRootFolderError::ExecutableMissing { path } = &error else {
            panic!("{error:?}");
        };
        assert_eq!(
            path.to_str().unwrap(),
            format!("{} (deleted)", Path::new(&copy).display())
        );
        // The variant without `try_` panics with the same message.
        let panic = std::panic::catch_unwind(get_executable_path).unwrap_err();
        assert_eq!(panic.downcast_ref::<String>(), Some(&error.to_string()));
        println!("child saw the executable missing");
        return;
    }
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("deleted_executable");
    fs::create_dir_all(&folder).unwrap();
    let copy = fs::canonicalize(&folder).unwrap().join("removes_itself");
    // A run that was killed before the child removed the link leaves it behind.
    if copy.exists() {
        fs::remove_file(&copy).unwrap();
    }
    // A hard link, not a copy: no writer of the file can make the start fail with "text file busy".
    fs::hard_link(std::env::current_exe().unwrap(), &copy).unwrap();
    let output = Command::new(&copy)
        .args([
            "--exact",
            "a_deleted_executable_is_executable_missing",
            "--nocapture",
        ])
        .env(CHILD, &copy)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("child saw the executable missing"),
        "{output:?}"
    );
}
