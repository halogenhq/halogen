# The Forge on Cloudflare Containers

This directory deploys The Forge to [demo.halogenhq.dev](https://demo.halogenhq.dev).

## How it works

A Worker (`src/index.ts`) stands in front of one Durable Object, `Forge`, named by the request's host. The Durable Object runs one `basic` container of the image in `container/Dockerfile`.

- **Processes.** `container/start.sh` runs the server, a worker for every queue and the scheduler. It starts the worker and the scheduler again when they stop. Jobs wait in the database, such as the backup that **Back up now** starts.
- **Data.** A container that starts from the image runs `container/seed.sh`, which builds and seeds a SQLite database and fills the Schedule page. What visitors change stays until one of them resets the demo or a deploy replaces the image.
- **Backups.** They go to `storage/app/backups` on the container's disk. The image's `sqlite3` dumps the database.
- **Fee statements.** The image's Chrome prints them. It is most of the image's size, and each deploy takes the newest stable release.
- **Reset.** **Reset the demo** in the user menu runs `container/seed.sh`, which the image names in `DEMO_RESET_COMMAND`. It deletes the uploads and the backups, and seeds the database again. This signs everyone out.
- **Sleep.** After ten minutes without a request, the Durable Object's alarm takes a [snapshot](https://developers.cloudflare.com/containers/guides/snapshots/) of the container's disk and stops the container. The next request starts it from that snapshot. Cloudflare keeps a snapshot for 30 days after its last start. A container that stops on its own, as when its host goes down, starts from the last snapshot, without the changes made since.
- **New images.** A deploy doesn't restart a running container. Once the Durable Object runs the deployed Worker, it replaces a container on an older image at the next request, which can come minutes later. A snapshot starts only on the image it was taken from, and The Forge's migrations change in place, so each image starts from the seed.
- **Version.** Every response from the container carries `X-Forge-Version`, the commit whose image runs. It is the tag of the Worker's version, read from the [version metadata](https://developers.cloudflare.com/workers/runtime-apis/bindings/version-metadata/) binding, `VERSION`.
- **Shared account.** `DEMO_LOGIN_EMAIL` and `DEMO_LOGIN_PASSWORD` fill in the login form. Nobody can delete that account or change its email, password or role, and the panel asks for no second factor, so one visitor can't lock the others out. With them set, Missing pages shows the seed's alone, so nobody can write into the others' list by asking for an address.
- **Proxy headers.** The Worker drops the forwarded headers that a visitor sends and sets `X-Forwarded-Proto` and `X-Forwarded-For` itself. The container trusts it as its proxy. Visitors read each other's logins in the activity log, so `X-Forwarded-For` holds an address made up for each visitor, never their own.
- **Logs.** Workers Logs keeps the output of the Worker and of the container for seven days. The app logs to stderr, so a container that fails to start says why there. Stream them with `npx cf observability tail --worker halogen-demo`, or search them in the dashboard's Query Builder.

## The assistant

With `GROQ_API_KEY`, the demo's assistant answers with Groq's `openai/gpt-oss-120b`. The container starts with `enableInternet: false`, so its chats go through the Worker:

- The Durable Object starts the container with `AI_PROVIDER=ollama`, `OLLAMA_URL=http://api.groq.com/openai/v1`, `OLLAMA_MODEL`, and a token that it draws at each start as `OLLAMA_API_KEY`.
- It [intercepts](https://developers.cloudflare.com/containers/configuration/outbound-traffic/) the container's HTTP to `api.groq.com`. The `Groq` entrypoint accepts only a `POST` to `/openai/v1/chat/completions` with that token, and answers `403` to anything else. It puts Groq's key in the token's place and sends the chat on over HTTPS. The key stays in the Worker.
- Visitors share the staff's accounts, so The Forge gives each member 50,000 tokens a day (`daily_token_budget`). Groq's limits for the key apply too.
- Without the key, the Worker sets none of this and The Forge's script answers, as it does on your machine and in CI.

## AI clients

Claude, Claude Code and VS Code connect to the panel's MCP server at `https://demo.halogenhq.dev/admin/forge/mcp`. Each one's client ID is the HTTPS URL of a document that describes it, which the panel reads before it asks the user to let the client in.

- The Worker intercepts the container's HTTPS to the hosts of `CLIENT_DOCUMENTS` in `src/index.ts`. The `ClientDocuments` entrypoint accepts only a `GET` of a document in that list, and answers `403` to anything else. To let another client connect, add its document there.
- `container/start.sh` trusts [the certificate](https://developers.cloudflare.com/containers/configuration/outbound-traffic/#trust-the-ca-certificate) that Cloudflare draws at each start.
- An intercepted host resolves to an IPv4 address and a private IPv6 one. The panel refuses a host with a private address, so the image sets `RES_OPTIONS=no-aaaa`, which leaves the IPv6 one out.

## Deploying

`.github/workflows/deploy.yml` deploys the latest commit of `main` once a day, since a deploy puts the visitors' data back to the seed. To deploy at once, run it from the Actions tab.

The workflow:

1. Runs `npm run copies` for the renderers' bundles and the demo's theme, then builds `halogen-demo` on GitHub's x86-64 Ubuntu 26.04 runner. The image is based on `ubuntu:26.04` too, since the binary needs the C library it was linked against.
2. Builds the image from `container/Dockerfile`, with the repository as its context, and starts it. The deploy stops, and the live demo keeps its version, if `/up` doesn't answer.
3. Runs `npx cf deploy` here. It pushes the layers that Cloudflare's registry lacks, and deploys the Worker with its secrets, `APP_KEY` and `GROQ_API_KEY`. Each version has the commit as its tag.
4. Requests the live demo until it answers with the commit in `X-Forge-Version`, which also prompts the Durable Object to replace the container.

### Settings

The workflow runs in the `demo` environment, which only `main` may deploy to:

| Name | Kind | Value |
|---|---|---|
| `CLOUDFLARE_API_TOKEN` | Secret | An API token with Workers Scripts edit, Containers edit and Account Settings read on the account, Workers Routes edit on the `halogenhq.dev` zone, and User Details and Memberships read |
| `CLOUDFLARE_ACCOUNT_ID` | Variable | The Cloudflare account's ID |
| `APP_KEY` | Secret | The demo's application key, which `cf deploy` uploads as the Worker's secret |
| `GROQ_API_KEY` | Secret | Groq's API key for [the assistant](#the-assistant), which `cf deploy` uploads as the Worker's secret |

### Images and snapshots

Cloudflare's registry holds 50 GB for each account and keeps an image until you delete it. List the images with `npx cf containers images list`, and delete one with `npx cf containers images delete <image>:<tag>`. You can't roll back to a Worker version whose image is deleted.

Each sleep takes a snapshot, which expires by itself. `npx cf containers snapshots list` lists them. They are free while snapshots are in beta.
