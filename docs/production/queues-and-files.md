---
title: Queues & Files
description: Run the queue and the scheduler, and choose where uploads, exports and imports keep their files.
type: how-to
related:
  - production/deployment
  - production/health-checks
  - forms/file-upload
  - resources/importing
  - resources/exporting
  - actions/queued-actions
---

## Introduction

Some work is too slow for a web request, so Halogen gives it to your queue. This covers imports, large exports, queued actions, emails and live updates. An export goes to the queue above 50,000 rows, and only if the panel has [database notifications](../panels/notifications.md).

In production, two processes run beside your web server: a queue worker and the scheduler. They need the same environment as the web server, the same cache and the same disks.

## Running a queue worker

The `sync` connection runs each job inside the request that asked for it, so your team waits for it to finish. In production, choose a real queue:

```ini
QUEUE_CONNECTION=database
```

Then keep a worker running with your process manager:

:::rust
```sh
./halogen-shop queue:work
```
:::

:::go
```sh
./shop queue:work
```
:::

A worker keeps running the version it started with, so restart it after each release. It finishes its current job first, and your process manager starts it again:

:::rust
```sh
./halogen-shop queue:restart
```
:::

:::go
```sh
./shop queue:restart
```
:::

A large Excel export is put together in the worker's temporary directory, which `TMPDIR` names. Make sure it has room. A CSV export doesn't use it.

A job checks access again when it runs. If somebody loses their access after they start a [queued action](../actions/queued-actions.md), the job skips the records they may not change any more.

## Preparing for imports

An [import](../resources/importing.md) runs as a workflow, which can continue after a server stops. The installer writes the migrations it needs:

```sh
laravel halogen:install --imports
```

:::rust
Each run and its steps are kept in the workflow tables:
:::

:::go
Add the lines it prints to `database/migrations/migrations.go`. Each run and its steps are kept in the workflow tables:
:::

