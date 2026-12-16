---
title: Deploy a panel
description: Build the binary, configure production access, hold the panels in maintenance and admit traffic after release checks.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Ship the panel with your application binary. Keep its runtime files available and check the migrated database before you admit traffic. Use the [Laravel for Rust deployment guide](https://laravel.com/rust/docs/0.x/deployment) for the server itself.

## Build one binary

Build the application with the driver and optional features your deployment uses.

```shell
cargo build --release
```

`halogen-react` embeds the renderer bundle and serves it under `/vendor/halogen-react/`. The panel needs no separate renderer build, and no Node process unless it [renders its pages on the server](server-rendering.md). Build your own frontend, themes and asset modules according to their instructions.

## Put the files beside it

Deploy `public`, `resources/views` and `storage` with the application. There's no publishing step for the embedded assets. The panel checks the renderer's schema version at boot.

Give each server and worker access to the same [uploads and generated files](files.md). A worker may finish a file that another server later delivers.

## Set the production environment

Replace the installer's local and testing access rule with your [panel policy](../users-and-access/panel-access.md). Supply real credentials for the environment below. Set the public URL before the team registers passkeys or receives links by email.

```ini {title=".env"}
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_KEY=base64:...
APP_URL=https://shop.example.com
DATABASE_URL=postgres://shop:secret@db.internal/shop
QUEUE_CONNECTION=database
CACHE_STORE=database
SESSION_DRIVER=database
```

| Setting | What depends on it |
|---|---|
| `APP_NAME` | Default brand and page title suffix. Override with `Panel::brand_name`. |
| `APP_ENV`, `APP_DEBUG` | Use `production` and `false`. Debug write errors can expose a message and source location in a toast. |
| `APP_KEY` | Keep the same key on all instances and releases. Changing it invalidates sessions, pending uploads and signed application URLs. Existing authenticator secrets need the original key. S3 signs its own URLs with storage credentials. |
| `APP_URL` | Use the public HTTPS origin for links in email and queued notifications. Changing the host affects passkeys registered for that relying party. |
| `QUEUE_CONNECTION` | Pick a connection the workers consume. The doctor flags `sync` outside development. |
| `CACHE_STORE` | Share a store such as `database` or `redis` across servers and console commands. It holds maintenance state, throttles, upload quotas, one-time export links and session locks. |
| `SESSION_DRIVER` | Use a shared server-side store such as `database` or `redis`, so that the session lock can order its writes. The default, `cookie`, keeps the session in the browser, which drops one over 4 KB, and the doctor flags it outside development. |
| `SESSION_LIFETIME` | Set the minutes after which an [idle session](#run-one-write-of-a-session-at-a-time) ends. The default is 120. |
| `SESSION_DOMAIN` | Set a common parent such as `.example.com` for a login shared across [tenant domains](../tenancy/domains.md). |
| `BROADCAST_CONNECTION`, `REVERB_*` | Supply the [broadcast service settings](realtime.md) for live updates. |
| Plugin settings | Provide every required configuration section before boot. |

## Trust the load balancer and the hosts

In `configure()`, add both calls to your existing `with_middleware` closure. Replace the example proxy range with the networks that actually terminate HTTPS. List the application, panel and tenant hosts you serve.

::include[../../../rust/examples/shop/docs/deployment/src/deployment.rs#deployment/deployment/3]{meta='title="src/app.rs"'}

A trusted proxy lets the application recover the client address for throttling and the HTTPS scheme for secure cookies. Without that trust, multiple visitors can share the proxy's address. The explicit host list replaces the default. Other hosts receive `400`. Serve the panel over HTTPS for passkeys and browser history encryption.

## Run one write of a session at a time

A request that writes the session reads the whole of it first and saves the whole of it at the end. If two overlapped, the last to finish would undo what the other saved, such as a logout. So a form post, an action, a login, a visit to a page and a search or a filter on a list hold a cache lock while they use a server-side session. Choose the maximum hold time and the wait separately.

| Panel method | Default | Effect |
|---|---|---|
| `session_lock` | 10 seconds | Set the maximum hold time. Choose a span of at least one second. |
| `session_lock_wait` | 10 seconds | Wait for another write to finish. Zero refuses immediately if busy. |
| `without_session_lock` | Locking on | Allow overlapping writes. |

A write that waits too long receives `423 Locked` and `Retry-After: 1`, and the renderer shows a toast. An action that outlives its lock can overlap the next write. Requests without a session cookie and sessions using the `cookie` driver take no lock. A `memory` cache coordinates only one process.

The requests that the page sends by itself only read the session, such as a poll's or a deferred widget's. They take no lock, run beside each other and beside a write, and save nothing. The toast of a save waits for the page that the save leads to.

The session ends `SESSION_LIFETIME` minutes after the last request that saved it, so it lasts while someone works in the panel and ends on time in a tab that only polls.

| Request | Extends the session |
|---|---|
| A visit to a page, a form post, an action, an autosave, a login | Yes |
| A search, a filter, a sort, a page or a tab that someone picks on a list | Yes |
| A poll, a live update, a badge, a deferred widget, a chart's filter, the rows that scrolling loads | No |
| Validation as someone types, an upload | No |
| A read that answers JSON, a discussion's messages, a broadcast channel's authorization | No |

The server refuses every request of an ended session, and what the user typed stays on the page.

| After the session ended | A page without an unsaved form | A page with one |
|---|---|---|
| A poll, or another request that the page sends by itself | Goes to the login page | Stays, with a toast that says that nothing is being saved |
| A save, an action, the validation of a field | Goes to the login page | Stays with what the user typed, under the same toast |
| A page, a search or a filter that the user picks | Goes to the login page | Goes to the login page |

The login leads back to the page. **Log in** on the toast opens it in another tab, and once the user is logged in there, the form saves. They choose its files again, since an upload belongs to [the session that sent it](../forms/file-upload.md).

[Autosave](../forms/drafts-and-autosave.md#autosave-the-edit-page) extends the session while someone types on the edit page. A user who logged in with **Remember me** is logged in again and goes on.

## Hold the panels in maintenance

Use `halogen:down` to pause every panel. The command writes a marker in the default cache. Use the same store for web and console processes. The command rejects `memory` and `discard`.

```shell
./halogen-shop halogen:down --with-secret --retry=60 --refresh=15
```

| Option | Effect |
|---|---|
| `--with-secret` | Generate 32 letters and digits and print the bypass URL. |
| `--secret <SECRET>` | Supply a secret of letters, digits, `-` and `_` instead of generating one. |
| `--retry <SECONDS>` | Set `Retry-After` on maintenance responses. |
| `--refresh <SECONDS>` | Tell browsers when to reload the maintenance page. |

Panel requests return `503 Service Unavailable`. Full visits see the maintenance page and JSON requests get a message. An Inertia visit receives the maintenance page as an Inertia response. An already open panel keeps the user's form and shows a maintenance toast. Readiness, MCP and OAuth endpoints return a bare `503`. The application's `/up` stays live.

Use the generated URL under a panel path, such as `/admin/{secret}`, to inspect the release. It sets an encrypted cookie for 12 hours and redirects to the panel home. You still need to sign in. Protect the printed URL. The cache stores only the SHA-256 hash, and changing the secret invalidates older cookies.

## Deploy a release

Run the release commands from the application directory or set `APP_BASE_PATH`. Pause the panels for migrations and use the production configuration for the [strict inspection](doctor.md). Before the final command, check the panel through the printed URL and resolve any findings.

```shell
./halogen-shop halogen:down --with-secret --retry=60
./halogen-shop migrate --force
./halogen-shop halogen:doctor --strict
./halogen-shop halogen:up
```

For a panel that renders on the server, run `./halogen-shop halogen:ssr` next and restart its Node process, before the application.

Start or restart the application with the release binary.

```shell
./halogen-shop
```

Restart workers with the same release. Open Inertia pages reload on the next visit if asset versions changed.

Use `/up` for frequent liveness checks. The optional [readiness route](doctor.md#probe-a-release-before-it-takes-traffic) checks storage and the database. It returns `503` during maintenance, so end maintenance before waiting for readiness.

## Run what the panel needs beside the server

Supervise [workers and scheduled tasks](workers.md). Workers deliver mail, actions, exports, imports, notifications and broadcasts. Run the scheduler every minute and register pruning. For live updates, provide a [Reverb service](realtime.md) reachable by browsers. For pages rendered on the server, keep the [Node process](server-rendering.md#run-it-with-each-release) running on each host.

## Serve panels on their own hosts

Set `Panel::domain` to restrict a panel to one host. Panels on different domains can share a path, including `/`. Panel identity scopes channels, activity and generated files. After a host or path change, earlier export links return `404`.

## Troubleshooting

| Symptom | Check first |
|---|---|
| Several users hit a login throttle together | Trusted proxy networks and the client address the application sees. |
| Email points to the wrong destination | Scheme and host in `APP_URL`. |
| Panel requests return `400` | The explicit host list. |
| Everyone loses their session on release | The key on each instance. |
| Toasts say that a request waited too long | Slow writes in the same session and cache latency. |
| Users are logged out while a page is open | `SESSION_LIFETIME`, which [polls and typing in a form don't extend](#run-one-write-of-a-session-at-a-time). |
| Maintenance commands have no visible effect | The cache store used by the console and by each server. |

## See also

- Reference: [Production checklist](checklist.md)
- Reference: [Console commands](../reference/commands.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
