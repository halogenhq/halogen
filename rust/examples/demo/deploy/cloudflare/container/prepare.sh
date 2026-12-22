#!/bin/sh
# Gathers what the image holds into container/app: the demo's x86-64 Linux release binary, whose path is the first
# argument, and The Forge's translations, public assets, views and storage layout at the checkout's HEAD, the commit the binary was
# built from. git archive takes those paths relative to rust/examples/demo.
set -e
[ -f "$1" ] || { echo "usage: $0 <path to the halogen-demo binary>" >&2; exit 1; }
HERE=$(cd "$(dirname "$0")" && pwd)
DEMO=$(cd "$HERE/../../.." && pwd)
rm -rf "$HERE/app" && mkdir -p "$HERE/app"
git -C "$DEMO" archive --format=tar HEAD lang public resources storage | tar -x -C "$HERE/app"
cp "$1" "$HERE/app/halogen-demo"
cp "$HERE/seed.sh" "$HERE/start.sh" "$HERE/app/"
chmod +x "$HERE/app/halogen-demo" "$HERE/app/seed.sh" "$HERE/app/start.sh"
du -sh "$HERE/app"
