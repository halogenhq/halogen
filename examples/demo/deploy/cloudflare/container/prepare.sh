#!/bin/sh
# Gathers what the image holds into container/app: the binary that the cross-build left in the Docker volume
# `halogen-xbuild-target`, and The Forge's public assets, views and storage layout at REF of this repository.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
DEMO=$(cd "$HERE/../../.." && pwd)
REF=${DEMO_REF:-HEAD}
rm -rf "$HERE/app" && mkdir -p "$HERE/app"
git -C "$DEMO" archive --format=tar "$REF" public resources storage | tar -x -C "$HERE/app"
docker run --rm -v halogen-xbuild-target:/target -v "$HERE/app":/out debian:trixie-slim \
    cp /target/x86_64-unknown-linux-gnu/release/halogen-demo /out/halogen-demo
cp "$HERE/start.sh" "$HERE/app/start.sh"
chmod +x "$HERE/app/halogen-demo" "$HERE/app/start.sh"
du -sh "$HERE/app"
