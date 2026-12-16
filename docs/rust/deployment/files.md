---
title: Store uploads and generated files
description: Choose storage and upload limits for a deployed panel.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Define the application’s disks in [Laravel for Rust](https://laravel.com/rust/docs/0.x/filesystem). Keep working files private. Choose the final destination and visibility of each field’s files separately.

## Choose a disk for each kind of file

An upload waits on the panel's files disk until an authorized write claims its token. The field determines the final destination. In this `ProductResource`, the form accepts up to eight images under `products` on the public disk. The table displays the product name.

::include[../../../rust/examples/shop/docs/deployment/src/files.rs#deployment/files/1]{meta='title="src/admin/resources/products.rs"'}

| File | Disk | How the user reaches it |
|---|---|---|
| Saved field value | `FileUpload::disk` or the application default | Plain URLs on `public`, signed URLs elsewhere unless field visibility overrides the choice. |
| Pending upload | `Panel::files_disk` or the application default | The matching save, page submission or action claims the token. |
| Queued export or failed import rows | The operation's `file_disk` or the panel files disk | The panel checks the requesting user's access. |

Private preview links last 30 minutes. Field visibility controls URL generation. Configure bucket permissions separately and check record access on open and download links.

## Keep files off the server's own disk

Choose durable storage that all servers and workers can read. Replacing an instance can erase files on its local filesystem. For S3-compatible storage, enable the framework's `s3` feature and configure credentials for a private bucket.

```ini {title=".env"}
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-west-1
AWS_BUCKET=shop-private
```

Keep published catalog media on its own disk. Move existing files when you change the storage behind a disk.

## Keep the files disk private

`Panel::files_disk` overrides the application default. This alternative selects `local` explicitly. In a multi-server deployment, mount shared private storage there or use the private bucket above.

::include[../../../rust/examples/shop/docs/deployment/src/files.rs#deployment/files/3]{meta='title="src/admin/mod.rs"'}

Boot checks reject unknown disks and disks Halogen recognizes as public, including read-through disks backed by public storage. The checks also apply to export and import overrides. Selecting `public` for working files produces this error.

```text
the panel at `/admin` can't boot:
- the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

Verify S3 bucket policy separately. `allow_public_files_disk()` bypasses the privacy check. Anyone with a public URL can then fetch its file. [The doctor](doctor.md) flags the opt-out and tests write and delete access.

## Limit what users upload

Set field limits for individual files and a panel quota for uploads awaiting a save. This panel caps each user's pending data at 200 MiB.

::include[../../../rust/examples/shop/docs/deployment/src/files.rs#deployment/files/5]{meta='title="src/admin/mod.rs"'}

| Limit | Default | Setting or response |
|---|---|---|
| Individual file | Field rules | `FileUpload::max_size` |
| Request body | 16 MiB | Framework `LimitUploads` middleware |
| Rate | 60 files per user per minute | `429` above the limit |
| Pending bytes | No cap | `Panel::max_pending_upload_bytes` returns a `422` field error on excess. |

The upload route counts the upload and checks the user's access to the field before it reads the body, so a refused user sends no file. The panel's routes that take no file refuse a multipart body over 2 MiB, while the routes of `Panel::routes` and `Panel::authenticated_routes` keep the application's limit. The server checks content on upload and again when a write claims the destination-bound token. [Scheduled pruning](workers.md#schedule-halogenprune) removes unclaimed uploads older than a day.

## Keep export files for as long as you need

Exports and failed import rows remain available for seven days by default. Import `laravel::time::ToSpan` to set the retention to 30 days.

::include[../../../rust/examples/shop/docs/deployment/src/files.rs#deployment/files/6]{meta='title="src/admin/mod.rs"'}

Choose a fixed span of at least one second. Months and years have variable lengths and cause a panic. Expired downloads return `410` even before pruning removes the file.

Directories distinguish the user, panel URL and tenant. Moving the panel to another host or path leaves earlier links pointing at the wrong location and returns `404`.

## Troubleshooting

If a worker writes a file the server can't find, compare their disk settings and mounts. For an expired private preview, reload the page props to get a fresh URL. Local private files need a signed URL mount. Presigned bucket links go directly to storage.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
