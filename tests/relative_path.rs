//! Relative executable paths inside `target/` (isolated in its own process because it changes the working directory).

use app_root_folder::{
    AppRootFolderError, get_app_root_folder_by_executable, try_get_app_root_folder_by_executable,
};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// A scratch folder set as the process working directory, restored and removed on drop.
struct CurrentDirScratch {
    path: PathBuf,
    previous_dir: PathBuf,
}

impl Drop for CurrentDirScratch {
    fn drop(&mut self) {
        // Restore the working directory first so Windows can remove the scratch folder.
        #[expect(
            clippy::let_underscore_must_use,
            reason = "best-effort restore on drop during test teardown"
        )]
        let _ = env::set_current_dir(&self.previous_dir);
        #[expect(
            clippy::let_underscore_must_use,
            reason = "cleanup on drop; a leftover temp folder is harmless"
        )]
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[test]
fn relative_executable_in_target_gives_the_current_folder() {
    let pid = std::process::id();
    let path = env::temp_dir().join(format!("app_root_folder_{pid}_relative_target"));
    if let Err(error) = fs::remove_dir_all(&path) {
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{error}");
    }
    fs::create_dir_all(&path).unwrap();
    let previous_dir = env::current_dir().unwrap();
    env::set_current_dir(&path).unwrap();
    let scratch = CurrentDirScratch { path, previous_dir };

    let build = scratch.path.join("target").join("debug");
    fs::create_dir_all(&build).unwrap();
    fs::write(build.join(".cargo-lock"), "").unwrap();
    let abs_executable = build.join("app");
    fs::write(&abs_executable, "").unwrap();

    let deps = build.join("deps");
    fs::create_dir_all(&deps).unwrap();
    fs::write(deps.join("app"), "").unwrap();

    let target_debug = PathBuf::from("target").join("debug");
    for relative in [
        target_debug.join("app"),
        target_debug.join("deps").join("app"),
        Path::new(".").join(&target_debug).join("app"),
    ] {
        assert_eq!(
            try_get_app_root_folder_by_executable(&relative).unwrap(),
            Path::new("."),
            "{}",
            relative.display()
        );
        assert_eq!(
            get_app_root_folder_by_executable(&relative),
            Path::new("."),
            "{}",
            relative.display()
        );
    }

    // From inside the build folder, its own `target` folder must not make it the root: a relative path does not reach
    // the real parents, so there is no target folder to find.
    fs::create_dir_all(build.join("target")).unwrap();
    env::set_current_dir(&build).unwrap();
    for relative in [PathBuf::from("app"), Path::new("deps").join("app")] {
        let result = try_get_app_root_folder_by_executable(&relative);
        assert!(
            matches!(result, Err(AppRootFolderError::NoTargetFolder { .. })),
            "{}: {result:?}",
            relative.display()
        );
    }
    env::set_current_dir(&scratch.path).unwrap();

    // An absolute path still gives the full project folder.
    assert_eq!(
        try_get_app_root_folder_by_executable(&abs_executable).unwrap(),
        scratch.path
    );
    assert_eq!(
        get_app_root_folder_by_executable(&abs_executable),
        scratch.path
    );
}
