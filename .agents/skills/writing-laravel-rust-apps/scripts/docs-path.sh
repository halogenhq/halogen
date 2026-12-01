#!/usr/bin/env sh
# Prints the Markdown docs directory for the laravel-rust version this workspace resolves.
# laravel-rust 0.1.x doesn't ship its docs (laravel/rust#94), so they are fetched once per version
# from the framework's release tag into target/laravel-docs/<version>.
set -eu

root=$(git rev-parse --show-toplevel)
meta=$(cd "$root" && (cargo metadata --format-version 1 --offline 2>/dev/null || cargo metadata --format-version 1))

info=$(printf '%s' "$meta" | python3 -c '
import json, os, sys
for pkg in json.load(sys.stdin)["packages"]:
    if pkg["name"] == "laravel-rust":
        print(pkg["version"], os.path.join(os.path.dirname(pkg["manifest_path"]), "docs"))
        sys.exit(0)
sys.exit("laravel-rust package not found in cargo metadata")
')
version=${info%% *}
bundled=${info#* }

if [ -f "$bundled/documentation.md" ]; then
    echo "$bundled"
    exit 0
fi

dir="$root/target/laravel-docs/$version"
if [ ! -f "$dir/documentation.md" ]; then
    mkdir -p "$dir"
    curl -fsSL "https://codeload.github.com/laravel/rust-framework/tar.gz/refs/tags/v$version" \
        | tar -xz -C "$dir" --strip-components=2 "rust-framework-$version/docs"
fi
echo "$dir"
