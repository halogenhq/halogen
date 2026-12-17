#!/bin/sh
# A container that starts from a snapshot has its data already; one that starts from the image seeds it.
set -e
cd /app
[ -f storage/app/seeded ] || ./seed.sh
# The container has no supervisor, so each loop starts its process again, as after a reset drops the tables under it.
keep() {
	while :; do
		./halogen-demo "$@" || true
		sleep 1
	done
}
keep queue:work &
keep schedule:work &
exec ./halogen-demo serve
