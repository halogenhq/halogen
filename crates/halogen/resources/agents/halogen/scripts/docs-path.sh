#!/usr/bin/env sh
# Prints the directory of the Markdown docs that ship with the halogen crate this project's
# Cargo.lock resolves, from the cargo registry, a git checkout or a path dependency.
set -eu

host=$(rustc -vV | awk '/^host:/ { print $2 }')

meta=$(cargo metadata --format-version 1 --offline --filter-platform "$host" 2>/dev/null || cargo metadata --format-version 1 --filter-platform "$host")

printf '%s' "$meta" | python3 -c '
import json, os, sys
meta = json.load(sys.stdin)
for pkg in meta["packages"]:
    if pkg["name"] == "halogen":
        print(os.path.join(os.path.dirname(pkg["manifest_path"]), "docs"))
        sys.exit(0)
sys.exit("halogen package not found in cargo metadata")
'
