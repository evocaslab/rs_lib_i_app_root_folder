# Develop app_root_folder

Tools ([all needs](needs.md)): [just](https://just.systems), [prek](https://github.com/j178/prek), Rust via rustup (the toolchain is pinned in
`rust-toolchain.toml`), [cargo-deny](https://github.com/EmbarkStudios/cargo-deny), [cargo-shear](https://github.com/Boshen/cargo-shear).

```shell
just dev-hooks   # install the git hook (once per clone)
just q-check     # the full gate: hooks (fmt, clippy, tests, docs), cargo deny, cargo package
just release X.Y.Z  # before a release: the gate and release checks; publishes nothing
just             # all recipes
```

`README.registry.md` is the copy crates.io shows, with links to the version's tag. Never edit it: after a change to
`README.md` or to the version, write it again with `uvx --from evocaslab-dossier==0.10.0 dossier registry --write`.

Release: a pull request that moves `[Unreleased]` in [CHANGELOG.md](../CHANGELOG.md) to the new version, bumps
`Cargo.toml` and writes `README.registry.md` again. When it lands on `main`, `.github/workflows/release.yml` sees the untagged version, runs the checks
(including `cargo semver-checks`), publishes to crates.io by trusted publishing, and creates the `vX.Y.Z` tag and the
GitHub release from the changelog. Rules for contributors and agents: [AGENTS.md](../AGENTS.md).

CI (`.github/workflows/ci.yml`) runs on every pull request: the prek gate (format, clippy, tests, rustdoc, zizmor,
markdownlint, gitleaks, `dossier check`: the documents in `dossier.yaml`, their links and the no-dependency rule), a `bash -n` parse of the scripts under bash 3.2, tests and clippy on Linux and Windows, a check
on the MSRV, `cargo deny` and a publish dry run. The tests include property tests (proptest) over generated folder
layouts. macOS tests and clippy run every night and before a release (`.github/workflows/nightly-macos.yml`), not on
pull requests.

## Other

Maybe you will be interested in:

- Ways to get similar paths

  - Get the CWD (current working directory)

    - <https://doc.rust-lang.org/stable/std/env/fn.current_dir.html>

  - Path to the folder with the Cargo.toml file of the crate (not the workspace)
    - <https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates>
    - <https://gist.github.com/Alirex/db9655d8d6f2ddc27ce0cf8f195f0cba>

- Ways to get other useful paths:
  - Platform-specific, user-accessible locations
    - <https://crates.io/crates/directories>
