---
title: Queues & Files
description: Run the queue and the scheduler, and choose where uploads, exports and imports keep their files.
---

## Introduction

Some work is too slow for a web request, so Halogen gives it to your queue: imports, large exports, queued actions, emails and live updates. An export goes to the queue above 50,000 rows, and only if the panel has [database notifications](../panels/notifications.md).

In production, two processes run beside your web server: a queue worker and the scheduler. Give them the same environment, cache and disks as the web server.

## Running a queue worker

The `sync` connection runs each job inside the request that asked for it, so your team waits for it to finish. In production, choose a real queue:

```ini
QUEUE_CONNECTION=database
```

Then keep a worker running with your process manager:

:::rust
```sh
./shop queue:work
```
:::

:::go
```sh
./shop queue:work
```
:::

:::php
```sh
php artisan queue:work
```
:::

A worker keeps running the version it started with, so restart it after each release. It finishes its current job first, and your process manager starts it again:

:::rust
```sh
./shop queue:restart
```
:::

:::go
```sh
./shop queue:restart
```
:::

:::php
```sh
php artisan queue:restart
```
:::

:rust[A large Excel export is put together in the worker's temporary directory, which `TMPDIR` names. Make sure it has room. A CSV export doesn't use it.]:go[A large Excel export is put together in the worker's temporary directory, which `TMPDIR` names. Make sure it has room. A CSV export doesn't use it.]:php[A queued export is put together in the worker's temporary directory, which `sys_temp_dir` in your `php.ini` names. Make sure it has room.]

To see your queues and failed jobs in the panel, and to retry a job there, use the [Operations plugin](https://halogenhq.dev/plugins/operations).

A job checks access again when it runs. If somebody loses their access after they start a [queued action](../actions/queued-actions.md), the job skips the records they may not change any more.

## Preparing for imports

An [import](../resources/importing.md) runs as :rust[a workflow, which can continue after a server stops. The installer writes the migrations it needs]:go[a workflow, which can continue after a server stops. The installer writes the migrations it needs]:php[a batch of jobs. Publish the migration it needs, then migrate]:

:::rust
```sh
laravel halogen:install --imports
```
:::

:::go
```sh
laravel halogen:install --imports
```
:::

:::php
```sh
php artisan vendor:publish --tag=halogen-migrations
php artisan migrate
```
:::

:::rust
The workflow tables keep each run and its steps:
:::

:::go
The installer lists the migrations in `database/migrations/migrations.go`. The workflow tables keep each run and its steps:
:::

::include[../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#test-and-deploy/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/migrations/migrations.go#test-and-deploy/workers/3]{meta='title="database/migrations/migrations.go"'}

:rust[Another table notes every row that was written. If a step runs twice, the import skips the rows it already wrote:]:go[Another table notes every row that was written. If a step runs twice, the import skips the rows it already wrote:]:php[The migration creates a table that notes every row that was written. If a job runs twice, the import skips the rows it already wrote.]

::include[../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#test-and-deploy/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/workers/4]{meta='title="database/migrations/migrations.go"'}

Keep this table in the same database as the records you import, so that a row and its note are saved together.

Imports also need the tables for job batches and [notifications](../panels/notifications.md). :rust[`laravel::queue::tables!()` creates the first, and `halogen:install --notifications` writes the second. Then run `laravel migrate`.]:go[`queue.CreateTables` creates the first, and `halogen:install --notifications` writes the second. Then run `laravel migrate`.]:php[A fresh Laravel application has the first. If yours lacks it, run `php artisan make:queue-batches-table`. For the second, run `php artisan make:notifications-table`. Then migrate again.]

### Restarting a stopped import

If an import fails halfway, its owner gets a notification that says **Import stopped**. They may choose **Try again** there, and the import continues after the last row it wrote.

This works while the import's files still exist, which is [a week by default](#keeping-exports-longer). If the user has another import running into the same list, they must wait for it to finish.

:rust[You may also look for a run on the server and cancel it:]:go[You may also look for a run on the server and cancel it:]:php[To see why an import stopped, look at the failed jobs with `php artisan queue:failed`. Restart it from the panel, since `queue:retry` doesn't check that its files still exist.]

:::rust
```sh
./shop workflow:list --name=app::admin::resources::customers::CustomerResourceImport
./shop workflow:cancel <id>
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

:rust[The import finishes the step it is on and starts no other. A cancelled import can't continue, so your team has to upload the file again. Restart a failed one from the panel, since `workflow:retry` doesn't check that its files still exist.]:go[The import finishes the step it is on and starts no other. A cancelled import can't continue, so your team has to upload the file again. Restart a failed one from the panel, since `workflow:retry` doesn't check that its files still exist.]

## Running the scheduler

The scheduler deletes old files:rust[ and picks up work that a stopped server left behind]:go[ and picks up work that a stopped server left behind]. Run it every minute with cron:

:::rust
```sh
* * * * * cd /srv/shop && ./shop schedule:run
```

Your panels put their own cleanup on the schedule, every hour. If you use imports, schedule two more commands:
:::

:::go
```sh
* * * * * cd /srv/shop && ./shop schedule:run
```

Your panels put their own cleanup on the schedule, every hour. If you use imports, schedule two more commands and pass this function to `Schedule` in your `laravel.Options`:
:::

:::php
```sh
* * * * * cd /srv/shop && php artisan schedule:run
```

Your panels put their own cleanup on the schedule, every hour. If you use imports, exports or queued actions, schedule one more command, which deletes the records of finished batches:
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/workers.rs#test-and-deploy/workers/6]{meta='title="src/console/mod.rs"'}

::include[../../go/examples/shop/bootstrap/schedule.go#test-and-deploy/workers/6]{meta='title="bootstrap/schedule.go"'}

::include[../../php/examples/shop/docs/routes/commands.php#test-and-deploy/workers/6]{meta='title="routes/console.php"'}

If you would rather keep a process running than use cron, use `schedule:work`.

:::rust
If several servers run the scheduler, give them a cache they share. Only one of them then cleans up. Add `on_one_runner()` to your own tasks too.
:::

:::go
If several servers run the scheduler, give them a cache they share. Only one of them then cleans up at a time.
:::

:::php
If several servers run the scheduler, give them a cache they share. Only one of them then cleans up. Add `onOneServer()` to your own tasks too.

To clean up at another time, such as once a night, schedule `halogen:prune` yourself. The panels then leave it to your schedule.
:::

### What the cleanup deletes [#schedule-halogenprune]

The `halogen:prune` command deletes what your panels don't need any more:

:::rust
| Deletes | After |
|---|---|
| Uploads that no saved form uses | A day. |
| Export and import files, and the files of actions | A week, or the time you [choose below](#keeping-exports-longer). |
| Drafts from [editing together](../panels/collaboration.md#deleting-old-drafts) | 30 days without an edit, or the time in `collaboration_draft_retention`. |
| Conversations with the [assistant](../ai-and-api/assistant.md#limiting-use-and-cost) | 90 days without a message, or the time in the assistant's `retention`. |
| Entries of the [activity log](../resources/activity-log.md#deleting-old-entries) | Only the time you set with `activity_log_retention`. |
| Expired and revoked [access tokens](../ai-and-api/access-tokens.md) | A day after they stop working. |
| Codes and tokens of apps that [log in with OAuth](../ai-and-api/oauth.md) | A day after they expire or are revoked. |
| Discussions | When their record doesn't exist any more. |
:::

:::go
| Deletes | After |
|---|---|
| Uploads that no saved form uses | A day. |
| Export and import files, and the files of actions | A week, or the time you [choose below](#keeping-exports-longer). |
| Drafts from [editing together](../panels/collaboration.md#deleting-old-drafts) | 30 days without an edit, or the time in `CollaborationDraftRetention`. |
| Conversations with the [assistant](../ai-and-api/assistant.md#limiting-use-and-cost) | 90 days without a message, or the time in the assistant's `Retention`. |
| Entries of the [activity log](../resources/activity-log.md#deleting-old-entries) | Only the time you set with `ActivityLogRetention`. |
| Expired and revoked [access tokens](../ai-and-api/access-tokens.md) | A day after they stop working. |
| Codes and tokens of apps that [log in with OAuth](../ai-and-api/oauth.md) | A day after they expire or are revoked. |
| Discussions | When their record doesn't exist any more. |
:::

:::php
| Deletes | After |
|---|---|
| Uploads that no saved form uses | A day. |
| Export and import files, and the files of actions | A week, or the time you [choose below](#keeping-exports-longer). |
| Drafts from [editing together](../panels/collaboration.md#deleting-old-drafts) | 30 days without an edit, or the time in `collaborationDraftRetention`. |
| Conversations with the [assistant](../ai-and-api/assistant.md#limiting-use-and-cost) | 90 days without a message, or the time in the assistant's `retention`. |
| Entries of the [activity log](../resources/activity-log.md#deleting-old-entries) | Only the time you set with `activityLogRetention`. |
| Expired [access tokens](../ai-and-api/access-tokens.md) | A day after they expire. A revoked one is deleted at once. |
| Codes and tokens of apps that [log in with OAuth](../ai-and-api/oauth.md) | A day after they expire or are revoked. |
| Discussions | When their record doesn't exist any more. |
:::

A [plugin may add its own rows](../plugins/build-a-plugin.md#deleting-old-rows), which your application may do too. For a table of yours, call :rust[`on_prune`]:go[`OnPrune`]:php[`onPrune`] on the panel.

Everything else stays until you delete it. [Personal Data](personal-data.md) lists what your panel holds about people and how to remove it.

You may also run the command yourself, which cleans up every panel.:go[ To clean up one panel from your own code, call its `Prune` method.]

## Choosing a disk for uploads

You may choose the disk and the directory of each [file field](../forms/file-upload.md). Shop keeps its product photos on a public disk, since every visitor of the store sees them:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/products.go#test-and-deploy/workers/files-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/file-upload.php#test-and-deploy/workers/files-1]{meta='title="app/Admin/ProductResource.php"'}

Use a public disk only for files that anyone on the internet may see.

A few other settings of the field matter in production:

- The :rust[`max_size`]:go[`MaxSize`]:php[`maxSize`] method limits each file, in kilobytes of 1,024 bytes, and :rust[`max_files`]:go[`MaxFiles`]:php[`maxFiles`] limits how many a list may hold.
- The :rust[`visibility`]:go[`Visibility`]:php[`visibility`] method chooses between [public links and signed ones](../forms/file-upload.md#visibility), which work for at least 30 minutes.
- The :rust[`without_previews`]:go[`WithoutPreviews`]:php[`withoutPreviews`] method shows the names alone, so the form loads no file.

## Keeping private files private [#files]

The panel keeps its own files on one private disk. These are uploads that wait for a save, finished exports, the rows an import couldn't write and the [files that actions make](../actions/results-and-undo.md#kept-files).

By default, this is your default disk, which `FILESYSTEM_DISK` names. You may choose another using the :rust[`files_disk`]:go[`FilesDisk`]:php[`filesDisk`] method:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Production/PrivateFiles/AdminPanelProvider.php#test-and-deploy/workers/files-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

An [export](../resources/exporting.md#always-using-the-queue) or an [import](../resources/importing.md) may name yet another disk with its own :rust[`file_disk`]:go[`FileDisk`]:php[`fileDisk`] method.

All your servers and workers must reach the same disk. With `local`, share a volume between them. To use an S3 bucket instead, leave out :rust[`files_disk`]:go[`FilesDisk`]:php[`filesDisk`] and make the bucket your default disk:

```ini
FILESYSTEM_DISK=s3
AWS_BUCKET=shop-private
AWS_DEFAULT_REGION=eu-central-1
```

:::rust
A bucket also needs Laravel's `s3` feature.
:::

:::php
A bucket also needs a package, which you add with `composer require league/flysystem-aws-s3-v3`.
:::

:rust[The panel won't start if the disk is public.]:go[The panel won't start if the disk is public.]:php[If the disk is public, `php artisan optimize` fails, and the panel refuses to write its files there.] Halogen can't read a bucket's own policy, so check in S3 that the bucket is private.

:::rust
If your panel keeps the files of actions, a local disk also needs a `mount`, which Laravel's own `local` disk has. The panel won't start without one, because nothing could open the links.
:::

:::go
If your panel keeps the files of actions, a local disk also needs a `Mount`, which Laravel's own `local` disk has. The panel won't start without one, because nothing could open the links.
:::

::::rust
:::warning
You may skip this check using `allow_public_files_disk`. Anyone who has a file's address can then download your exports, your team's uploads and the files of your actions.
:::
::::

::::go
:::warning
You may skip this check using `AllowPublicFilesDisk`. Anyone who has a file's address can then download your exports, your team's uploads and the files of your actions.
:::
::::

::::php
:::warning
You may skip this check using `allowPublicFilesDisk`. Anyone who has a file's address can then download your exports, your team's uploads and the files of your actions.
:::
::::

## Limiting uploads

Each user may send 60 uploads a minute, and more get a `429` response.

By default, there is no limit on how much a user may have waiting to be saved. You may set one in bytes using :rust[`max_pending_upload_bytes`]:go[`MaxPendingUploadBytes`]:php[`maxPendingUploadBytes`]:rust[:]:go[:]:php[. An upload above it gets a `422` response, and the form shows the reason.]

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-5]{meta='title="admin/panel.go"'}

:rust[An upload above this limit gets a `422` response, and the form shows the reason. The size of one file is set [on its field](../forms/file-upload.md).]:go[An upload above this limit gets a `422` response, and the form shows the reason. The size of one file is set [on its field](../forms/file-upload.md).]:php[The size of one file is set [on its field](../forms/file-upload.md).]

:::rust
Laravel itself stops an upload above 16 MB. If a field has a larger `max_size`, Halogen raises that limit for the panel's uploads. It allows the largest `max_size` and 1 MB more, for the rest of the request.

The raised limit also replaces one that you set for the whole application with Laravel's `LimitUploads` middleware. A field without a `max_size` shares it, so set a `max_size` on each field that takes larger files.
:::

:::go
Laravel itself stops an upload above 16 MB. If a field has a larger `MaxSize`, Halogen raises that limit for its uploads. It allows the field's size and 1 MB more, for the rest of the request.
:::

:::php
PHP itself stops a file above `upload_max_filesize` and a request above `post_max_size`, both in your `php.ini`. Their defaults are 2 MB and 8 MB. If your team uploads larger files, raise both, and keep the second above the first.
:::

Your proxy may have a limit of its own, such as `client_max_body_size` in nginx.

## Keeping exports longer

Halogen keeps the files of an [export](../resources/exporting.md), an import or an [action](../actions/results-and-undo.md#kept-files) for a week. After that, nobody can download the file or [try a failed import again](#restarting-a-stopped-import). You may change this time using :rust[`exports_retention`]:go[`ExportsRetention`]:php[`exportsRetention`]:

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/retention.go#test-and-deploy/workers/files-6]{meta='title="admin/retention.go"'}

::include[../../php/examples/shop/docs/app/Production/KeptFiles/AdminPanelProvider.php#test-and-deploy/workers/files-6]{meta='title="app/Providers/AdminPanelProvider.php"'}

An older link answers `410`, even if the file hasn't been deleted yet. :rust[The time must be at least one second. A month or a year is counted once, from the moment your application starts.]:go[The time must be more than zero.]:php[The time is a number of days, and at least one.]

## Available methods

These methods go on the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Private disk | `files_disk` | `FilesDisk` | `filesDisk` | Choose where the panel keeps its own files. |
| Public disk | `allow_public_files_disk` | `AllowPublicFilesDisk` | `allowPublicFilesDisk` | Skip the check that this disk is private. |
| Waiting uploads | `max_pending_upload_bytes` | `MaxPendingUploadBytes` | `maxPendingUploadBytes` | Limit what each user has waiting to be saved. |
| Export files | `exports_retention` | `ExportsRetention` | `exportsRetention` | Set how long the files of exports, imports and actions are kept. |
| Drafts | `collaboration_draft_retention` | `CollaborationDraftRetention` | `collaborationDraftRetention` | Set how long an unsaved draft is kept. |
| Activity log | `activity_log_retention` | `ActivityLogRetention` | `activityLogRetention` | Set how long the log keeps its entries. |
| Clean up | | `Prune` | | Delete the panel's old files and records from code. |

These go on an export or an import, on the assistant and on a file field:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Its own disk | `file_disk` | `FileDisk` | `fileDisk` | Keep the files of one export or import elsewhere. |
| Conversations | `retention` | `Retention` | `retention` | Set how long the assistant keeps a conversation. |
| Place | `disk`, `directory`, `visibility` | `Disk`, `Directory`, `Visibility` | `disk`, `directory`, `visibility` | Choose where a field's files go and who may open them. |
| Size and number | `max_size`, `max_files` | `MaxSize`, `MaxFiles` | `maxSize`, `maxFiles` | Limit each file and the length of a list. |
| Previews | `without_previews` | `WithoutPreviews` | `withoutPreviews` | Show the names of the files alone. |

These commands belong to your scheduler:

:::rust
| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `workflow:recover` | Pick up imports that a stopped server left behind. |
| `workflow:prune` | Delete finished runs. |
:::

:::go
| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `workflow:recover` | Pick up imports that a stopped server left behind. |
| `workflow:prune` | Delete finished runs. |
:::

:::php
| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `queue:prune-batches` | Delete the records of finished batches. |
:::
