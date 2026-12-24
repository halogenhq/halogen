# The Forge on Cloudflare Containers

This directory, `rust/examples/demo/deploy/cloudflare` in Halogen's repository, deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev).

## How it works

A Worker (`src/index.ts`) fronts one Durable Object, `Forge`, named by the request's host. The Durable Object runs one `basic` container of the image that `container/Dockerfile` describes.

- **The processes.** `container/start.sh` runs the server, with a queue worker of every queue and the scheduler beside it, which it starts again when they stop. The jobs wait in the database, a backup that "Back up now" starts among them.
- **The data.** A container that starts from the image builds and seeds a SQLite database and syncs the schedule's tasks for the Schedule page (`container/seed.sh`). What visitors change stays until one of them resets the demo or a deploy replaces the image.
- **Backups.** The Backup plugin writes its archives to `storage/app/backups`, on the container's disk, and dumps the database with the image's `sqlite3`.
- **Resetting.** "Reset the demo" in the user menu runs `container/seed.sh`, which the image names in `DEMO_RESET_COMMAND`. It deletes the uploads and the backups, rebuilds the database, seeds it and syncs the schedule's tasks, which signs everyone out.
- **Sleeping.** After ten minutes without a request, the Durable Object's alarm takes a [snapshot](https://developers.cloudflare.com/containers/guides/snapshots/) of the container's disk and stops the container. The next request starts it from that snapshot. Cloudflare keeps a snapshot for 30 days after its last start. A container that stops on its own, as when its host goes down, starts again from the last snapshot, without the changes made since.
- **New images.** A deploy doesn't restart a running container. Once the Durable Object runs the new Worker version, it replaces a container that runs an older image at the next request, which can come minutes after the deploy. A snapshot starts only on the image it was taken from, and The Forge's migrations change in place, so a new image starts from the seed.
- **The version that answers.** Every response from the container carries `X-Forge-Version`, the tag of the Worker version whose image runs, which is its commit. The Worker reads it from its [version metadata](https://developers.cloudflare.com/workers/runtime-apis/bindings/version-metadata/) binding, `VERSION`.
- **A shared account.** The Worker passes `DEMO_LOGIN_EMAIL` and `DEMO_LOGIN_PASSWORD`, which fill in the login form. The account's email, password and role can't change, nobody can delete it, and the panel leaves multi-factor authentication out, so one visitor can't lock the others out.
- **Proxy headers.** The Worker drops any forwarded headers the visitor sent and sets `X-Forwarded-Proto` and `X-Forwarded-For` itself, and the container trusts it as its proxy.
- **Logs.** The Worker has Workers Logs on, which keep its output and the container's for seven days. The app logs to stderr, so a container that fails to start says why there. `npx cf observability tail --worker halogen-demo` streams them, and the dashboard's Query Builder searches them.

## The assistant

With `GROQ_API_KEY`, the demo's assistant answers with Groq's `openai/gpt-oss-120b`, and the container still starts with `enableInternet: false`:

- The Durable Object starts the container with `AI_PROVIDER=ollama`, `OLLAMA_URL=http://api.groq.com/openai/v1`, `OLLAMA_MODEL`, and a token that it draws at each start as `OLLAMA_API_KEY`.
- It [intercepts](https://developers.cloudflare.com/containers/configuration/outbound-traffic/) the container's HTTP to `api.groq.com`, the one host that the container can resolve. The `Groq` entrypoint refuses anything but a `POST` to `/openai/v1/chat/completions` with that token, puts Groq's key in its place, and sends the chat on over HTTPS. The key stays in the Worker, and a URL that a visitor points at Groq gets a `403`.
- Every visitor shares the staff's accounts, so The Forge gives each member 50,000 tokens a day (`daily_token_budget`). Groq's own limits for the key apply too.
- Without the key, the Worker sets none of this, and The Forge's script answers, as it does locally and in CI.

## Deploying

The `deploy` workflow (`.github/workflows/deploy.yml`) deploys main's latest commit once a day, at 20:00 UTC, since a deploy puts the visitors' data back to the seed. To deploy at once, run it from the Actions tab.

The workflow:

1. Builds the renderer's bundle and the demo's theme from that commit (`npm run copies`), then `halogen-demo` in release mode with the `sqlite` feature on GitHub's x86-64 Ubuntu 26.04 runner. The image's base is the same release, `ubuntu:26.04`, since the binary needs the C library it was linked against.
2. Runs `container/prepare.sh` with the binary's path. It gathers the image's contents into `container/app`: the binary, the container's scripts, and what git tracks of The Forge's `lang`, `public`, `resources` and `storage`. It follows their links to `examples/forge`, so the image holds the files themselves and the theme that step 1 built.
3. Builds the image, starts it and runs `halogen:doctor --strict` in it. It stops the deploy when the login page doesn't answer, the doctor has a finding, which the log names, the theme or the icon doesn't answer, or the image lacks the system's CA certificates, without which the assistant's HTTP client won't build, and the live demo keeps its version. It notes the bundle's URL, `app.js?id=…`, from the login page.
4. Runs `npx cf deploy` here, which builds the image with the runner's Docker, pushes the layers that Cloudflare's registry lacks, and deploys the Worker with its secrets, `APP_KEY` and `GROQ_API_KEY`. Each version carries the commit as its tag.
5. Requests the live login page every ten seconds, which also prompts the Durable Object to replace the container, until it answers with the commit in `X-Forge-Version` and the bundle's URL from step 3. The run fails after ten minutes without them, and names what the demo serves.

### Settings

The workflow runs in the `demo` environment, which only `main` may deploy to:

| Name | Kind | Value |
|---|---|---|
| `CLOUDFLARE_API_TOKEN` | Secret | An API token with Workers Scripts edit, Containers edit and Account Settings read on the account, Workers Routes edit on the `halogenhq.dev` zone, and User Details and Memberships read |
| `CLOUDFLARE_ACCOUNT_ID` | Variable | The Cloudflare account's ID |
| `APP_KEY` | Secret | The demo's application key, which `cf deploy` uploads as the Worker's secret |
| `GROQ_API_KEY` | Secret | Groq's API key for [the assistant](#the-assistant), which `cf deploy` uploads as the Worker's secret |

### Images and snapshots

Cloudflare's registry holds 50 GB per account and keeps every image until it's deleted. `npx cf containers images list` lists them and `npx cf containers images delete <image>:<tag>` deletes one, the only way to remove them. A Worker version whose image is deleted can't be rolled back to.

Each sleep takes a snapshot, which expires by itself. `npx cf containers snapshots list` lists them. Snapshots are free while they are in beta.
