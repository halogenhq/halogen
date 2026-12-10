#!/bin/sh
# Every start is a fresh demo: the disk comes from the image, so the database is built and seeded anew.
set -e
cd /app
./halogen-demo migrate:fresh --seed --force
exec ./halogen-demo serve
