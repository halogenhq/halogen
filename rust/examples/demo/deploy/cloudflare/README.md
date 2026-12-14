# The Forge on Cloudflare Containers

This directory, `rust/examples/demo/deploy/cloudflare` in Halogen's repository, deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev).

## How it works

A Worker (`src/index.ts`) fronts one Durable Object, `Forge`, named by the request's host. The Durable Object runs one `basic` container of the image that `container/Dockerfile` describes.

- **Fresh data.** The container migrates and seeds a SQLite database each time it starts (`container/start.sh`), so every start serves a fresh demo.
- **Resets.** The container sleeps after ten minutes without a request. A Durable Object alarm also stops it an hour after it starts, so a demo in steady use resets too.
- **A shared account.** The Worker passes `DEMO_LOGIN_EMAIL`, `DEMO_LOGIN_PASSWORD` and `DEMO_NOTICE`, which fill in the login form and tell visitors that they share the demo and when it resets. With a shared account, the panel leaves multi-factor authentication out, since one visitor's second factor would lock everyone else out of the account until the next reset.
- **Proxy headers.** The Worker drops any forwarded headers the visitor sent and sets `X-Forwarded-Proto` and `X-Forwarded-For` itself, and the container trusts it as its proxy.
- **New images.** A deploy doesn't restart a running container. The Durable Object replaces one that runs an older image the next time a request arrives.
- **Logs.** The Worker has Workers Logs on, which keep its output and the container's for seven days. The app logs to stderr, so a container that fails to start says why there. `npx cf observability tail --worker halogen-demo` streams them, and the dashboard's Query Builder searches them.

## Deploying

The `deploy` workflow (`.github/workflows/deploy.yml`) deploys main's latest commit each time the `build` workflow completes on main. `build` runs on every push that changes the crates, The Forge or the frontend it embeds, and commits the renderer's bundle and the demo's theme first, so the deploy always builds on that commit's output. Deploys queue and run one at a time, in order.

The workflow:

1. Builds `halogen-demo` in release mode with the `sqlite` feature on GitHub's x86-64 Ubuntu 26.04 runner. The image's base is the same release, `ubuntu:26.04`, since the binary needs the C library it was linked against.
2. Runs `container/prepare.sh` with the binary's path. It gathers the image's contents into `container/app`: the binary, and The Forge's `public`, `resources` and `storage` at the checked-out commit.
3. Runs `npx cf deploy` here, which builds the image with the runner's Docker, pushes the layers that Cloudflare's registry lacks, and deploys the Worker. Each version carries the commit as its tag.

Run the workflow from the Actions tab to deploy without a push.

### Settings

The workflow runs in the `demo` environment, which only `main` may deploy to:

| Name | Kind | Value |
|---|---|---|
| `CLOUDFLARE_API_TOKEN` | Secret | An API token with Workers Scripts edit, Containers edit and Account Settings read on the account, Workers Routes edit on the `halogenhq.dev` zone, and User Details and Memberships read |
| `CLOUDFLARE_ACCOUNT_ID` | Variable | The Cloudflare account's ID |
| `APP_KEY` | Secret | The demo's application key, which `cf deploy` uploads as the Worker's secret |

### Images

Cloudflare's registry holds 50 GB per account and keeps every image until it's deleted. `npx cf containers images list` lists them and `npx cf containers images delete <image>:<tag>` deletes one. A Worker version whose image is deleted can't be rolled back to.
