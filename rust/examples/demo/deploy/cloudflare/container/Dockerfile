# The Forge, built on the demo workflow's Ubuntu 26.04 runner and copied in as is: no step runs inside the image while it
# builds, and the binary needs the C library it was linked against.
FROM --platform=linux/amd64 ubuntu:26.04
WORKDIR /app
COPY app/ /app/
ENV APP_NAME="The Forge" \
    APP_ENV=production \
    APP_DEBUG=false \
    LOG_CHANNEL=stderr \
    LOG_LEVEL=info \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    DB_CONNECTION=sqlite \
    DATABASE_URL="sqlite://storage/app/database.sqlite?mode=rwc&journal_mode=wal" \
    SESSION_DRIVER=database \
    CACHE_STORE=database \
    QUEUE_CONNECTION=sync \
    MAIL_MAILER=log \
    FILESYSTEM_DISK=local \
    INERTIA_SSR=false
EXPOSE 8080
ENTRYPOINT ["/app/start.sh"]
