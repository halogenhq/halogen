# Deployment

- [Introduction](#introduction)
- [Before you deploy](#before-you-deploy)
- [Building](#building)
- [No asset step, nothing to cache](#no-asset-step-nothing-to-cache)
- [Caching and compression](#caching-and-compression)
- [The environment](#the-environment)
- [Hosts and domains](#hosts-and-domains)
- [Checking a release](#checking-a-release)
- [Queue workers](#queue-workers)
- [Imports and workflows](#imports-and-workflows)
- [Realtime](#realtime)
- [Uploads and files](#uploads-and-files)
- [Pruning](#pruning)
- [Database notifications](#database-notifications)
- [Tracing](#tracing)

## Introduction

A panel belongs to your application and ships inside it. Laravel for Rust's [deployment guide](https://github.com/laravel/rust-framework/blob/0.x/docs/deployment.md) covers the build, the server, the migrations, the queue workers and the scheduler. This page covers what a panel adds to them, for one panel or several.

## Before you deploy

- **Write who may enter.** The `AdminPolicy::view_panel` that `halogen:install` writes admits users only while `APP_ENV` is `local` or `testing`, so nobody enters a production panel until you replace it with a rule of your own (see [Installation](installation.md#who-may-enter-the-panel)). `halogen::any_user` is for development alone.
- **Run the boot check in CI.** As the application starts, each panel checks its renderer, resources, pages, dashboards, tenancy and plugins, and the application refuses to start, listing every problem it found. The `panel_boots` test runs the same check under `cargo test`, so a mistake fails your CI rather than your deploy (see [Testing](testing.md#the-boot-check)).
- **Run `halogen:doctor` against the release's database.** The boot check reads the code alone; the doctor reads the database and the configuration as well (see [Checking a release](#checking-a-release)).
- **Serve the panel over HTTPS.** Browsers encrypt the panel's history only in a secure context (see [Security](security.md#history-encryption)), and they create and use passkeys only there. Trust your load balancer, so that the URLs that the panel signs and links to start with `https://`.

## Building

```shell
cargo build --release
```

The release build holds every panel whole. The crate of the panel's [renderer](renderers.md), `halogen-react`, embeds the bundle that draws the panel, with its stylesheets, fonts and icons, and the panel serves them from the binary under `/vendor/halogen-react/`. `halogen` embeds the panel's views, and a plugin's crate embeds the plugin's [embedded asset module](plugins.md#writing-a-plugin). The server therefore needs the binary and nothing else of Halogen's.

The `halogen` crate's [cargo features](installation.md#cargo-features) are all on by default. An application that writes no XLSX export, renders no custom component and runs no generator can turn them off and compile fewer dependencies.

An application with [custom components or pages](plugins.md#asset-modules) builds their asset module itself and serves it from `public/`, like the rest of its frontend, and so does one with a [custom theme](panel.md#custom-theme). A panel with none of these needs no Node, in development or in production.

## No asset step, nothing to cache

A panel's deploy has no `vendor:publish`, no asset build and no cache command:

- **Assets** come from the renderer's crate that your application compiles against. The panel won't boot with a renderer built for a schema version other than `halogen`'s, so the bundle always matches the server's schema, and `cargo update -p halogen -p halogen-react` upgrades both at once. The panel serves its embedded bundle even when `public/vendor/halogen-react/` holds a copy, so no stray copy can pin an older bundle.
- **Resources, pages, dashboards and widgets** are registered in Rust and compiled into the binary, which leaves nothing to discover or index at run time. Each resource builds its form and table once, as its panel boots.
- **Icons** are part of the renderer's bundle. Each loads the first time a page shows it, and the browser keeps it until a release changes it.
- **Translations** are compiled into the binary from the JSON that `Panel::translations` takes.

To deploy a version, replace the binary and restart the server and the queue workers.

## Caching and compression

The panel decides how everything it serves is cached and compressed, so a proxy or a CDN in front of it needs no rules for the panel:

- **The bundle's chunks and fonts** carry a hash of their content in their names. The browser keeps them for a year as `immutable` and never asks for them again, so reloading a page that it has already seen requests none of them. A release that changes one gives it a different name, which the next page loads.
- **The entry script, the stylesheets and the shared modules that the import map gives asset modules** have fixed names, such as `app.js`, `app.css` and `fonts.css`. Pages link them with their content hash in the query string (`app.js?id=…`), which makes them `immutable` too, and a deploy that changes one reloads the pages that are open. Requested without that hash, they are sent `no-cache`. A plugin's or a host's [stylesheets](plugins.md) are linked the same way, after the panel's own.
- **Responses are compressed** with Brotli or gzip, whichever the browser accepts: the bundle, the pages and their Inertia visits alike. A body under 32 bytes, an image and an event stream go out as they are, and so does a CSV export, which the panel streams as it reads the rows.

Each response is compressed as it is sent, by [tower-http](https://docs.rs/tower-http)'s `CompressionLayer`, which the [middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#tower-layers) describes. The layer never compresses a response twice, so an application that adds it to its global middleware for its own routes still sends the panel's responses compressed once.

## The environment

The panel reads the environment variables that your application sets anyway:

| Setting | What the panel does with it |
|---|---|
| `APP_NAME` | Names the panel, unless `Panel::brand_name` gives another name: every page's title ends with it, and the brand shows it in place of a logo, or as the logo's text alternative. |
| `APP_KEY` | Encrypts the panel's cookies, its upload tokens and the secrets of its users' authenticator apps, and signs the URLs of private files. Changing it logs every user out, voids the uploads that no save has taken yet, and leaves the authenticator apps' secrets unreadable, so that each user of one must set it up again. |
| `APP_URL` | Builds the links of the password reset and verification emails, and of the notifications of queued work. Its host is the relying party of the users' [passkeys](panel.md#authentication-pages): a passkey made for one host signs in only there, so moving the panel to another host leaves its users' passkeys unusable. |
| `APP_ENV`, `APP_DEBUG` | Set them to `production` and `false`. Outside `local` and `testing`, the installed access rule admits nobody. With `APP_DEBUG` on, the toast of a failed write shows the error's message and the place in the code it came from, and the panel reads its renderer's bundle from the crate's `dist/` directory while that directory exists, for a frontend build that watches it. |
| `SESSION_DOMAIN` | With [tenant domains](panel.md#tenant-domains), names the parent domain of the panel's host and the tenants' hosts, as `.example.com`, so that a login on the panel's host holds on each tenant's host. |
| `BROADCAST_CONNECTION`, `REVERB_*` | Connect a panel that [broadcasts](#realtime) to its Reverb server. |
| A plugin's config section, such as `REDIRECTS_POST_PATH` | A panel refuses to start while one of its plugins' sections is unset. |

## Hosts and domains

A panel answers under its path on `APP_URL`'s host unless [`domain("write.example.com")`](panel.md#domains) mounts it on a host of its own, and a panel with [tenant domains](panel.md#tenant-domains) answers each tenant on its own host, as `forge.example.com`. Every host other than `APP_URL`'s and its subdomains is one of the application's [trusted hosts](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#trusting-hosts), or the application refuses its requests: with tenant domains, trust the parent domain and its subdomains, as `trust_hosts(["example.com", "*.example.com"])`, and serve each tenant's host from the application.

Two panels on two hosts may share a path, such as `/` on `admin.example.com` and on `app.example.com`. Each keeps its own writes in its activity log and broadcasts them on channels of its own, which its domain names.

## Checking a release

```shell
laravel halogen:doctor
```

The doctor looks at what the code alone can't show the boot check, for every panel of the application, under a heading for each once there is more than one. For each resource, it reads the model's table through the model's connection, prints the policy method behind each ability, and reports:

- a missing table, or a column that the model reads and its table lacks;
- a form field and its column that disagree about `NULL`: an `Option` field over a `NOT NULL` column fails its save when left empty, and a nullable column under a field that isn't an `Option` fails to load;
- a `.unique()` field with no unique index to enforce it, since two saves at the same moment can both pass the check. The index holds the column alone, or for a resource that a tenant owns through a column, the tenant's column and the field's column together, as `(publication_id, email)`, since the field is unique within each tenant. Any other composite index allows the value more than once and doesn't count, and a `unique_where` field is left to the partial or composite index that enforces it;
- a relation's key, a foreign key or a `#[belongs_to]` column, that no index starts with, though the relation managers, the filters, the counts and the cascades look records up by it;
- a sortable column, or the column of the default sort, that no index holds in the list's order. A list that every query filters by equality first sorts through an index that starts with those columns: a tenant-owned resource's index starts with the tenant's column, as `(publication_id, published_at)`, and a nested resource's with its parent's key, in either order beside the tenant's;
- on a table of 100,000 rows or more, a searched column, since a search for part of a value reads every row, and a list that counts all of its rows on each page, which `simple_paginate()` or `cursor_paginate()` avoids;
- a resource with `without_projection`, which sends every column to its pages.

For each panel as a whole, it reports `without_history_encryption` and `allow_public_files_disk`, and, outside `local` and `testing`, `any_user` and a `sync` default queue. It also reports a missing [table of notifications](#database-notifications), and a files disk that the panel can't write a file to. It compares columns only by their presence, their nullability and their indexes, since every database engine names its types its own way.

The doctor only advises: whatever it finds, it exits successfully. With `--strict`, it exits with `1` when it finds a problem, so a deploy step stops there:

```shell
laravel halogen:doctor --strict
```

For a deploy's readiness probe, `Panel::readiness_route()` answers `GET {panel}/ready` with the same checks of that panel: `204 No Content` when they find nothing, and `503 Service Unavailable` when they find a problem. The route doesn't say which problem; only the command does. It takes no session. Each request reads the table of every resource and counts its rows, so the route allows 6 requests a minute: probe it before a release takes traffic, not on every health check.

## Queue workers

A panel needs a queue worker, run as the deployment guide describes, when it uses any of these:

- `Panel::password_reset()` or `email_verification()`, and the codes of [email authentication](panel.md#authentication-pages), which queue their emails;
- an action marked [`queued()`](actions.md), which runs in jobs of 100 records and sums up its run in a database notification;
- a queued export or an XLSX export, which runs as a queue batch of a job for every 10,000 records;
- an import, which runs on a durable [workflow](#imports-and-workflows) of queue batches;
- a panel that [broadcasts](#realtime), whose broadcasts the framework delivers through the queue;
- the notifications of [discussions](discussions.md), which reach their readers through the queue;
- notifications that your own code queues with `notification::to(..).queue(..)`.

On a `sync` default queue, that work runs inside the request instead, and `halogen:doctor` reports such a queue outside `local` and `testing`. A worker runs the code that it was compiled with, so restart it with the server on every deploy.

Each job runs under the panel and the tenant of the request that queued it, which it carries with it. Before it reads or writes anything, a job of a queued action, an export or an import checks again that the panel lets its user in and, in a panel with tenants, that they still belong to the tenant, so a user who lost either while the job waited writes nothing more.

An export freezes the keys of its records as it starts, in files of 10,000 keys on the files disk, so each job writes its part of the file from records that no later write moves between parts. The jobs write their parts to the files disk, which the batch deletes once they have all run. A workbook is then written through the system's temporary directory, `TMPDIR` or `/tmp`, before it goes to the files disk, so the worker needs room there for the largest workbook that its users export.

## Imports and workflows

An import keeps its run in the framework's workflow tables, and records each row that it writes in an `imported_rows` table, so that a run that a stopped worker left goes on without writing a row twice. A panel with an import needs both migrations:

```rust,standalone_crate
// database/migrations/2026_01_01_000000_create_workflow_tables.rs
laravel::workflow::tables!();
```

```rust,standalone_crate
// database/migrations/2026_01_01_000001_create_imported_rows_table.rs
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imported_rows", |table| {
            table.string("import_id").length(26);
            table.big_integer("line");

            table.primary(["import_id", "line"]);
        })
        .await
}
```

Schedule the framework's `workflow:recover`, which requeues a run whose wake-up a stopped worker lost, and `workflow:prune`, which deletes the finished runs, as the [workflows guide](https://laravel.com/rust/docs/workflows#commands) describes. `laravel workflow:list --name=halogen.import.SubscriberResource` lists the runs of one resource's imports, and `workflow:cancel {id}` stops one. A run that failed keeps its file and the record of the rows it wrote, so `workflow:retry {id}` resumes it from the step that failed, without writing a row twice.

## Realtime

A panel built with [`broadcasting()`](panel.md#realtime) sends each write of its records, and each notification sent with `Notification::broadcast`, to the browsers that show them. The browsers connect to a Reverb server, and the application publishes to it through its default broadcast connection, as the framework's [broadcasting guide](https://laravel.com/rust/docs/broadcasting) describes:

```ini
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=…
REVERB_APP_KEY=…
REVERB_APP_SECRET=…
REVERB_HOST=ws.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

- **The server.** In production, use a managed Reverb server, such as Laravel Cloud's, rather than `laravel reverb:start`.
- **The browser.** It receives the key, the host, the port and the scheme, never the secret, and connects to the same host and port that the application publishes to. A deploy whose browsers must reach Reverb at another address than the server does can't say so yet.
- **The Content Security Policy.** The panel adds the Reverb server's origin to its `connect-src`, so a proxy that sets its own policy must allow that origin too.
- **The queue.** Broadcasts go through the queue, so a panel that broadcasts needs a [queue worker](#queue-workers), and a write's broadcast reaches the browsers once a worker has run it.
- **Tenants.** In a panel with tenants, each page authorizes its channels at its tenant's own endpoint, `POST {panel}/{tenant}/broadcasting/auth`, on the tenant's host with tenant domains, which a proxy in front of the application passes through as it passes the pages.

Without a Reverb connection, as with `BROADCAST_CONNECTION=log` or with no key, the panel broadcasts nothing, and each live list polls its records every 15 seconds instead.

## Uploads and files

A `FileUpload` sends each file to the panel ahead of the form, and the panel keeps it on its files disk, the one that `Panel::files_disk(..)` names or else the default disk. The file waits there until the save, the action's run or the page's submit that takes it copies it to the field's own disk. From then on, the stored files live on the disks that your fields name. A local `storage/` directory belongs to one server, and many hosts wipe it on every deploy, so in production keep uploads on an S3-compatible disk.

The files of a private disk are shown through signed URLs that last 30 minutes. Only the disk named `public`, or a field marked `visibility(FileVisibility::Public)`, serves public URLs. The files of queued exports and the rows that imports failed on live on the files disk as well, each in a directory of the user who asked for it, for the panel and the tenant that they asked under. The panel won't start with a public files disk (see [Security](security.md#exports-and-imports)), and `halogen:doctor` reports a files disk that it can't write to.

The panel's [`exports_retention`](panel.md#requests-and-writes), a week unless set, says how long the files of exports and imports stay. Past it, a link to one answers `410` with a page saying that the file expired, whether or not the file is still on the disk. The directory of a file names the panel by its URL, so a release that moves a panel to another host or path leaves the links of the files written before it answering `404`.

## Pruning

Run the scheduler, as the deployment guide describes, and schedule `halogen:prune`:

```rust,standalone_crate
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

Each run cleans every panel of the application, and deletes:

- the uploads that nothing took within a day;
- the files of exports and imports older than the exports retention, with the record of the rows that those imports wrote;
- the [activity log](activity-log.md#retention)'s entries older than its retention, for a panel that sets one with `activity_log_retention`. Without it, the log keeps every entry;
- the drafts of [collaborative fields](panel.md#working-together) that nobody edited for a while;
- the personal access tokens that expired or were revoked more than a day ago, for a panel that keeps them with `access_tokens::<AccessToken>()`, whose model and migration `halogen:install --ai` writes;
- the OAuth codes and tokens that expired or were revoked more than a day ago, for a panel whose MCP server turns OAuth on with `Mcp::new().oauth()` and keeps its tables with `oauth_store::<OAuthClient>()`, which `halogen:install --ai` writes too.

A file that can't be deleted is reported, and the next run tries it again.

## Database notifications

`laravel halogen:install --notifications` writes the migration of the notifications' table, which your deploy's `migrate --force` step runs with your other migrations. Queued actions and queued exports and imports tell their users how they went through these notifications. `halogen:doctor` reports a panel whose bell has no table to read.

## Tracing

With Laravel for Rust's OpenTelemetry exporter on, as its [tracing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/tracing.md) describes, each request's trace shows its queries. Every resource shares the panel's routes, such as `/admin/{resource}`, so the panel opens spans of its own, under the request's span, around each stage of a resource's request and the queries that the stage runs:

| Span | What it times |
|---|---|
| `halogen.authorize` | A policy check: `view_any` before a list or an export, `create` or `update` before a save, and an action's `authorize` on each record it runs on, the records that a bulk action skips included |
| `halogen.validate` | The form's validation of a save, or of an imported row |
| `halogen.write` | The write of a record, an action's run on one, or a delete |
| `halogen.query` | The read of a list's page or count, of a record, or of each batch of an export |

Each span carries two attributes: `halogen.resource`, the resource's slug, such as `posts`, and `halogen.action`, which is `index`, `view`, `edit`, `store`, `update`, `delete`, `export` or `import`, or the name of the action that runs. With them, a tracing tool can group the time by resource and by action. No span carries a record's values.
