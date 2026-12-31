//! The binaries cargo builds below the profile folder: tests in `deps`, examples in `examples`.

use std::env::consts::EXE_SUFFIX;
use std::path::Path;
use std::process::Command;

#[test]
fn a_test_binary_gets_the_project_folder() {
    assert_eq!(
        app_root_folder::get_app_root_folder(),
        Path::new(env!("CARGO_MANIFEST_DIR"))
    );
}

#[test]
fn an_example_binary_gets_the_project_folder() {
    // This test is `<profile>/deps/<name>`; `cargo test` builds the example into `<profile>/examples`.
    let test = std::env::current_exe().unwrap();
    let profile = test.parent().unwrap().parent().unwrap();
    let example = profile
        .join("examples")
        .join(format!("root_folder{EXE_SUFFIX}"));
    let output = Command::new(&example).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim_end(),
        env!("CARGO_MANIFEST_DIR")
    );
}
