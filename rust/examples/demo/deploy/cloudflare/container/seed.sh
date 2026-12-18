#!/bin/sh
# Starts the demo over: no uploads or backups, the database built and seeded, and the schedule's tasks synced for the
# Operations plugin's Schedule page. `seeded` goes first and comes back last, so the next start runs a seed that stopped
# midway again.
set -e
cd /app
rm -rf storage/app/seeded storage/app/private storage/app/public storage/app/backups
./halogen-demo migrate:fresh --seed --force
./halogen-demo schedule-monitor:sync
touch storage/app/seeded
