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
./shop queue:work
```

A worker keeps running the version it started with, so restart it after each release. It finishes its current job first, and your process manager starts it again:

```sh
./shop queue:restart
```

A large Excel export is put together in the worker's temporary directory, which `TMPDIR` names. Make sure it has room. A CSV export doesn't use it.

To see your queues and failed jobs in the panel, and to retry a job there, use the [Operations plugin](https://halogenhq.dev/plugins/operations).

A job checks access again when it runs. If somebody loses their access after they start a [queued action](../actions/queued-actions.md), the job skips the records they may not change any more.

## Preparing for imports

An [import](../resources/importing.md) runs as a workflow, which can continue after a server stops. The installer writes the migrations it needs:

```sh
laravel halogen:install --imports
```

The workflow tables keep each run and its steps:

```rs title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"
laravel::workflow::tables!();
```

Another table notes every row that was written. If a step runs twice, the import skips the rows it already wrote:

```rs title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"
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

Keep this table in the same database as the records you import, so that a row and its note are saved together.

Imports also need the tables for job batches and [notifications](../panels/notifications.md). `laravel::queue::tables!()` creates the first, and `halogen:install --notifications` writes the second. Then run `laravel migrate`.

### Restarting a stopped import

If an import fails halfway, its owner gets a notification that says **Import stopped**. They may choose **Try again** there, and the import continues after the last row it wrote.

This works while the import's files still exist, which is [a week by default](#keeping-exports-longer). If the user has another import running into the same list, they must wait for it to finish.

You may also look for a run on the server and cancel it:

```sh
./shop workflow:list --name=app::admin::resources::customers::CustomerResourceImport
./shop workflow:cancel <id>
```

The name is the path of your resource in the code, with `Import` at the end. To tell two runs apart, look at the `import`, `rows` and `list` attributes of each. They hold its ID, its number of rows and the list it writes to.

The import finishes the step it is on and starts no other. A cancelled import can't continue, so your team has to upload the file again. Restart a failed one from the panel, since `workflow:retry` doesn't check that its files still exist.

## Running the scheduler

The scheduler deletes old files and picks up work that a stopped server left behind. Run it every minute with cron:

```sh
* * * * * cd /srv/shop && ./shop schedule:run
```

Then schedule three commands:

```rs title="src/console/mod.rs"
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("halogen:prune").hourly();
    schedule.command("workflow:recover").every_five_minutes();
    schedule.command("workflow:prune").daily();
}
```

If you would rather keep a process running than use cron, use `schedule:work`.

If several servers run the scheduler, add `on_one_runner()` to each task. This needs a cache they share.

### What the cleanup deletes

The `halogen:prune` command deletes what your panels don't need any more:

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

A [plugin may add its own rows](../plugins/build-a-plugin.md#deleting-old-rows), which your application may do too. For a table of yours, call `on_prune` on the panel.

Everything else stays until you delete it. [Personal Data](personal-data.md) lists what your panel holds about people and how to remove it.

You may also run the command yourself, which cleans up every panel.

## Choosing a disk for uploads

You may choose the disk and the directory of each [file field](../forms/file-upload.md). Shop keeps its product photos on a public disk, since every visitor of the store sees them:

```rs title="src/admin/resources/products.rs"
use halogen::form::{FileUpload, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            FileUpload::new(Product::images)
                .image()
                .disk("public")
                .directory("products")
                .max_files(8),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

Use a public disk only for files that anyone on the internet may see.

A few other settings of the field matter in production:

- The `max_size` method limits each file, in kilobytes of 1,024 bytes, and `max_files` limits how many a list may hold.
- The `visibility` method chooses between [public links and signed ones](../forms/file-upload.md#visibility), which work for at least 30 minutes.
- The `without_previews` method shows the names alone, so the form loads no file.

## Keeping private files private

The panel keeps its own files on one private disk. These are uploads that wait for a save, finished exports, the rows an import couldn't write and the [files that actions make](../actions/results-and-undo.md#kept-files).

By default, this is your default disk, which `FILESYSTEM_DISK` names. You may choose another using the `files_disk` method:

```rs title="src/admin/mod.rs"
.files_disk("local")
```

An [export](../resources/exporting.md#always-using-the-queue) or an [import](../resources/importing.md) may name yet another disk with its own `file_disk` method.

All your servers and workers must reach the same disk. With `local`, share a volume between them. To use an S3 bucket instead, leave out `files_disk` and make the bucket your default disk:

```ini
FILESYSTEM_DISK=s3
AWS_BUCKET=shop-private
AWS_DEFAULT_REGION=eu-central-1
```

A bucket also needs Laravel's `s3` feature.

The panel won't start if the disk is public. Halogen can't read a bucket's own policy, so check in S3 that the bucket is private.

If your panel keeps the files of actions, a local disk also needs a `mount`, which Laravel's own `local` disk has. The panel won't start without one, because nothing could open the links.

:::warning
You may skip this check using `allow_public_files_disk`. Anyone who has a file's address can then download your exports, your team's uploads and the files of your actions.
:::

## Limiting uploads

Each user may send 60 uploads a minute, and more get a `429` response.

By default, there is no limit on how much a user may have waiting to be saved. You may set one in bytes using `max_pending_upload_bytes`:

```rs title="src/admin/mod.rs"
.max_pending_upload_bytes(200 * 1024 * 1024)
```

An upload above this limit gets a `422` response, and the form shows the reason. The size of one file is set [on its field](../forms/file-upload.md).

Laravel itself stops a request above 16 MB. If your team uploads larger files, raise that limit with Laravel's `LimitUploads` middleware.

Your proxy may have a limit of its own, such as `client_max_body_size` in nginx.

## Keeping exports longer

Halogen keeps the files of an [export](../resources/exporting.md), an import or an [action](../actions/results-and-undo.md#kept-files) for a week. After that, nobody can download the file or [try a failed import again](#restarting-a-stopped-import). You may change this time using `exports_retention`:

```rs title="src/admin/mod.rs"
.exports_retention(30.days())
```

An older link answers `410`, even if the file hasn't been deleted yet. The time must be at least one second. A month or a year is counted once, from the moment your application starts.

## Available methods

These methods go on the panel:

| Option | Method | Does |
|---|---|---|
| Private disk | `files_disk` | Choose where the panel keeps its own files. |
| Public disk | `allow_public_files_disk` | Skip the check that this disk is private. |
| Waiting uploads | `max_pending_upload_bytes` | Limit what each user has waiting to be saved. |
| Export files | `exports_retention` | Set how long the files of exports, imports and actions are kept. |
| Drafts | `collaboration_draft_retention` | Set how long an unsaved draft is kept. |
| Activity log | `activity_log_retention` | Set how long the log keeps its entries. |

These go on an export or an import, on the assistant and on a file field:

| Option | Method | Does |
|---|---|---|
| Its own disk | `file_disk` | Keep the files of one export or import elsewhere. |
| Conversations | `retention` | Set how long the assistant keeps a conversation. |
| Place | `disk`, `directory`, `visibility` | Choose where a field's files go and who may open them. |
| Size and number | `max_size`, `max_files` | Limit each file and the length of a list. |
| Previews | `without_previews` | Show the names of the files alone. |

These commands belong to your scheduler:

| Command | Does |
|---|---|
| `halogen:prune` | Delete old files, drafts, conversations and tokens. |
| `workflow:recover` | Pick up imports that a stopped server left behind. |
| `workflow:prune` | Delete finished runs. |
