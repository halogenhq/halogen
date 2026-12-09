---
title: Store uploads and files
description: Choose the disks for a panel's uploads, stored files and exports, keep its own files private, and bound uploads and export retention.
type: how-to
related:
  - forms/file-upload
  - resources/exports
  - resources/imports
  - production/workers
  - production/security
prerequisites:
  - core-concepts/writes
---

Keep a panel's files where every server reaches them: the files your fields store, and the panel's own files, which are uploads waiting for a save and the files of exports and imports.

Before you start: the application's disks are configured as the framework's [file storage guide](https://laravel.com/rust/docs/0.x/filesystem.md) describes.

## Choose a disk for each kind of file

The panel’s files disk and a field’s storage disk serve different purposes:

| Files | Disk | Who reaches them |
|---|---|---|
| What a field stores, such as a product's images | The field's `disk(..)`, or else the default disk | Public URLs with `.disk("public")`; otherwise signed URLs lasting 30 minutes, unless `visibility(..)` overrides this |
| Uploads that wait for the save, the action's run or the page's submit that takes them | The panel's files disk: `Panel::files_disk(..)`, or else the default disk | The authorized save or action that takes the upload token |
| The files of queued exports, and the rows that imports failed on | The export's or import's `file_disk(..)`, or else the panel's files disk | Only the user who asked for them, through the panel's own download |

A [`FileUpload`](../forms/file-upload.md) sends each file to the panel ahead of the form, and the panel keeps it on its files disk. The save that takes it copies it to the field's own disk. From then on, the stored file lives on the disk your field names. Shop's product images go to the `public` disk, so the storefront shows them at plain URLs:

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

By default, a field without `.disk("public")` previews files through signed URLs. Its download and open links require permission to view the record. `visibility(FileVisibility::Public)` selects plain URLs instead; `FileVisibility::Private` selects signed URLs. This setting controls URL generation, so configure the storage disk’s access separately.

## Keep files off the server's own disk

A local `storage/` directory belongs to one server, and many hosts erase it on every deploy. In production, put every disk the panel uses on shared storage:

- **On Laravel Cloud**, attach a private bucket as the environment's default disk and a public bucket named `public`. Cloud registers each bucket under its name and replaces the built-in disk, so Shop's code stays as it is: the product images land in the public bucket, and the panel's own files in the private default.
- **On S3 or an S3-compatible store**, enable laravel-rust's `s3` feature and set the `AWS_*` variables, as the framework's [S3 section](https://laravel.com/rust/docs/0.x/filesystem.md#s3-compatible-disks) shows. Make the private bucket the default disk, and register a public bucket as `public` in `src/config/filesystems.rs`.

```ini {title=".env"}
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-west-1
AWS_BUCKET=shop-private
```

## Keep the files disk private

The panel hands out its own files only through its authorized downloads, so it refuses to boot when the disk that holds them is public: the `public` disk, a local disk marked `public()`, a Laravel Cloud bucket with a public URL, or a read-through disk over any of them.

```text
the panel at `/admin` can't boot:
- the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

Name a private disk for them, or the default disk stays in charge:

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

A disk the `filesystems` configuration doesn't have fails the boot the same way. An export or an import that keeps its files elsewhere names its own disk with `ExportAction::file_disk(..)` or `ImportAction::file_disk(..)`, and the boot checks that disk too.

Who reaches an S3 bucket's files is up to the bucket's policy, which the panel can't read, so the boot leaves S3 alone: keep that bucket private. `Panel::allow_public_files_disk()` bypasses this boot check, and `halogen:doctor` reports the opt-out. An unguessable URL still gives anyone who obtains it access to the file. The doctor also writes a file to the files disk and deletes it, and reports a disk it can't write to.

## Limit what users upload

| Limit | Default | Set it with |
|---|---|---|
| A field's file size | The field's rules | `FileUpload::max_size_kb(..)` |
| One upload request | 16 MiB | The framework's `LimitUploads` middleware |
| Uploads a user sends | 60 a minute | Fixed; past it a `429` |
| The uploads a user has waiting for a save | No cap | `Panel::max_pending_upload_bytes(..)`; past it a `422` on the file |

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

Each upload is checked by its content against the field's rules, and checked again when the save takes it, in case the rules changed in between. An upload no save takes within a day is deleted by `halogen:prune`. [Security](security.md#what-comes-in) covers the tokens that tie an upload to its form.

## Keep export files for as long as you need

The files of queued exports and the rows imports failed on stay for a week, then a download of one answers `410` with a page saying the file expired, whether or not it is still on the disk. Keep them longer or shorter with `exports_retention`, in days or shorter units:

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

A retention in months or years, whose length varies, or one that isn't positive, panics as the panel is built. Each file lives in a directory of the user who asked for it, for the panel and the tenant they asked under, and the scheduled [`halogen:prune`](workers.md#schedule-halogenprune) deletes it once the retention has passed. The directory names the panel by its URL, so moving a panel to another host or path leaves the links of earlier files answering `404`.

## Troubleshooting

### Images disappear after a deploy

They were stored on a local disk of a server whose `storage/` your deployment replaced. Move the disk to a bucket, and copy the old files across; a read-through disk serves the old files while you move them.

### An image preview shows a broken image

A private file’s preview is a signed URL that lasts 30 minutes. Expired previews need fresh page props. A local disk serves signed URLs only from a mount. Give the local disk a mount path in `src/config/filesystems.rs`, or use a bucket, whose presigned URLs point at the bucket.

## See also

- Reference: [`FileUpload`](../forms/file-upload.md)
- How-to: [Export records](../resources/exports.md)
- How-to: [Run queue workers, the scheduler and pruning](workers.md)
- Concept: [Security](security.md)
