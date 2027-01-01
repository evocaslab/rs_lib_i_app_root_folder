#!/usr/bin/env bash
# The boundary of ARCHITECTURE.md: the library has no runtime or build dependencies (dev-dependencies are free).
# `dossier check boundaries` runs it (dossier.yaml).
#
# Usage: scripts/quality/boundaries.sh
set -euo pipefail

tree="$("$(dirname "$0")/cargo.sh" tree --locked --edges normal,build --target all --prefix none)"
if [[ "$(wc -l <<<"$tree")" -ne 1 ]]; then
    echo "app_root_folder must have no runtime or build dependencies:" >&2
    echo "$tree" >&2
    exit 1
fi
echo "ok: no runtime or build dependencies"
