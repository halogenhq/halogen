---
title: Workers and files
description: Run queue workers, resume interrupted imports, schedule cleanup and separate public uploads from private working files.
type: how-to
related:
  - test-and-deploy/deployment
  - test-and-deploy/doctor
  - forms/file-upload
  - resources/exports
  - actions/queued-actions
---

:::rust
Set `QUEUE_CONNECTION=database` and supervise `./halogen-shop queue:work` alongside the application. Restart workers with every release. Give them the web process's environment and access to its cache and disks. Leave room in `TMPDIR` for export assembly.
:::

:::go
Set `QUEUE_CONNECTION=database` and supervise `./shop queue:work`. Run `./shop queue:restart` after replacing the binary so workers finish their jobs and the supervisor starts the release. Share configuration, cache and storage with the server.
:::

## Run a queue worker

:::rust
Check delivery of account mail, broadcasts and discussion notifications. A `sync` queue runs jobs inside the request. For a [queued action](../actions/queued-actions.md), check both the batch and its completion notification. The job checks access again under the original panel and tenant. Revoking access can change the result after dispatch.
:::

:::go
Check account mail, broadcasts and discussion notifications through the configured connection. With `sync`, the request waits for the jobs. For a [queued action](../actions/queued-actions.md), inspect the batch and its completion notification. Workers check panel access, tenant membership and permission on each record again.
:::

## Give imports their tables

:::rust
Run `laravel halogen:install --imports` before building. Include Laravel's job batch tables from `laravel::queue::tables!()` and the notifications migration from `halogen:install --notifications`. Register the workflow tables.
:::

:::go
Run `laravel halogen:install --imports`. Add the printed entries to `All` in `database/migrations/migrations.go`. Include the job batch tables from `queue.CreateTables` and the notifications migration from `halogen:install --notifications`.
:::

::include[../../rust/examples/shop/database/migrations/2026_12_10_019001_create_workflow_tables.rs#test-and-deploy/workers/3]{meta='title="database/migrations/2026_12_10_019001_create_workflow_tables.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/workers/3]{meta='title="database/migrations/migrations.go"'}

:::rust
Migrate `imported_rows` on the importing model's connection. A receipt commits with its row. When a chunk runs again, the import skips rows with receipts.
:::

:::go
Run `laravel migrate` before enabling imports. Each row and its receipt commit together. The import ID and line number let a repeated chunk skip completed rows.
:::

::include[../../rust/examples/shop/database/migrations/2026_12_10_019002_create_imported_rows_table.rs#test-and-deploy/workers/4]{meta='title="database/migrations/2026_12_10_019002_create_imported_rows_table.rs"'}

::include[../../go/examples/shop/database/migrations/migrations.go#test-and-deploy/workers/4]{meta='title="database/migrations/migrations.go"'}

## Resume a stopped import

:::rust
Open **Import stopped** and choose **Try again** as the original user in the original panel and tenant. Keep the files until the retry finishes. Another import by that user into the same list blocks the retry.

Find a run by the generated import type with `workflow:list --name=app::admin::resources::customers::CustomerResourceImport`. Use `workflow:cancel` with its ID to stop further chunks. A running chunk can finish. Check the `import`, `rows` and `list` attributes to identify the run. Use the panel for retries so the run checks the files and competing imports.
:::

:::go
Use **Try again** on **Import stopped** in the originating panel and tenant. Only the initiating user can retry while the files remain. Wait for any other import by that user into the list to finish.

Find the run with `workflow:list --name halogen.import:models.User --attribute resource=customers`. Filter a relation manager by `relation`, or a specific list by `list`. Pass the ID to `workflow:cancel` to stop dispatching chunks. Use the panel for retries because `workflow:retry` skips the file and concurrency checks.
:::

## Scheduled pruning [#schedule-halogenprune]

:::rust
Run `schedule:run` every minute or supervise `schedule:work`. Schedule `halogen:prune` hourly, workflow recovery every five minutes and workflow cleanup daily. With several schedulers, use `on_one_runner()` and a shared cache.
:::

:::go
Run `schedule:run` every minute or supervise `schedule:work`. Each panel schedules hourly pruning. Add workflow recovery and cleanup to `laravel.Options.Schedule`. Use a shared cache for locks. Run `halogen:prune` to clean every panel manually.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/workers.rs#test-and-deploy/workers/6]{meta='title="src/console/mod.rs"'}

::include[../../go/examples/shop/bootstrap/schedule.go#test-and-deploy/workers/6]{meta='title="bootstrap/schedule.go"'}

:::rust
Unclaimed uploads expire after a day. `activity_log_retention` sets a cutoff for otherwise permanent entries. `collaboration_draft_retention` defaults to 30 days without edits and `Assistant::retention` to 90 days since the last message.
:::

:::go
Pruning removes day-old unclaimed uploads. Set `ActivityLogRetention` to expire entries. `CollaborationDraftRetention` defaults to 30 days since the last edit. The assistant's `Retention` defaults to 90 days after the last message.
:::

## Files

:::rust
Use `FileUpload::disk` and `directory` for the saved file. Limit the count with `max_files` and each file in KiB with `max_size`. `visibility` controls the URL. Keep public product images separate from pending uploads.
:::

:::go
Set `Disk` and `Directory` on `FileUpload` for published images. For S3, set `FILESYSTEM_DISK`, `AWS_BUCKET` and `AWS_DEFAULT_REGION` for the private disk. `Visibility` controls URL generation. Limit the count with `MaxFiles` and the size of each file in KiB with `MaxSize`.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-1]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/products.go#test-and-deploy/workers/files-1]{meta='title="admin/products.go"'}

### Keep the files disk private

:::rust
`files_disk` stages uploads and stores generated files unless the export or import specifies `file_disk`. Mount shared private storage for `local` or enable the `s3` feature and configure a private bucket. `allow_public_files_disk` bypasses the boot check and can expose these files.
:::

:::go
`FilesDisk` holds pending uploads, exports and failed import rows. Override a transfer with `FileDisk`. Mount a shared private volume for `local`, or configure `AWS_BUCKET` for `s3`. Check the bucket policy. `AllowPublicFilesDisk` bypasses the registration check and risks public downloads.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-3]{meta='title="admin/panel.go"'}

:::rust
Uploads are limited to 60 per user per minute (`429`). Use `max_pending_upload_bytes` for a per-user quota (`422`), uncapped by default. Check the framework's 16 MiB request limit and your proxy's limit too. Use `LimitUploads` for a larger request.
:::

:::go
A user gets 60 upload attempts per minute before `429`. The 16 MiB body limit rises to the largest configured size plus 1 MiB if needed. `MaxPendingUploadBytes` caps outstanding uploads per user (`422`). The default has no quota.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-5]{meta='title="admin/panel.go"'}

:::rust
`exports_retention` keeps export and import files for seven days by default. Choose at least one second. Months and years count from the moment the panel builds. An expired download returns `410` even before pruning removes the file.
:::

:::go
Set `ExportsRetention` to a positive `time.Duration` for export and import files. The default is seven days. Allow time for users to retry stopped imports. An expired download returns `410` even before pruning.
:::

::include[../../rust/examples/shop/docs/test-and-deploy/src/workers.rs#test-and-deploy/workers/files-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/workers/admin/panel.go#test-and-deploy/workers/files-6]{meta='title="admin/panel.go"'}
