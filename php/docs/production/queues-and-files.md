# Queues & Files

Run the queue and the scheduler, and choose where uploads, exports and imports keep their files.

## Introduction

Some work is too slow for a web request, so Halogen gives it to your queue: imports, large exports, queued actions, emails and live updates. An export goes to the queue above 50,000 rows, and only if the panel has [database notifications](../panels/notifications.md).

In production, two processes run beside your web server: a queue worker and the scheduler. Give them the same environment, cache and disks as the web server.

## Running a queue worker

The `sync` connection runs each job inside the request that asked for it, so your team waits for it to finish. In production, choose a real queue:

```ini
QUEUE_CONNECTION=database
```

Then keep a worker running with your process manager:

```sh
php artisan queue:work
```

A worker keeps running the version it started with, so restart it after each release. It finishes its current job first, and your process manager starts it again:

```sh
php artisan queue:restart
```

A queued export is put together in the worker's temporary directory, which `sys_temp_dir` in your `php.ini` names. Make sure it has room.

To see your queues and failed jobs in the panel, and to retry a job there, use the [Operations plugin](https://halogenhq.dev/plugins/operations).

A job checks access again when it runs. If somebody loses their access after they start a [queued action](../actions/queued-actions.md), the job skips the records they may not change any more.

## Preparing for imports

An [import](../resources/importing.md) runs as a batch of jobs. Publish the migration it needs, then migrate:

```sh
php artisan vendor:publish --tag=halogen-migrations
php artisan migrate
```

The migration creates a table that notes every row that was written. If a job runs twice, the import skips the rows it already wrote.

Keep this table in the same database as the records you import, so that a row and its note are saved together.

Imports also need the tables for job batches and [notifications](../panels/notifications.md). A fresh Laravel application has the first. If yours lacks it, run `php artisan make:queue-batches-table`. For the second, run `php artisan make:notifications-table`. Then migrate again.

### Restarting a stopped import

If an import fails halfway, its owner gets a notification that says **Import stopped**. They may choose **Try again** there, and the import continues after the last row it wrote.

This works while the import's files still exist, which is [a week by default](#keeping-exports-longer). If the user has another import running into the same list, they must wait for it to finish.

To see why an import stopped, look at the failed jobs with `php artisan queue:failed`. Restart it from the panel, since `queue:retry` doesn't check that its files still exist.



## Running the scheduler

The scheduler deletes old files. Run it every minute with cron:

```sh
* * * * * cd /srv/shop && php artisan schedule:run
```

Then schedule two commands:

```php title="routes/console.php"
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->daily();
Schedule::command('queue:prune-batches')->daily();
```

If you would rather keep a process running than use cron, use `schedule:work`.

If several servers run the scheduler, add `onOneServer()` to each task. This needs a cache they share.

### What the cleanup deletes

The `halogen:prune` command deletes what your panels don't need any more:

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

A [plugin may add its own rows](../plugins/build-a-plugin.md#deleting-old-rows), which your application may do too. For a table of yours, call `onPrune` on the panel.

Everything else stays until you delete it. [Personal Data](personal-data.md) lists what your panel holds about people and how to remove it.

You may also run the command yourself, which cleans up every panel.

## Choosing a disk for uploads

You may choose the disk and the directory of each [file field](../forms/file-upload.md). Shop keeps its product photos on a public disk, since every visitor of the store sees them:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;

FileUpload::make($product->images)->image()->disk('public')->directory('products')->maxFiles(8),
```

Use a public disk only for files that anyone on the internet may see.

A few other settings of the field matter in production:

- The `maxSize` method limits each file, in kilobytes of 1,024 bytes, and `maxFiles` limits how many a list may hold.
- The `visibility` method chooses between [public links and signed ones](../forms/file-upload.md#visibility), which work for at least 30 minutes.
- The `withoutPreviews` method shows the names alone, so the form loads no file.

## Keeping private files private

The panel keeps its own files on one private disk. These are uploads that wait for a save, finished exports, the rows an import couldn't write and the [files that actions make](../actions/results-and-undo.md#kept-files).

By default, this is your default disk, which `FILESYSTEM_DISK` names. You may choose another using the `filesDisk` method:

```php title="app/Providers/AdminPanelProvider.php"
->filesDisk('local');
```

An [export](../resources/exporting.md#always-using-the-queue) or an [import](../resources/importing.md) may name yet another disk with its own `fileDisk` method.

All your servers and workers must reach the same disk. With `local`, share a volume between them. To use an S3 bucket instead, leave out `filesDisk` and make the bucket your default disk:

```ini
FILESYSTEM_DISK=s3
AWS_BUCKET=shop-private
AWS_DEFAULT_REGION=eu-central-1
```

A bucket also needs a package, which you add with `composer require league/flysystem-aws-s3-v3`.

If the disk is public, `php artisan optimize` fails, and the panel refuses to write its files there. Halogen can't read a bucket's own policy, so check in S3 that the bucket is private.

:::warning
You may skip this check using `allowPublicFilesDisk`. Anyone who has a file's address can then download your exports, your team's uploads and the files of your actions.
:::

## Limiting uploads

Each user may send 60 uploads a minute, and more get a `429` response.

By default, there is no limit on how much a user may have waiting to be saved. You may set one in bytes using `maxPendingUploadBytes`. An upload above it gets a `422` response, and the form shows the reason.

The size of one file is set [on its field](../forms/file-upload.md).

PHP itself stops a file above `upload_max_filesize` and a request above `post_max_size`, both in your `php.ini`. Their defaults are 2 MB and 8 MB. If your team uploads larger files, raise both, and keep the second above the first.

Your proxy may have a limit of its own, such as `client_max_body_size` in nginx.

## Keeping exports longer

Halogen keeps the files of an [export](../resources/exporting.md), an import or an [action](../actions/results-and-undo.md#kept-files) for a week. After that, nobody can download the file or [try a failed import again](#restarting-a-stopped-import). You may change this time using `exportsRetention`:

```php title="app/Providers/AdminPanelProvider.php"
->exportsRetention(30);
```

An older link answers `410`, even if the file hasn't been deleted yet. The time is a number of days, and at least one.

## Available methods

These methods go on the panel:

| Option | Method | Does |
|---|---|---|
| Private disk | `filesDisk` | Choose where the panel keeps its own files. |
| Public disk | `allowPublicFilesDisk` | Skip the check that this disk is private. |
| Waiting uploads | `maxPendingUploadBytes` | Limit what each user has waiting to be saved. |
| Export files | `exportsRetention` | Set how long the files of exports, imports and actions are kept. |
| Drafts | `collaborationDraftRetention` | Set how long an unsaved draft is kept. |
| Activity log | `activityLogRetention` | Set how long the log keeps its entries. |

These go on an export or an import, on the assistant and on a file field:

| Option | Method | Does |
|---|---|---|
| Its own disk | `fileDisk` | Keep the files of one export or import elsewhere. |
| Conversations | `retention` | Set how long the assistant keeps a conversation. |
| Place | `disk`, `directory`, `visibility` | Choose where a field's files go and who may open them. |
| Size and number | `maxSize`, `maxFiles` | Limit each file and the length of a list. |
| Previews | `withoutPreviews` | Show the names of the files alone. |

These commands belong to your scheduler:

| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `queue:prune-batches` | Delete the records of finished batches. |
