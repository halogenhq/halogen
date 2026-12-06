# Deployment

- [Introduction](#introduction)
- [Before you deploy](#before-you-deploy)
- [Checking a release](#checking-a-release)
- [Building](#building)
- [No asset step, nothing to cache](#no-asset-step-nothing-to-cache)
- [Caching and compression](#caching-and-compression)
- [The environment](#the-environment)
- [Queue workers](#queue-workers)
- [Uploads and files](#uploads-and-files)
- [Database notifications](#database-notifications)
- [Tracing](#tracing)

## Introduction

A panel deploys with the application it is part of. Laravel for Rust's [deployment guide](https://github.com/laravel/rust-framework/blob/0.x/docs/deployment.md) covers the build, the server, the migrations, the queue workers and the scheduler; this page covers the little that a panel adds.

## Before you deploy

- **Write who may enter.** The `AdminPolicy::view_panel` that `halogen:install` writes lets users in only while `APP_ENV` is `local` or `testing`, so a fresh install lets nobody into a production panel until you write your own rule (see [Installation](installation.md#who-may-enter-the-panel)). `halogen::any_user` is for development only.
- **Run the boot check in CI.** The panel checks its renderer, resources, pages and plugins when the application starts, and refuses to start with a list of every problem. The `panel_boots` test runs the same check in `cargo test`, so a mistake fails your CI rather than your deploy (see [Testing](testing.md#the-boot-check)).
- **Run `halogen:doctor` against the release's database.** The boot check reads the code alone; the doctor reads the database and the configuration too (see [Checking a release](#checking-a-release)).
- **Serve the panel over HTTPS.** The browser encrypts the panel's history only in a secure context (see [Security](security.md#history-encryption)). Trust your load balancer, so that the URLs the panel signs and links to start with `https://`.

## Checking a release

```shell
laravel halogen:doctor
```

The doctor checks what the boot check can't see from the code alone. For each resource, it reads the model's table through the model's connection, prints the policy method that decides each ability, and reports:

- a table that doesn't exist, or a column that the model reads and the table lacks;
- a form field whose nullability isn't the column's: an `Option` field over a `NOT NULL` column fails its save without a value, and a column that allows `NULL` under a field that isn't an `Option` fails to load;
- a `.unique()` field with no unique index on its column alone, which two saves at once can both pass. A composite index, such as one on `(tenant_id, slug)`, allows the same value once per tenant, so it doesn't count; a `unique_where` field is left to the partial or composite index that enforces it;
- a relation's key, a foreign key or a `#[belongs_to]` column, that no index starts with, which the relation managers, the filters, the counts and the cascades look up;
- a sortable column, or the default sort's, that no index starts with;
- on a table of 100,000 rows or more, a searched column, which a search for part of a value reads in every row, and a list that counts every row on each page, which `simple_paginate()` or `cursor_paginate()` spare;
- a resource `without_projection`, whose pages receive every column.

For the panel, it reports `without_history_encryption` and `allow_public_files_disk`, and, outside `local` and `testing`, `any_user` and a default queue that is `sync`. It also reports a [table of notifications](#database-notifications) that the database lacks, and a files disk that the panel can't write a file to. It compares the columns' presence, their nullability and the indexes only, since each database engine names its types its own way.

The doctor advises and exits successfully whatever it finds. `--strict` exits with `1` when it finds a problem, so that a deploy step stops on one:

```shell
laravel halogen:doctor --strict
```

`Panel::readiness_route()` answers `GET {panel}/ready` with the same checks, for a deploy's readiness probe: `204 No Content` when they find no problem, and `503 Service Unavailable` when they find one, without saying which, which only the command tells. The route takes no session. Each request reads every resource's table and counts its rows, so the route allows 6 requests a minute: probe it before a release takes traffic rather than on every health check.

## Building

```shell
cargo build --release
```

The release build includes the panel. Its [renderer](renderers.md)'s crate, `halogen-react`, embeds the bundle that draws the panel, with its stylesheets, its fonts and its icons, and the panel serves them from the binary under `/vendor/halogen-react/`. The panel's views are embedded in `halogen`, and a plugin's [embedded asset module](plugins.md#writing-a-plugin) in the plugin's crate, so the server needs nothing of Halogen's beside the binary.

The `halogen` crate's [cargo features](installation.md#cargo-features) are all on by default. An application that writes no XLSX export, renders no custom component and runs no generator may turn them off to build fewer dependencies.

When your application has [custom components or pages](plugins.md#asset-modules), their asset module is yours to build and serve from `public/`, like the rest of your frontend, and so is a [custom theme](panel.md#custom-theme). A panel without them needs no Node, in development or in production.

## No asset step, nothing to cache

A panel has no `vendor:publish`, no asset build and no cache command to run on deploy:

- **Assets** come from the renderer's crate that your application compiles against. The panel refuses to boot with a renderer built for another schema version than `halogen`'s, so the bundle always matches the server's schema, and `cargo update -p halogen -p halogen-react` upgrades both at once. The panel serves its embedded bundle even when `public/vendor/halogen-react/` holds a copy, so a copy can't pin an old one.
- **Resources, pages and widgets** are registered in Rust and compiled into the binary, so there is nothing to discover or index at run time. Each resource builds its form and table once, when the panel boots.
- **Icons** are part of the renderer's bundle. Each loads the first time a page shows it, and the browser keeps it until a release changes it.
- **Translations** are compiled in, from the JSON that `Panel::translations` takes.

To deploy a version, replace the binary and restart the server and the queue workers.

## Caching and compression

The panel sets the caching and the compression of what it serves, so a proxy or a CDN in front of it needs no rules of its own for the panel:

- **The bundle's chunks and fonts** have a hash of their content in their names, so the browser keeps them for a year as `immutable` and never asks for them again: a reload of a page that the browser has seen makes no request for them. A release that changes one gives it another name, which the next page loads.
- **The entry script, the stylesheets and the shared modules that the import map gives asset modules** keep their names, such as `app.js`, `app.css` and `fonts.css`. The pages link them with their content hash in the query string (`app.js?id=…`), which makes them `immutable` too, and a deploy that changes them reloads the pages that are open. Requested without that hash, they are sent `no-cache`.
- **Responses are compressed** with Brotli or gzip, as the browser accepts: the bundle, the pages and their Inertia visits. A body under 32 bytes, an image and an event stream go out as they are, and so does a CSV export, which the panel streams as it reads the rows.

The panel compresses each response as it sends it, with [tower-http](https://docs.rs/tower-http)'s `CompressionLayer`, which the [middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#tower-layers) describes. If your application adds the same layer to its global middleware for its own routes, the panel's responses arrive compressed once: the layer never compresses a response twice.

## The environment

The panel reads the environment that your application already sets:

| Setting | Why the panel needs it |
|---|---|
| `APP_NAME` | Names the panel, unless `Panel::brand_name` sets another name: the pages' titles end with it, and the brand shows it in place of a logo or as the logo's text alternative. |
| `APP_KEY` | Encrypts the panel's cookies and the upload tokens, and signs the private files' URLs. Changing it logs users out and voids the uploads that no save has taken yet. |
| `APP_URL` | Builds the links in the password reset and verification emails, and in queued exports' notifications. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`. The installed access rule lets nobody in outside `local` and `testing`. With `APP_DEBUG` on, the toast of a failed write shows the error's message and the place in the code it came from, and the panel reads its renderer's bundle from the crate's `dist/` directory while that directory exists, for a frontend build that watches it. |
| A plugin's config section, such as `REDIRECTS_POST_PATH` | A panel whose plugin's section isn't set refuses to start. |

## Queue workers

Run a queue worker, as the deployment guide describes, when the panel uses any of these:

- `Panel::password_reset()` or `email_verification()`, whose emails go through the queue;
- a queued export, an XLSX export or an import, which run as a queue batch;
- notifications that your code queues with `notification::to(..).queue(..)`.

A `sync` default queue runs this work inside the request, which `halogen:doctor` reports outside `local` and `testing`. A worker runs the code it was compiled with, so restart it on every deploy, along with the server.

## Uploads and files

A `FileUpload` keeps each upload on the panel's files disk, which `Panel::files_disk(..)` names and which is the default disk otherwise, until a save copies it to the field's disk. The stored files then live on the disks your fields name. A local `storage/` directory belongs to one server, and many hosts erase it on every deploy, so keep uploads on an S3-compatible disk in production.

A private disk's files are shown through signed URLs that last 30 minutes; only the disk named `public`, or a field marked `visibility(FileVisibility::Public)`, serves public URLs. Queued exports and the failed rows of imports are files on the files disk too, each in a directory of the user who asked for it. The panel refuses to start when its files disk is public (see [Security](security.md#exports-and-imports)), and `halogen:doctor` reports a files disk that it can't write to.

Run the scheduler, as the deployment guide describes, and schedule `halogen:prune`. It deletes the uploads that no save took within a day, and the files of exports and imports older than a week:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

## Database notifications

`laravel halogen:install --notifications` writes the migration of the notifications' table, which runs with your other migrations in the `migrate --force` step of your deploy. `halogen:doctor` reports a panel whose bell has no table to read.

## Tracing

With Laravel for Rust's OpenTelemetry exporter on, as its [tracing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/tracing.md) describes, each request's trace shows its queries. A panel's routes are the same for every resource, such as `/admin/{resource}`, so the panel opens a span of its own around each stage of a resource's request, under the request's span and around the queries that the stage runs:

| Span | What it times |
|---|---|
| `halogen.authorize` | A policy check: `view_any` before a list or an export, `create` or `update` before a save, and an action's `authorize` on each record it runs on, the records that a bulk action skips included |
| `halogen.validate` | The form's validation of a save or of an imported row |
| `halogen.write` | The write of a record, an action's run on one, or a delete |
| `halogen.query` | The read of a list's page or count, of a record, or of each batch of an export |

Each span has the attributes `halogen.resource`, the resource's slug, such as `posts`, and `halogen.action`: `index`, `view`, `edit`, `store`, `update`, `delete`, `export` or `import`, or the name of the action that runs. Your tracing tool can group the time by resource and action with them. No span carries a record's values.
