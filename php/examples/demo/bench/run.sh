#!/usr/bin/env bash
# The bench of the panel: The Forge under PHP-FPM and under Octane, each with one worker, and bench/run.php's cases on both.
#
#   DB_CONNECTION=pgsql DB_DATABASE=halogen_bench BENCH_ROWS=10000 bench/run.sh
#
# It empties the database, whose name must hold "bench". It takes php-fpm and frankenphp from PATH, or from PHP_FPM and the directory of frankenphp in PATH.
set -euo pipefail
cd "$(dirname "$0")/.."

export FORGE="$PWD" FPM_PORT="${FPM_PORT:-8111}" FPM_LISTEN="${FPM_LISTEN:-8112}" OCTANE_PORT="${OCTANE_PORT:-8113}"
export BENCH_FPM="http://127.0.0.1:$FPM_PORT" BENCH_OCTANE="http://127.0.0.1:$OCTANE_PORT"
# Passkeys take https or localhost.
export APP_ENV=production APP_DEBUG=false APP_NAME='The Forge' APP_URL="http://localhost:$FPM_PORT"
export APP_KEY=base64:ZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmZmY=
export CACHE_STORE=file SESSION_DRIVER=file QUEUE_CONNECTION=database MAIL_MAILER=array BROADCAST_CONNECTION=log
# A backup may run for half an hour, and the boot refuses a queue that would take its job for lost before that.
export DB_QUEUE_RETRY_AFTER=1860

case "$DB_DATABASE" in *bench*) ;; *) echo 'The bench empties DB_DATABASE, whose name must hold "bench".' >&2; exit 1 ;; esac
php artisan migrate:fresh --seed --force >/dev/null
php artisan optimize
trap 'kill $(jobs -p) 2>/dev/null; php artisan optimize:clear >/dev/null' EXIT
"${PHP_FPM:-php-fpm}" --nodaemonize --fpm-config bench/php-fpm.conf -d opcache.enable=1 &
frankenphp run --config bench/Caddyfile &
php artisan octane:start --server=frankenphp --workers=1 --max-requests=0 --port="$OCTANE_PORT" --log-level=error &
for address in "$BENCH_FPM" "$BENCH_OCTANE"; do
  curl --silent --show-error --fail --retry 30 --retry-all-errors --retry-delay 1 --output /dev/null "$address/admin/login"
done

php bench/run.php
