# The Forge, built on the demo workflow's Ubuntu 26.04 runner and copied in as is, since the binary needs the C library it
# was linked against. The scheduler reads its cron timezones from the system's tz database, which the base image leaves out,
# and the Backup plugin dumps the SQLite database with sqlite3. The HTTP client, which the assistant's provider uses, won't
# build without the system's CA certificates. A host that the Worker answers for resolves to an IPv4 and a private IPv6
# address, and the panel reads an AI client's document from public addresses alone, so the container asks for IPv4.
FROM --platform=linux/amd64 mirror.gcr.io/library/ubuntu:26.04
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates sqlite3 tzdata && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY app/ /app/
ENV RES_OPTIONS=no-aaaa \
    APP_NAME="The Forge" \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal" \
    SESSION_DRIVER=database \
    DEMO_RESET_COMMAND=/app/seed.sh \
    CACHE_STORE=database \
    QUEUE_CONNECTION=database \
    MAIL_MAILER=log \
    FILESYSTEM_DISK=local \
    INERTIA_SSR=false
EXPOSE 8080
ENTRYPOINT ["/app/start.sh"]
