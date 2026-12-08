#!/bin/sh
# Gathers what the image holds into container/app: the binary that the cross-build left in the Docker volume
# `halogen-xbuild-target`, and the demo's public assets, views and storage layout from the Halogen checkout at REF.
set -e
REPO=${HALOGEN_REPO:-$HOME/Workspaces/halogen}
REF=${HALOGEN_REF:-main}
HERE=$(cd "$(dirname "$0")" && pwd)
rm -rf "$HERE/app" && mkdir -p "$HERE/app"
git -C "$REPO" archive --format=tar "$REF" examples/demo/public examples/demo/resources examples/demo/storage \
    | tar -x -C "$HERE/app" --strip-components=2
docker run --rm -v halogen-xbuild-target:/target -v "$HERE/app":/out debian:trixie-slim \
    cp /target/x86_64-unknown-linux-gnu/release/halogen-demo /out/halogen-demo
cp "$HERE/start.sh" "$HERE/app/start.sh"
chmod +x "$HERE/app/halogen-demo" "$HERE/app/start.sh"
du -sh "$HERE/app"
