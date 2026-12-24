#!/bin/sh
# Gathers what the image holds into container/app: the demo's x86-64 Linux release binary, whose path is the first
# argument, and The Forge's translations, public assets, views and storage layout. git lists the paths, so that nothing
# ignored gets in, and tar follows the links to examples/forge, which the image doesn't hold.
set -e
[ -f "$1" ] || { echo "usage: $0 <path to the halogen-demo binary>" >&2; exit 1; }
HERE=$(cd "$(dirname "$0")" && pwd)
DEMO=$(cd "$HERE/../../.." && pwd)
rm -rf "$HERE/app" && mkdir -p "$HERE/app"
(cd "$DEMO" && git ls-files -z lang public resources storage | tar --null -T - -chf -) | tar -x -C "$HERE/app"
cp "$1" "$HERE/app/halogen-demo"
cp "$HERE/seed.sh" "$HERE/start.sh" "$HERE/app/"
chmod +x "$HERE/app/halogen-demo" "$HERE/app/seed.sh" "$HERE/app/start.sh"
du -sh "$HERE/app"