::include[../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#test-and-deploy/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/workers/3]{meta='title="database/migrations/migrations.go"'}

Another table notes every row that was written. If a step runs twice, the import skips the rows it already wrote:

::include[../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#test-and-deploy/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/workers/4]{meta='title="database/migrations/migrations.go"'}

This table must be in the same database as the records you import, so that a row and its note are saved together.

Imports also need the tables for job batches and [notifications](../panels/notifications.md). :rust[`laravel::queue::tables!()` creates the first]:go[`queue.CreateTables` creates the first], and `halogen:install --notifications` writes the second. Then run `laravel migrate`.

### Restarting a stopped import

If an import fails halfway, its owner gets a notification that says **Import stopped**. They may choose **Try again** there, and the import continues after the last row it wrote.

This works while the import's files still exist, which is [a week by default](#keeping-exports-longer). If they have another import running into the same list, they must wait for it to finish.

You may also look for a run on the server and cancel it:

:::rust
```sh
./halogen-shop workflow:list --name=app::admin::resources::customers::CustomerResourceImport
./halogen-shop workflow:cancel <id>
```

The name is the path of your resource in the code, with `Import` at the end. To tell two runs apart, look at the `import`, `rows` and `list` attributes of each. They hold its ID, its number of rows and the list it writes to.
:::

:::go
```sh
./shop workflow:list --name halogen.import:models.User --attribute resource=customers
./shop workflow:cancel <id>
```

The name ends with your user type. For an import into a relation manager, add its `relation` attribute. To tell two runs apart, look at the `import`, `rows` and `list` attributes of each. They hold its ID, its number of rows and the list it writes to.
:::

The import finishes the step it is on and starts no other. A cancelled import can't continue, so your team has to upload the file again. Restart a failed one from the panel, since `workflow:retry` doesn't check that its files still exist.

## Running the scheduler

The scheduler deletes old files and picks up work that a stopped server left behind. Run it every minute with cron:

:::rust
```sh
* * * * * cd /srv/shop && ./halogen-shop schedule:run
```

Then schedule three commands:
:::

:::go
```sh
* * * * * cd /srv/shop && ./shop schedule:run
```

Each panel schedules its own cleanup every hour. If you use imports, schedule two more commands and pass this function to `Schedule` in your `laravel.Options`:
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/workers.rs#test-and-deploy/workers/6]{meta='title="src/console/mod.rs"'}

::include[../../go/examples/shop/bootstrap/schedule.go#test-and-deploy/workers/6]{meta='title="bootstrap/schedule.go"'}

If you would rather keep a process running than use cron, use `schedule:work`.

:::rust
If several servers run the scheduler, add `on_one_runner()` to each task. This needs a cache they share.
:::

:::go
If several servers run the scheduler, give them a cache they share. Only one of them then cleans up at a time.
:::

### What the cleanup deletes [#schedule-halogenprune]

The `halogen:prune` command deletes what your panels don't need any more:

| Deletes | After |
|---|---|
| Uploads that no saved form uses | A day. |
| Export and import files | A week, or the time you [choose below](#keeping-exports-longer). |
| Drafts from [editing together](../panels/collaboration.md#deleting-old-drafts) | 30 days without an edit, or the time in :rust[`collaboration_draft_retention`]:go[`CollaborationDraftRetention`]. |
| Conversations with the [assistant](../ai-and-api/assistant.md#limiting-use-and-cost) | 90 days without a message, or the time in the assistant's :rust[`retention`]:go[`Retention`]. |
| Entries of the [activity log](../resources/activity-log.md#deleting-old-entries) | Only the time you set with :rust[`activity_log_retention`]:go[`ActivityLogRetention`]. |
| Expired and revoked [access tokens](../ai-and-api/access-tokens.md) | A day after they stop working. |
| Codes and tokens of apps that [log in with OAuth](../ai-and-api/oauth.md) | A day after they expire or are revoked. |
| Discussions | When their record doesn't exist any more. |

You may also run the command yourself, which cleans up every panel. :go[To clean up one panel from your own code, call its `Prune` method.]

## Choosing a disk for uploads

Product photos on a store are public, while a contract isn't. You may choose the disk and the directory of each [file field](../forms/file-upload.md):

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/products.go#test-and-deploy/workers/files-1]{meta='title="admin/products.go"'}

Use a public disk only for files that anyone on the internet may see.

A few other settings of the field matter in production:

- The :rust[`max_size`]:go[`MaxSize`] method limits each file, in kilobytes of 1,024 bytes, and :rust[`max_files`]:go[`MaxFiles`] limits how many a list may hold.
- The :rust[`visibility`]:go[`Visibility`] method chooses between [public links and signed ones](../forms/file-upload.md#visibility), which expire after 30 minutes.
- The :rust[`without_previews`]:go[`WithoutPreviews`] method shows the names alone, so the form loads no file.

## Keeping private files private [#files]

The panel keeps its own files on one private disk. These are uploads that wait for a save, finished exports and the rows an import couldn't write.

By default, this is your default disk, which `FILESYSTEM_DISK` names. You may choose another using the :rust[`files_disk`]:go[`FilesDisk`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-3]{meta='title="admin/panel.go"'}

The panel then uses this disk whatever `FILESYSTEM_DISK` says. An [export](../resources/exporting.md#always-using-the-queue) or an [import](../resources/importing.md) may name yet another disk with its own :rust[`file_disk`]:go[`FileDisk`] method.

All your servers and workers must reach the same disk. With `local`, share a volume between them. To use an S3 bucket instead, leave out :rust[`files_disk`]:go[`FilesDisk`] and make the bucket your default disk:

```ini
FILESYSTEM_DISK=s3
AWS_BUCKET=shop-private
AWS_DEFAULT_REGION=eu-central-1
```

:::rust
A bucket also needs Laravel's `s3` feature.
:::

The panel won't start if the disk is public. It can't read a bucket's own policy, so check in S3 that the bucket is private.

:::warning
You may skip this check using :rust[`allow_public_files_disk`]:go[`AllowPublicFilesDisk`]. Anyone who has a file's address can then download your exports and your team's uploads.
:::

## Limiting uploads

Each user may send 60 uploads a minute, and more get a `429` response. By default, there is no limit on how much they may have waiting to be saved. You may set one in bytes using :rust[`max_pending_upload_bytes`]:go[`MaxPendingUploadBytes`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-5]{meta='title="admin/panel.go"'}

An upload above this limit gets a `422` response, and the form shows the reason. The size of one file is set [on its field](../forms/file-upload.md).

:::rust
Laravel itself stops a request above 16 MB. If your team uploads larger files, raise that limit with Laravel's `LimitUploads` middleware.
:::

:::go
Laravel itself stops an upload above 16 MB. If a field has a larger `MaxSize`, Halogen raises that limit for its uploads. It allows the field's size and 1 MB more, for the rest of the request.
:::

Your proxy may have a limit of its own, such as `client_max_body_size` in nginx.

## Keeping exports longer

The files of an [export](../resources/exporting.md) or an import are kept for a week. After that, nobody can download the export or [try a failed import again](#restarting-a-stopped-import). You may change this time using :rust[`exports_retention`]:go[`ExportsRetention`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/retention.go#test-and-deploy/workers/files-6]{meta='title="admin/retention.go"'}

An older link answers `410`, even if the file hasn't been deleted yet. :rust[The time must be at least one second. A month or a year is counted once, from the moment your application starts.]:go[The time must be more than zero.]

## Available methods

These methods go on the panel:

| Option | Rust | Go | Does |
|---|---|---|---|
| Private disk | `files_disk` | `FilesDisk` | Choose where the panel keeps its own files. |
| Public disk | `allow_public_files_disk` | `AllowPublicFilesDisk` | Skip the check that this disk is private. |
| Waiting uploads | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | Limit what each user has waiting to be saved. |
| Export files | `exports_retention` | `ExportsRetention` | Set how long export and import files are kept. |
| Drafts | `collaboration_draft_retention` | `CollaborationDraftRetention` | Set how long an unsaved draft is kept. |
| Activity log | `activity_log_retention` | `ActivityLogRetention` | Set how long the log keeps its entries. |
| Clean up | | `Prune` | Delete the panel's old files and records from code. |

These go on an export or an import, on the assistant and on a file field:

| Option | Rust | Go | Does |
|---|---|---|---|
| Its own disk | `file_disk` | `FileDisk` | Keep the files of one export or import elsewhere. |
| Conversations | `retention` | `Retention` | Set how long the assistant keeps a conversation. |
| Place | `disk`, `directory`, `visibility` | `Disk`, `Directory`, `Visibility` | Choose where a field's files go and who may open them. |
| Size and number | `max_size`, `max_files` | `MaxSize`, `MaxFiles` | Limit each file and the length of a list. |
| Previews | `without_previews` | `WithoutPreviews` | Show the names of the files alone. |

These commands belong to your scheduler:

| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `workflow:recover` | Pick up imports that a stopped server left behind. |
| `workflow:prune` | Delete finished runs. |
