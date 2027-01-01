# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows
[Semantic Versioning](https://semver.org/) (while `0.x`: a breaking change bumps the minor version).

## [Unreleased]

### Changed

- The crates.io page shows `README.registry.md`, a generated copy of the README whose links point at the release tag.
- The README is a short front page: the reasons are in `WHY.md`, the development notes in `docs/development.md` and the
  needs table in `docs/needs.md`.

### Fixed

- An executable path with `..` inside `target/`, such as `target/debug/../release/app`, gives the project folder;
  before, it failed with `NoTargetFolder`.
- A folder named `target` inside the cargo build folder (`target/debug/target`) is no longer taken for the sign of the
  project root; before, the build folder was returned instead of the project folder.
- `get_app_root_folder_by_executable` and its `try_` variant return `.` for a relative executable path inside `target/`
  such as `target/debug/app`; before, they failed with `RootMissing` on an empty path.
- `get_app_root_folder_by_executable` and its `try_` variant return `.` for a bare executable name such as `app`;
  before, they reported a missing folder with an empty path.
- Test and example binaries (`cargo test`, `cargo run --example`) get the project folder; before, they got their own
  folder inside `target`.

## [0.2.0] - 2026-12-23

### Changed

- README: a light and dark banner with the crate's mark, built from `brand/`.
- README: a maturity line and a docs map with links to the decision records and the security policy.
- The README links are absolute (crates.io renders them as written), the README example runs as a doc test, and the
  headings carry no emoji.
- The repository moved from `Alirex` to `evocaslab` (GitHub redirects the old URLs): `repository` in `Cargo.toml`,
  the README badge and the links name the new owner, and the crates.io trusted publisher must name owner `evocaslab`.
- Git history rewritten on 2026-11-28 to replace a personal commit e-mail: every commit SHA changed, and the tags
  `v0.1.0` and `v0.1.1` keep their names but point at the rewritten commits. Published crates on crates.io are
  unchanged; a `git` dependency pinned by `rev` needs the tag instead. A clone from before that date needs
  `git fetch --force --tags` and a reset of `main`.
- Releases are automatic: a version bump that lands on `main` is checked (tests, `cargo semver-checks`, publish dry
  run), published to crates.io by trusted publishing, tagged, and gets a GitHub release from this changelog. A
  `vX.Y.Z` tag pushed by hand no longer starts a release.

### Added

- `try_get_executable_path`, `try_get_app_root_folder_by_executable` and `try_get_app_root_folder`: the same
  lookups returning `Result<_, AppRootFolderError>` instead of panicking. The error enum (`#[non_exhaustive]`, no new
  dependency) has one variant per former panic, with the same message; the panicking functions are unchanged.
- Property tests (proptest): a build folder at any depth below `target` gives the project folder, and without the
  cargo marker the executable's own folder is the root. Unit tests for the nearest `target` winning, the error
  messages and `source()`, and `get_executable_path`. A doc example on `AppRootFolderError`.
- CI runs clippy on Linux, macOS and Windows, so platform-only code is linted too.

### Fixed

- Going up from a build folder, a file named `target` no longer counts as the cargo target folder; only a folder does.

### Added

- README states maturity and links the decision records and security policy

## [0.1.1] - 2026-10-25

### Changed

- Crate documentation on docs.rs: an overview, `# Panics` sections and tested examples; the unfinished sentence on
  `AppRootFolderPath` is completed.
- The functions are `#[must_use]`; panic messages print the path with `Display`.
- Going up from a build folder no longer loops on `parent().unwrap()`: it walks the ancestors and panics with a clear
  message when no folder with `target` is found.
- `rust-version = "1.85"` (edition 2024) is now declared in `Cargo.toml`; keywords and description are more specific.
- The package contains only the sources, README, LICENSE and CHANGELOG.

### Added

- Unit tests for the plain, `target/debug`, `target/<triple>/release` and missing-`target` cases.

## [0.1.0] - 2025-04-21

First release on crates.io (the source is the commit `e561dc0`; there was no git tag, `v0.1.0` now points to it).

[Unreleased]: https://github.com/evocaslab/rs_lib_i_app_root_folder/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/evocaslab/rs_lib_i_app_root_folder/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/evocaslab/rs_lib_i_app_root_folder/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/evocaslab/rs_lib_i_app_root_folder/releases/tag/v0.1.0
