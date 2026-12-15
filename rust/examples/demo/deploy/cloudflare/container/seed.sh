#!/bin/sh
# Starts the demo over: no uploads, and the database built and seeded. `seeded` goes first and comes back last, so the
# next start runs a seed that stopped midway again.
set -e
cd /app
rm -rf storage/app/seeded storage/app/private storage/app/public
./halogen-demo migrate:fresh --seed --force
touch storage/app/seeded
