---
title: Store uploads and files
description: Choose the disks for a panel's uploads, stored files and exports, keep its own files private, and bound uploads and export retention.
type: how-to
related:
  - forms/file-upload
  - resources/exports
  - resources/imports
  - deployment/workers
  - concepts/security
prerequisites:
  - concepts/writes
---

Store panel files on disks that your web servers and workers can share, with separate access rules for published files and private working files.

Before you start: configure disks using the framework's [file storage guide](https://laravel.com/rust/docs/0.x/filesystem).

## Choose a disk for each kind of file

Configure field storage on the field, and private working storage on the panel:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{FileUpload, Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl ProductResource {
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
        table.columns((TextColumn::new(Product::name),))
    }
}
# fn main() {}
```

This product form stores its images under `products` on the `public` disk. The upload reaches the panel's files disk first; the authorized save copies it to the field's destination.

| File kind | Disk selection | Access |
|---|---|---|
| Files retained by a field | `FileUpload::disk(..)`, otherwise the application default | `public` uses plain URLs; other disks use signed URLs unless field visibility overrides that choice. |
| Uploads awaiting a save, page submission or action | `Panel::files_disk(..)`, otherwise the application default | An authorized operation takes the matching upload token. |
| Queued exports and failed import rows | The action's `file_disk(..)`, otherwise the panel's files disk | The requesting user downloads through the panel's authorization checks. |

[`FileUpload`](../forms/file-upload.md) previews private files through signed URLs valid for 30 minutes. Open and download links require permission to view the record. `visibility(FileVisibility::Public)` chooses plain URLs; `FileVisibility::Private` chooses signed URLs. Visibility controls URL generation, so configure disk permissions separately.

## Keep files off the server's own disk

Every server and worker needs access to the same durable storage. A local directory on a disposable server disappears with that server and isn't shared with other workers.

On Laravel Cloud, attach a private bucket as the default disk and a public bucket named `public`. Cloud registers buckets by name, so the field configuration above stores public images separately from the panel's private files.

For S3-compatible storage, enable laravel-rust's `s3` feature and configure a private default bucket:

```ini {title=".env"}
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-west-1
AWS_BUCKET=shop-private
```

Register a separate public disk in `src/config/filesystems.rs` when your application publishes images. The framework's [S3 configuration](https://laravel.com/rust/docs/0.x/filesystem#s3-compatible-disks) covers endpoints and disk definitions.

## Keep the files disk private

Use `Panel::files_disk` to select private working storage explicitly:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .files_disk("local")
}
# fn main() {}
```

The example selects `local`; use a shared private disk for a deployment with several servers or disposable storage. Without this method, the application default supplies the disk.

The boot check rejects an unknown disk or one it can identify as public. That includes `public`, local disks marked `public()`, Cloud buckets with public URLs and read-through disks backed by public storage:

```text
the panel at `/admin` can't boot:
- the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

The check also covers each `ExportAction::file_disk` and `ImportAction::file_disk`. It can't inspect an S3 bucket's policy, so verify that policy yourself.

`Panel::allow_public_files_disk()` bypasses the privacy check. Anyone who obtains a public URL can then read the file; an unguessable name doesn't enforce authorization. The doctor reports the opt-out and probes the panel's files disk by writing and deleting a file.

## Limit what users upload

Cap the bytes a user can leave pending on the files disk:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .max_pending_upload_bytes(200 * 1024 * 1024)
}
# fn main() {}
```

| Limit | Default | Configuration or response |
|---|---|---|
| File size | The field's rules | `FileUpload::max_size_kb(..)` |
| Upload request body | 16 MiB | Framework `LimitUploads` middleware |
| Upload rate | 60 files per user per minute | Further requests receive `429`. |
| Pending upload bytes | Uncapped | `Panel::max_pending_upload_bytes(..)`; exceeding it produces a `422` file error. |

The server validates file content against the field's rules on upload and again when the operation takes it. Tokens bind uploads to their permitted destination, as [Security](../concepts/security.md#what-comes-in) explains. Pruning removes uploads left unclaimed for a day.

## Keep export files for as long as you need

Set the retention for queued export files and failed import rows:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::time::ToSpan;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .exports_retention(30.days())
}
# fn main() {}
```

The default is seven days. Once retention expires, downloads answer `410` with an expired-file page even if the file still exists. [Scheduled pruning](workers.md#schedule-halogenprune) deletes the stored files.

Use positive spans measured in days or smaller units. Months, years and nonpositive spans panic during panel construction. File directories identify the requesting user, panel URL and tenant. Moving the panel to another host or path makes earlier download links answer `404`.

## Troubleshooting

### Images disappear after a deploy

Check whether the deployment replaced local storage. Move the files to durable shared storage and copy existing files across. A read-through disk can serve the source while you migrate it.

### An image preview shows a broken image

A private preview's signed URL expires after 30 minutes; refresh the page props to obtain another. For local disks, configure a mount in `src/config/filesystems.rs` so the framework can serve signed URLs. Bucket presigned URLs go directly to storage.

## See also

- How-to: [Export records](../resources/exports.md)
- How-to: [Run queue workers, the scheduler and pruning](workers.md)
- Concept: [Security](../concepts/security.md)
