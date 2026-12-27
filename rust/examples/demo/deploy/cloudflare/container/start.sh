#!/bin/sh
# A container that starts from a snapshot has its data already; one that starts from the image seeds it.
set -e
cd /app
# Cloudflare draws the certificate behind the Worker's HTTPS at each start. Outside Cloudflare there is none.
if [ -f /etc/cloudflare/certs/cloudflare-containers-ca.crt ]; then
	cp /etc/cloudflare/certs/cloudflare-containers-ca.crt /usr/local/share/ca-certificates/
	update-ca-certificates
fi
[ -f storage/app/seeded ] || ./seed.sh
# The container has no supervisor, so each loop starts its process again, as after a reset drops the tables under it.
keep() {
	while :; do
		./halogen-demo "$@" || true
		sleep 1
	done
}
# One worker takes every queue of The Forge's: the backups, the search index, the mail and the meetups' photos' conversions
# have queues of their own.
keep queue:work --queue=default,mail,search,backups,media &
keep schedule:work &
exec ./halogen-demo serve
