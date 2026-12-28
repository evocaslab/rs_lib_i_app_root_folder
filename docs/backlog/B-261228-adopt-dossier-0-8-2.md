---
id: B-261228-adopt-dossier-0-8-2
status: todo
requested: 2026-12-28
area: tooling
priority: 0
size: s
source: adopt-dossier
---

# adopt dossier 0.8.2

evocaslab/dossier released 0.8.2; this repo uses 0.8.0.

## Uses

- `.pre-commit-config.yaml`: `https://github.com/evocaslab/dossier` v0.8.0

## Dependants of this release

evocaslab/anchor, evocaslab/atlas, evocaslab/auth, evocaslab/brandforge, evocaslab/keel,
evocaslab/needs, evocaslab/ommascore, evocaslab/public-ready, evocaslab/routes,
evocaslab/rs_lib_i_app_root_folder, evocaslab/shelfkeeper, evocaslab/tgferry, evocaslab/tierline,
evocaslab/ui (and 2 not named here)

## Public API

API change since v0.8.0: 0 removed or changed, 1 added.

Added or new form:

```text
src/dossier/util.py: def license_file(root: Path) -> str
```

## Changelog highlights

```text
**0.8.2**
- The README `badges` block shows a release badge of the latest tag, not of the latest GitHub
  release, and only once `CHANGELOG.md` names a version.
- Fixed: the license badge links the license file that exists (`LICENSE.md` or `LICENSE.txt` too),
  in the README blocks and the masthead.
- The `install` block of a Cargo command-line tool says `--locked` when the repo has a `Cargo.lock`.
**0.8.1**
- Fixed: the README `badges` license badge of a dual-licensed package names the manifest's licenses;
  GitHub's badge showed "not identifiable by github".
- `registry --live` asks a URL again (after 2, 8 and 20 s) when the host answers 429 or 5xx, or does
  not answer, so one bad answer no longer stops a release.
- **Needs link:** with `needs: true`, the `Needs:` line of the README block ends in an "all needs"
  link to `docs/needs.md` when that page exists; `dossier registry --write` makes it a tag URL in
  `README.registry.md`, and `check` fails on an older block.
```

## Done when

- This repo uses dossier 0.8.2 and its gate passes.
- New features that replace local code are used, and workarounds the release makes needless are removed.
- With nothing to adopt, the bump is the updater's pull request, merged by the PR step
  (`B-261204-open-prs-have-an-owner`).
