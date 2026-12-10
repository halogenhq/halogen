#!/bin/sh
# Gathers what the image holds into container/app: the binary that the cross-build left in the Docker volume
# `halogen-xbuild-target`, and The Forge's public assets, views and storage layout at the checkout's HEAD, the commit
# that the cross-build archives. Run from rust/examples/demo, git archive takes those paths relative to it.
set -e
HERE=$(cd "$(dirname "$0")" && pwd)
DEMO=$(cd "$HERE/../../.." && pwd)
rm -rf "$HERE/app" && mkdir -p "$HERE/app"
git -C "$DEMO" archive --format=tar HEAD public resources storage | tar -x -C "$HERE/app"
docker run --rm -v halogen-xbuild-target:/target -v "$HERE/app":/out debian:trixie-slim \
    cp /target/x86_64-unknown-linux-gnu/release/halogen-demo /out/halogen-demo
cp "$HERE/start.sh" "$HERE/app/start.sh"
chmod +x "$HERE/app/halogen-demo" "$HERE/app/start.sh"
du -sh "$HERE/app"
