#!/bin/sh
# A container that starts from a snapshot has its data already; one that starts from the image seeds it.
set -e
cd /app
[ -f storage/app/seeded ] || ./seed.sh
exec ./halogen-demo serve
