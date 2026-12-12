---
title: Store uploads and generated files
description: Choose where Shop keeps product images, pending uploads and generated files, then set quotas and retention.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Shop publishes product photos and keeps pending files and customer exports private. Configure the disks in [Laravel for Go](https://laravel.com/go/docs/0.x/filesystem) before naming them on the panel.

## Choose a disk for each kind of file

Use the field's `Disk` for the saved file. Shop stores up to eight product photos in the `products` directory of its public disk. Register Categories with Products so the category field can load its choices.

::include[../../../go/examples/shop/docs/deployment/files/admin/products.go#deployment/files/1]{meta='title="admin/products.go"'}

| File | Where it goes | Who can retrieve it |
|---|---|---|
| Retained upload | The field's `Disk` or the application default | A public URL or a temporary URL, depending on visibility |
| Upload awaiting a save or action | The panel's `FilesDisk` or the application default | The matching submission claims it with an encrypted token |
| Queued export or failed import rows | The exporter's or importer's `FileDisk`, falling back to the panel's files disk | The user who started the operation, subject to authorization |

A field on the disk named `public` uses public URLs by default. Other fields use temporary URLs valid for 30 minutes. `Visibility` changes URL generation. The storage service still decides whether the object itself is public.

## Keep files off the server's own disk

Use durable storage that the web application and its workers share. A worker can finish an export on a different machine from the one that serves the download. Replacing a server during deployment must leave the file available.

For S3-compatible storage, configure a private bucket and give the application and workers access to it. Laravel for Go adds the `s3` disk when you set `AWS_BUCKET`. For example, with credentials supplied by the runtime role, the disk settings can be

```ini {title=".env"}
FILESYSTEM_DISK=s3
AWS_DEFAULT_REGION=eu-west-1
AWS_BUCKET=shop-private
```

Configure a separate public disk for published images.

## Keep the files disk private

With a shared private volume mounted at Laravel's local storage directory, choose `local` explicitly. For the bucket above choose `s3` instead.

::include[../../../go/examples/shop/docs/deployment/files/admin/panel.go#deployment/files/3]{meta='title="admin/panel.go"'}

Registration checks the panel disk and the import and export overrides. It rejects unknown disks, identifiable public disks and read-through disks backed by public storage. For example, choosing `public` for staging produces this error.

```text
halogen: the admin panel: the panel's files disk is public, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as local, or allow it with AllowPublicFilesDisk
```

Check the bucket policy separately. `AllowPublicFilesDisk` opts out of the public disk check. Anyone who obtains a public URL could then retrieve the file outside the panel. `halogen:doctor` reports this setting and tests writing and deleting a file.

## Limit what users upload

Set `MaxSize` in KiB on each [FileUpload](../forms/file-upload.md). Halogen checks the destination and field rules at upload and checks the file again when the operation claims its token. Unclaimed uploads expire after a day.

To cap the space one user can occupy while files wait, call this helper on the panel before registering it.

::include[../../../go/examples/shop/docs/deployment/files/admin/panel.go#deployment/files/5]{meta='title="admin/panel.go"'}

| Limit | Behavior |
|---|---|
| Request body | The default is 16 MiB. Halogen raises the upload route's limit when the largest configured file plus 1 MiB exceeds it. |
| Upload attempts | After 60 per user per minute, the route returns 429. |
| Pending bytes | Uncapped by default. Exceeding the example's 200 MiB returns a 422 error on `file`. |

## Keep export files for as long as you need

`ExportsRetention` applies to queued exports and imports, including failed rows. The default is seven days. Pass a positive `time.Duration`. Call `KeepReports` before registration for a thirty-day window.

::include[../../../go/examples/shop/docs/deployment/files/admin/panel.go#deployment/files/6]{meta='title="admin/panel.go"'}

An expired download returns 410 even before pruning removes the file. The panel schedules hourly cleanup with the application's scheduler. Run `halogen:prune` for immediate cleanup. Storage paths distinguish the owner, panel ID, tenant and resource, so changing the panel ID can leave older files outside the lookup.

## Troubleshooting

For a missing export, check that the worker and web application use the same disk, panel ID and storage credentials. For an expired preview, reload the record to obtain a fresh URL. A custom local disk needs a `Mount` for temporary links. A bucket can serve signed requests directly.

## See also

- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
- How-to: [Configure Content Security Policy](csp.md)
- Testing: [Test forms](../testing/forms.md)
