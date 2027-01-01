# The Forge, with the repository as its build context. The deploy workflow's Ubuntu 26.04 runner builds the binary, which
# needs the C library it was linked against. The scheduler reads its cron timezones from the system's tz database, which the
# base image leaves out, and the Backup plugin dumps the SQLite database with sqlite3. The HTTP client, which the assistant's
# provider uses, won't build without the system's CA certificates. A host that the Worker answers for resolves to an IPv4 and
# a private IPv6 address, and the panel reads an AI client's document from public addresses alone, so the container asks for
# IPv4. The Documents plugin prints with Chrome, since Ubuntu's own chromium is a snap, which a container can't run. Root
# can't start Chrome's sandbox here, and it prints the app's own views alone, without a way to the internet.
FROM scratch AS chrome
ADD https://dl.google.com/linux/direct/google-chrome-stable_current_amd64.deb /chrome.deb

FROM --platform=linux/amd64 mirror.gcr.io/library/ubuntu:26.04
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates sqlite3 tzdata && rm -rf /var/lib/apt/lists/*
RUN --mount=from=chrome,source=/chrome.deb,target=/tmp/chrome.deb \
    apt-get update && apt-get install -y --no-install-recommends /tmp/chrome.deb fonts-noto-core && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY rust/target/release/halogen-demo rust/examples/demo/deploy/cloudflare/container/*.sh ./
COPY rust/examples/demo/resources resources
COPY examples/forge/lang/vi.json lang/
COPY examples/forge/public public
COPY examples/forge/frontend/dist public/build
RUN mkdir -p storage/app storage/logs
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
    LARAVEL_PDF_CHROME_BINARY=/usr/bin/google-chrome-stable \
    LARAVEL_PDF_CHROME_NO_SANDBOX=true \
    INERTIA_SSR=false
EXPOSE 8080
ENTRYPOINT ["/app/start.sh"]
