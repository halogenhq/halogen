# Deployment

- [Introduction](#introduction)
- [Before you deploy](#before-you-deploy)
- [Building](#building)
- [No asset step, nothing to cache](#no-asset-step-nothing-to-cache)
- [The environment](#the-environment)
- [Queue workers](#queue-workers)
- [Uploads and files](#uploads-and-files)
- [Database notifications](#database-notifications)

## Introduction

A panel deploys with the application it is part of: Laravel for Rust's [deployment guide](https://github.com/laravel/rust-framework/blob/0.x/docs/deployment.md) covers the build, the server, the migrations, the queue workers and the scheduler. This page covers what a panel adds to it, which is little.

## Before you deploy

- **Who may enter.** The `AdminPolicy::view_panel` that `halogen:install` writes lets users in only while `APP_ENV` is `local`, so a fresh install lets nobody in production until you write your own rule (see [Installation](installation.md#who-may-enter-the-panel)). `halogen::any_user` is for development only.
- **The boot check.** The panel checks its resources, pages and plugins when the application starts, and refuses to start with a list of every problem it finds. `cargo test` runs the same check in `tests/panel_boots.rs`, so run it before you build a release, and a mistake fails your CI rather than your deploy (see [Testing](testing.md#the-boot-check)).
- **HTTPS.** The browser encrypts the panel's history only in a secure context, so serve the panel over HTTPS, and trust your load balancer so that the URLs the panel signs and links to start with `https://` (see [Security](security.md#history-encryption)).

## Building

```shell
cargo build --release
```

That builds the panel too. The React bundle that renders it, its fonts and its icons are embedded in the `halogen` crate, which serves them from the binary under `/vendor/halogen/`, with a content hash in each URL for cache busting. The panel's own views are embedded as well, so the server needs nothing of Halogen's beside the binary.

If your application has [custom components or pages](plugins.md#asset-modules), its asset module is yours to build and serve from `public/`, as its own frontend is. A panel without them needs no Node, in development or in production.

## No asset step, nothing to cache

A panel has no `vendor:publish`, no asset build and no cache command to run on deploy:

- **Assets** come from the crate that your application compiles against, so the bundle always matches the server's schema; `cargo update -p halogen` upgrades both at once. Don't copy the bundle into `public/vendor/halogen/`: Laravel for Rust serves a file there in place of the embedded one, which would pin an old bundle.
- **Resources, pages and widgets** are registered in Rust and compiled into the binary, so there is nothing to discover or index at run time. Each resource builds its form and table once, when the panel boots.
- **Icons** are part of the bundle, loaded as the pages use them.
- **Translations** are compiled in, from the `include_str!` that `Panel::translations` takes.

To deploy a new version, replace the binary and restart the server and the queue workers.

## The environment

The panel reads the environment that your application already sets:

| Setting | Why the panel needs it |
|---|---|
| `APP_KEY` | Encrypts the panel's cookies and the upload tokens, and signs the private files' URLs. Changing it logs users out and voids the uploads that no save took yet. |
| `APP_URL` | The links in the password reset and verification emails, and in queued exports' notifications. |
| `APP_ENV`, `APP_DEBUG` | `production` and `false`: the installed access rule lets nobody in outside `local`. |
| A plugin's section, such as `REDIRECTS_POST_PATH` | A panel whose plugin's config section isn't set refuses to start. |

## Queue workers

Run a queue worker, as the deployment guide describes, when the panel uses any of these:

- `Panel::password_reset()` and `email_verification()`, whose emails the queue sends;
- a queued export, an XLSX export or an import, which run over a queue batch;
- notifications that your code queues with `notification::to(..).queue(..)`.

A worker runs the code it was compiled with, so restart it on every deploy, as you restart the server.

## Uploads and files

A `FileUpload` keeps each upload on the panel's files disk, `Panel::files_disk(..)` or else the default disk, for a day before a save copies it to the field's disk. The files then live on the disks your fields name: a local `storage/` directory belongs to one server, and many hosts erase it on every deploy, so keep uploads on an S3-compatible disk in production. A private disk's files show through signed URLs that last 30 minutes, and only the disk named `public`, or a field marked `visibility(FileVisibility::Public)`, serves public URLs. Queued exports and import failures are files on the files disk too, in a directory of the user who asked for them. The panel fails to boot when its files disk is public (see [Security](security.md#exports-and-imports)).

Run the scheduler, as the deployment guide describes, and schedule `halogen:prune`, which deletes the uploads that no save took within a day and the export and import files older than a week:

```rust
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
}
# fn main() {}
```

## Database notifications

`laravel halogen:install --notifications` writes the migration of the notifications' table, which runs with your other migrations: `./example-app migrate --force` in your deploy, as the deployment guide shows.
