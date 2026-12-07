# Deployment

- [Introduction](#introduction)
- [Before you deploy](#before-you-deploy)
- [Building](#building)
- [No asset step, nothing to cache](#no-asset-step-nothing-to-cache)
- [Caching and compression](#caching-and-compression)
- [The environment](#the-environment)
- [Checking a release](#checking-a-release)
- [Queue workers](#queue-workers)
- [Uploads and files](#uploads-and-files)
- [Database notifications](#database-notifications)
- [Tracing](#tracing)

## Introduction

A panel is part of your application and ships with it. The build, the server, the migrations, the queue workers and the scheduler are covered by Laravel for Rust's [deployment guide](https://github.com/laravel/rust-framework/blob/0.x/docs/deployment.md). This page covers what a panel adds to them, which is little.

## Before you deploy

- **Write who may enter.** `halogen:install` writes an `AdminPolicy::view_panel` that admits users only while `APP_ENV` is `local` or `testing`. Until you replace it with your own rule, nobody enters a production panel (see [Installation](installation.md#who-may-enter-the-panel)). `halogen::any_user` is meant for development alone.
- **Run the boot check in CI.** When the application starts, the panel checks its renderer, resources, pages, dashboards and plugins, and refuses to start with a list of every problem it found. The `panel_boots` test runs the same check under `cargo test`, so a mistake fails your CI instead of your deploy (see [Testing](testing.md#the-boot-check)).
- **Run `halogen:doctor` against the release's database.** The boot check reads only the code, while the doctor also reads the database and the configuration (see [Checking a release](#checking-a-release)).
- **Serve the panel over HTTPS.** The browser encrypts the panel's history only in a secure context (see [Security](security.md#history-encryption)). Trust your load balancer, so that the URLs that the panel signs and links to begin with `https://`.

## Building

```shell
cargo build --release
```

The panel is part of the release build. The crate of its [renderer](renderers.md), `halogen-react`, embeds the bundle that draws the panel, with its stylesheets, fonts and icons, and the panel serves them from the binary under `/vendor/halogen-react/`. `halogen` embeds the panel's views, and a plugin's crate embeds the plugin's [embedded asset module](plugins.md#writing-a-plugin), so the server needs nothing of Halogen's besides the binary.

Every one of the `halogen` crate's [cargo features](installation.md#cargo-features) is on by default. An application that writes no XLSX export, renders no custom component and runs no generator can turn them off and build fewer dependencies.

An application with [custom components or pages](plugins.md#asset-modules) builds their asset module itself and serves it from `public/`, like the rest of its frontend, and the same goes for a [custom theme](panel.md#custom-theme). A panel without any of them needs no Node, neither in development nor in production.

## No asset step, nothing to cache

Deploying a panel involves no `vendor:publish`, no asset build and no cache command:

- **Assets** come from the renderer's crate that your application compiles against. The panel refuses to boot with a renderer built for a schema version other than `halogen`'s, so the bundle always matches the server's schema, and `cargo update -p halogen -p halogen-react` upgrades the two together. The panel serves its embedded bundle even when `public/vendor/halogen-react/` holds a copy, so no copy can pin an older bundle.
- **Resources, pages, dashboards and widgets** are registered in Rust and compiled into the binary, which leaves nothing to discover or index while the application runs. Each resource builds its form and table once, when the panel boots.
- **Icons** belong to the renderer's bundle. Each one loads the first time a page shows it, and the browser keeps it until a release changes it.
- **Translations** are compiled in, from the JSON that `Panel::translations` takes.

Deploying a version means replacing the binary and restarting the server and the queue workers.

## Caching and compression

The panel sets the caching and the compression of everything it serves, so a proxy or a CDN in front of it needs no panel rules of its own:

- **The bundle's chunks and fonts** carry a hash of their content in their names, so the browser keeps them for a year as `immutable` and never asks for them again: reloading a page that the browser has already seen requests none of them. A release that changes one gives it another name, which the next page loads.
- **The entry script, the stylesheets and the shared modules that the import map gives asset modules** keep fixed names, such as `app.js`, `app.css` and `fonts.css`. The pages link them with their content hash in the query string (`app.js?id=…`), which makes them `immutable` as well, and a deploy that changes them reloads the open pages. Requested without that hash, they are sent `no-cache`.
- **Responses are compressed** with Brotli or gzip, whichever the browser accepts: the bundle, the pages and their Inertia visits. A body under 32 bytes, an image and an event stream are sent as they are, and so is a CSV export, which the panel streams while it reads the rows.

The panel compresses each response as it sends it, with [tower-http](https://docs.rs/tower-http)'s `CompressionLayer`, which the [middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#tower-layers) describes. The layer never compresses a response twice, so if your application adds it to its global middleware for its own routes, the panel's responses still arrive compressed once.

## The environment

The panel reads the environment that your application already sets:

| Setting | What the panel does with it |
|---|---|
| `APP_NAME` | Names the panel, unless `Panel::brand_name` gives another name: every page's title ends with it, and the brand shows it in place of a logo, or as the logo's text alternative. |
| `APP_KEY` | Encrypts the panel's cookies and its upload tokens, and signs the URLs of private files. Changing it logs every user out and voids the uploads that no save has taken yet. |
| `APP_URL` | Builds the links of the password reset and verification emails, and of the notifications of queued exports. |
| `APP_ENV`, `APP_DEBUG` | Set them to `production` and `false`. Outside `local` and `testing`, the installed access rule admits nobody. With `APP_DEBUG` on, the toast of a failed write shows the error's message and the place in the code it came from, and the panel reads its renderer's bundle from the crate's `dist/` directory while that directory exists, for a frontend build that watches it. |
| A plugin's config section, such as `REDIRECTS_POST_PATH` | A panel refuses to start while one of its plugins' sections is unset. |

## Checking a release

```shell
laravel halogen:doctor
```

The doctor checks what the boot check can't see in the code. For each resource, it reads the model's table through the model's connection, prints the policy method that decides each ability, and reports:

- a table that doesn't exist, or a column that the model reads and the table lacks;
- a form field whose nullability differs from its column's: an `Option` field over a `NOT NULL` column fails its save when left empty, and a column that allows `NULL` under a field that isn't an `Option` fails to load;
- a `.unique()` field without a unique index on its column alone, since two saves at the same moment can both pass it. A composite index, such as one on `(tenant_id, slug)`, allows a value once per tenant, so it doesn't count, and a `unique_where` field is left to the partial or composite index that enforces it;
- a relation's key, either a foreign key or a `#[belongs_to]` column, that no index starts with, which the relation managers, the filters, the counts and the cascades look up by;
- a sortable column, or the default sort's column, that no index starts with;
- on a table of 100,000 rows or more, a searched column, which a search for part of a value reads in every row, and a list that counts every row on each page, which `simple_paginate()` or `cursor_paginate()` avoids;
- a resource marked `without_projection`, whose pages receive every column.

For the panel as a whole, it reports `without_history_encryption` and `allow_public_files_disk`, and, outside `local` and `testing`, `any_user` and a `sync` default queue. It reports a [table of notifications](#database-notifications) that the database lacks, and a files disk to which the panel can't write a file. Of the columns, it compares their presence, their nullability and their indexes only, since every database engine names its types in its own way.

Whatever it finds, the doctor only advises and exits successfully. With `--strict`, it exits with `1` when it finds a problem, so a deploy step stops on one:

```shell
laravel halogen:doctor --strict
```

For a deploy's readiness probe, `Panel::readiness_route()` answers `GET {panel}/ready` with the same checks: `204 No Content` when they find nothing, and `503 Service Unavailable` when they find a problem, without naming it, which only the command does. The route takes no session. Each request reads the table of every resource and counts its rows, so the route allows 6 requests a minute: probe it before a release takes traffic, not on every health check.

## Queue workers

Run a queue worker, as the deployment guide describes, when the panel uses any of these:

- `Panel::password_reset()` or `email_verification()`, whose emails are queued;
- a queued export, an XLSX export or an import, each of which runs as a queue batch;
- notifications that your code queues with `notification::to(..).queue(..)`.

With a `sync` default queue, this work runs inside the request, and `halogen:doctor` reports such a queue outside `local` and `testing`. A worker runs the code it was compiled with, so restart it on every deploy, together with the server.

## Uploads and files

A `FileUpload` keeps each upload on the panel's files disk, the disk that `Panel::files_disk(..)` names or else the default disk, until a save copies it to the field's own disk. From then on, the stored files live on the disks that your fields name. A local `storage/` directory belongs to a single server, and many hosts wipe it on every deploy, so keep uploads on an S3-compatible disk in production.

The files of a private disk are shown through signed URLs that last 30 minutes. Only the disk named `public`, or a field marked `visibility(FileVisibility::Public)`, serves public URLs. Queued exports and the failed rows of imports are files on the files disk as well, each in a directory of the user who asked for it. The panel refuses to start when its files disk is public (see [Security](security.md#exports-and-imports)), and `halogen:doctor` reports a files disk that it can't write to.

The files of exports and imports stay for the panel's [`exports_retention`](panel.md#requests-and-writes), a week unless set. Past it, a link to one answers `410` with a page that says the file expired, whether or not the file is still on the disk.

Run the scheduler, as the deployment guide describes, and schedule `halogen:prune`. It deletes the uploads that no save took within a day, and the files of exports and imports older than the panel's exports retention:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

## Database notifications

`laravel halogen:install --notifications` writes the migration of the notifications' table, which runs along with your other migrations in your deploy's `migrate --force` step. `halogen:doctor` reports a panel whose bell has no table to read.

## Tracing

With Laravel for Rust's OpenTelemetry exporter on, as its [tracing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/tracing.md) describes, the trace of each request shows its queries. Every resource shares the panel's routes, such as `/admin/{resource}`, so the panel opens a span of its own around each stage of a resource's request, under the request's span and around the queries that the stage runs:

| Span | What it times |
|---|---|
| `halogen.authorize` | A policy check: `view_any` before a list or an export, `create` or `update` before a save, and an action's `authorize` on each record it runs on, the records that a bulk action skips included |
| `halogen.validate` | The form's validation of a save, or of an imported row |
| `halogen.write` | The write of a record, an action's run on one, or a delete |
| `halogen.query` | The read of a list's page or count, of a record, or of each batch of an export |

Each span carries two attributes: `halogen.resource`, the resource's slug, such as `posts`, and `halogen.action`, which is `index`, `view`, `edit`, `store`, `update`, `delete`, `export` or `import`, or the name of the action that runs. With them, your tracing tool can group the time by resource and by action. No span carries a record's values.
