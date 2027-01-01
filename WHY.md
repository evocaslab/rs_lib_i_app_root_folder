# Why app_root_folder

The working directory changes with where a program is started, and `CARGO_MANIFEST_DIR` is a folder of the build
machine. An app that keeps files next to itself needs its executable's folder when installed and its project folder
under `cargo run`, `cargo test` and `cargo run --example`. `app_root_folder` gives that one rule: the folder of the
executable, or, when it is in a cargo build folder (its folder or a parent holds `.cargo-lock`), the nearest parent of
the build folder with a `target` folder.

## Why do I need this?

This can be useful when CWD (current working directory) is not enough.

And the `manifest directory` is different.

You can see the same thing in Python as:

- BASE_DIR
- ROOT_DIR

So, this can be useful, also, for projects that moving from Python (with this approach) to Rust.

This path can be used to access files from the repository, and that does not really depend on the implementation of the
app.

## Why do I need this library? And not implement it by myself?

Less boilerplate code. Call the function and get the result.

## When not to use it

- Your build output is not a folder called `target` (`CARGO_TARGET_DIR`, `build.target-dir`): the rule does not find
  your project.
- Files belong to the user, not to the app: settings, caches and data go to the operating system's folders.
- Assets can be compiled into the binary, so nothing is looked up at run time.

## Compared with

Checked on 2026-12-31.

| Alternative                                                                                                                              | Best at                                                              | Pick it instead when                                                                                        |
| ---------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| [`std::env::current_exe`](https://doc.rust-lang.org/std/env/fn.current_exe.html)                                                         | No dependency: the path of the running binary                        | Only the installed layout matters; `.parent()` is the folder. Read its security note on privileged programs |
| [`CARGO_MANIFEST_DIR`](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates) | The folder of a crate's `Cargo.toml`, fixed at compile time          | The code runs only on the build machine: tests, build scripts, dev tools                                    |
| [app-path](https://github.com/DK26/app-path-rs)                                                                                          | Paths relative to the executable, with overrides and folder creation | You want a portable app's file paths and no special case for `cargo run`                                    |
| [project-root](https://github.com/neilwashere/rust-project-root)                                                                         | Walks up from the working directory to `Cargo.lock`                  | A dev tool that is always started inside the repository (last release 2021-02-16)                           |
| [directories](https://codeberg.org/dirs/directories-rs)                                                                                  | The user's config, cache and data folders per operating system       | The files are the user's, not the app's                                                                     |
| [include_dir](https://github.com/Michael-F-Bryan/include_dir)                                                                            | Embeds a folder into the binary                                      | You want one self-contained file                                                                            |

Doing it by hand is `current_exe()?.parent()` plus your own test for a build folder.

No crate found here goes from a cargo build folder up to the project folder on its own, which is why this one exists.

## What stays out

It only returns the folder. Reading or creating files, embedding assets and user folders belong to the tools above.

## Sources

Searched on crates.io: project root; app root folder; executable directory relative path; portable app path relative to
executable. Read on 2026-12-31: the source of [app-path 1.1.2](https://crates.io/crates/app-path/1.1.2) and
[project-root 0.2.2](https://crates.io/crates/project-root/0.2.2); the pages linked in the table. Other crates may
exist.
