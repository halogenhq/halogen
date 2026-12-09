# The Forge on Cloudflare Containers

This directory deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev).

## How it works

A Worker (`src/index.ts`) fronts one Durable Object, `Forge`, named by the request's host. The Durable Object runs one `basic` container of the image that `container/Dockerfile` describes.

- **Fresh data.** The container migrates and seeds a SQLite database each time it starts (`container/start.sh`), so every start serves a fresh demo.
- **Resets.** The container sleeps after ten minutes without a request. A Durable Object alarm also stops it an hour after it starts, so a demo in steady use resets too.
- **A shared account.** The Worker passes `DEMO_LOGIN_EMAIL`, `DEMO_LOGIN_PASSWORD` and `DEMO_NOTICE`, which fill in the login form and tell visitors that they share the demo and when it resets. With a shared account, the panel leaves multi-factor authentication out, since one visitor's second factor would lock everyone else out of the account until the next reset.
- **Proxy headers.** The Worker drops any forwarded headers the visitor sent and sets `X-Forwarded-Proto` and `X-Forwarded-For` itself, and the container trusts it as its proxy.
- **New images.** A deploy doesn't restart a running container. The Durable Object replaces one that runs an older image the next time a request arrives.

## Deploying

The app is a release build of `halogen-demo` for x86-64 Linux. It is cross-compiled from a Halogen checkout whose `examples/demo` is the demo commit being deployed. The build runs in Docker, with its target directory in the volume `halogen-xbuild-target`. `git archive` leaves a submodule out, so the demo's files go in as a second archive:

```sh
cd path/to/halogen
( git archive --format=tar HEAD; git -C examples/demo archive --format=tar --prefix=examples/demo/ HEAD ) |
  docker run -i --rm -v halogen-xbuild-target:/target -v halogen-xbuild-cargo:/usr/local/cargo/registry rust:1.100-trixie bash -c '
    set -e
    mkdir -p /src && tar -x -i -C /src
    apt-get update -qq && apt-get install -y -qq gcc-x86-64-linux-gnu libc6-dev-amd64-cross
    rustup target add x86_64-unknown-linux-gnu
    cd /src/examples/demo
    export CARGO_TARGET_DIR=/target CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc \
      CC_x86_64_unknown_linux_gnu=x86_64-linux-gnu-gcc AR_x86_64_unknown_linux_gnu=x86_64-linux-gnu-ar \
      CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_STRIP=symbols
    cargo build --release --locked -p halogen-demo --no-default-features --features sqlite --target x86_64-unknown-linux-gnu'
```

Opt-level 1 and one job keep the build within a small Docker VM's memory: compiling The Forge's crate beside another takes more than 6 GiB.

Then, in this directory:

```sh
npm ci
DEMO_REF=HEAD ./container/prepare.sh
npx cf deploy --secrets-file .secrets.env
```

- `prepare.sh` gathers the image's contents into `container/app`: the binary from the volume, plus this repository's `public`, `resources` and `storage` at `DEMO_REF`.
- `.secrets.env` holds `APP_KEY` and is never committed.
- When `docker push` stalls, push the saved image with `crane` instead, after logging in with `cf containers registries credentials generate`. `cf deploy` then skips the push.
