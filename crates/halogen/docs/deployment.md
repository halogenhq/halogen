# Deployment

- [Introduction](#introduction)
- [Before you deploy](#before-you-deploy)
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
- **Run the boot check in CI.** The panel checks its resources, pages and plugins when the application starts, and refuses to start with a list of every problem. The `panel_boots` test runs the same check in `cargo test`, so a mistake fails your CI rather than your deploy (see [Testing](testing.md#the-boot-check)).
- **Serve the panel over HTTPS.** The browser encrypts the panel's history only in a secure context (see [Security](security.md#history-encryption)). Trust your load balancer, so that the URLs the panel signs and links to start with `https://`.

## Building

```shell
cargo build --release
```

The release build includes the panel. The React bundle that renders it, its fonts and its icons are embedded in the `halogen` crate, which serves them from the binary under `/vendor/halogen/`. The panel's views are embedded too, so the server needs nothing of Halogen's beside the binary.

When your application has [custom components or pages](plugins.md#asset-modules), their asset module is yours to build and serve from `public/`, like the rest of your frontend. A panel without them needs no Node, in development or in production.

## No asset step, nothing to cache

A panel has no `vendor:publish`, no asset build and no cache command to run on deploy:

- **Assets** come from the crate that your application compiles against, so the bundle always matches the server's schema, and `cargo update -p halogen` upgrades both at once. The panel serves the embedded bundle even when `public/vendor/halogen/` holds a copy, so a copy can't pin an old one.
- **Resources, pages and widgets** are registered in Rust and compiled into the binary, so there is nothing to discover or index at run time. Each resource builds its form and table once, when the panel boots.
- **Icons** are part of the bundle. Each loads the first time a page shows it, and the browser keeps it until a release changes it.
- **Translations** are compiled in, from the JSON that `Panel::translations` takes.

To deploy a new version, replace the binary and restart the server and the queue workers.

## Caching and compression

The panel sets the caching and the compression of what it serves, so a proxy or a CDN in front of it needs no rules of its own for the panel:

- **The bundle's chunks and fonts** have a hash of their content in their names, so the browser keeps them for a year as `immutable` and never asks for them again: a reload of a page that the browser has seen makes no request for them. A new version of the bundle has new names, which the next page loads.
- **The entry script, the stylesheet and the shared modules that the import map gives asset modules** keep their names. The pages link them with their content hash in the query string (`app.js?id=…`), which makes them `immutable` too, and a deploy that changes them reloads the pages that are open.
- **Responses are compressed** with Brotli or gzip, as the browser accepts: the bundle, the pages and their Inertia visits. A body under 32 bytes, an image and an event stream go out as they are, and so does a CSV export, which the panel streams as it reads the rows.

The panel compresses each response as it sends it, with [tower-http](https://docs.rs/tower-http)'s `CompressionLayer`, which the [middleware guide](https://github.com/laravel/rust-framework/blob/0.x/docs/middleware.md#tower-layers) describes. If your application adds the same layer to its global middleware for its own routes, the panel's responses arrive compressed once: the layer never compresses a response twice.

## The environment

The panel reads the environment that your application already sets:

| Setting | Why the panel needs it |
|---|---|
| `APP_KEY` | Encrypts the panel's cookies and the upload tokens, and signs the private files' URLs. Changing it logs users out and voids the uploads that no save has taken yet. |
| `APP_URL` | Builds the links in the password reset and verification emails, and in queued exports' notifications. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`. The installed access rule lets nobody in outside `local` and `testing`. |
| A plugin's config section, such as `REDIRECTS_POST_PATH` | A panel whose plugin's section isn't set refuses to start. |

## Queue workers

Run a queue worker, as the deployment guide describes, when the panel uses any of these:

- `Panel::password_reset()` or `email_verification()`, whose emails go through the queue;
- a queued export, an XLSX export or an import, which run as a queue batch;
- notifications that your code queues with `notification::to(..).queue(..)`.

A worker runs the code it was compiled with, so restart it on every deploy, along with the server.

## Uploads and files

A `FileUpload` keeps each upload on the panel's files disk, which `Panel::files_disk(..)` names and which is the default disk otherwise, until a save copies it to the field's disk. The stored files then live on the disks your fields name. A local `storage/` directory belongs to one server, and many hosts erase it on every deploy, so keep uploads on an S3-compatible disk in production.

A private disk's files are shown through signed URLs that last 30 minutes; only the disk named `public`, or a field marked `visibility(FileVisibility::Public)`, serves public URLs. Queued exports and the failed rows of imports are files on the files disk too, each in a directory of the user who asked for it. The panel refuses to start when its files disk is public (see [Security](security.md#exports-and-imports)).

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

`laravel halogen:install --notifications` writes the migration of the notifications' table, which runs with your other migrations in the `migrate --force` step of your deploy.

## Tracing

With Laravel for Rust's OpenTelemetry exporter on, as its [tracing guide](https://github.com/laravel/rust-framework/blob/0.x/docs/tracing.md) describes, each request's trace shows its queries. A panel's routes are the same for every resource, such as `/admin/{resource}`, so the panel opens a span of its own around each stage of a resource's request, under the request's span and around the queries that the stage runs:

| Span | What it times |
|---|---|
| `halogen.authorize` | A policy check: `view_any` before a list or an export, `create` or `update` before a save, and an action's `authorize` on each record it runs on, the records that a bulk action skips included |
| `halogen.validate` | The form's validation of a save or of an imported row |
| `halogen.write` | The write of a record, an action's run on one, or a delete |
| `halogen.query` | The read of a list's page or count, of a record, or of each batch of an export |

Each span has the attributes `halogen.resource`, the resource's slug, such as `posts`, and `halogen.action`: `index`, `view`, `edit`, `store`, `update`, `export` or `import`, or the name of the action that runs. Your tracing tool can group the time by resource and action with them. No span carries a record's values.
