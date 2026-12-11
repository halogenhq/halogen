---
title: Store uploads and generated files
description: Choose private working disks, durable field storage, upload limits and file retention.
type: how-to
related:
  - deployment/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Separate files you publish from uploads and generated files that require authorization. Configure disks through the [framework filesystem guide](https://laravel.com/rust/docs/0.x/filesystem) before selecting them on the panel.

## Choose a disk for each kind of file

A field’s disk holds retained files. The panel’s files disk stages uploads and holds generated work; action-level `file_disk` can select another destination for exports or imports. An authorized save moves the pending upload to its field destination.

Private preview URLs last 30 minutes. Field visibility chooses URL generation, not bucket permissions. Keep record-view authorization on download and open links.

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

| File kind | Disk selection | Access |
|---|---|---|
| Files retained by a field | `FileUpload::disk(..)`, otherwise the application default | `public` uses plain URLs; other disks use signed URLs unless field visibility overrides that choice. |
| Uploads awaiting a save, page submission or action | `Panel::files_disk(..)`, otherwise the application default | An authorized operation takes the matching upload token. |
| Queued exports and failed import rows | The action's `file_disk(..)`, otherwise the panel's files disk | The requesting user downloads through the panel's authorization checks. |

## Keep files off the server's own disk

Disposable local storage cannot preserve files across releases or share them with workers. Select durable shared storage for every server and worker. For S3-compatible storage, enable the framework’s `s3` feature and configure private credentials and bucket access. Give published images a separate public disk.

```ini {title=".env"}
FILESYSTEM_DISK=s3
AWS_ACCESS_KEY_ID=...
AWS_SECRET_ACCESS_KEY=...
AWS_DEFAULT_REGION=eu-west-1
AWS_BUCKET=shop-private
```

## Keep the files disk private

Select a private disk with `files_disk`. Boot checks reject unknown disks and identifiable public storage, including public-backed read-through disks. The check covers export and import disk overrides too.

Halogen cannot inspect an S3 bucket policy. Verify it separately. `allow_public_files_disk()` bypasses privacy checks and lets anyone holding a public URL download the file; the doctor reports this opt-out and probes write/delete access.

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

```text
the panel at `/admin` can't boot:
- the panel's files disk is `public`, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as `local`, or allow it with `Panel::allow_public_files_disk`
```

## Limit what users upload

Configure field size rules and optionally cap pending bytes per user. The server validates content during upload and again when the write claims its token. Tokens bind the file to its destination. Unclaimed uploads are pruned after a day.

The request-body default is 16 MiB, upload rate is 60 files per user per minute, and pending bytes are uncapped until configured. Exceeded quotas return `422` on the file; rate limits return `429`.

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

## Keep export files for as long as you need

`exports_retention` governs exports and failed import rows. Its default is seven days. After expiry, downloads return `410` even before pruning deletes the file. Use positive spans in days or smaller units; months, years and nonpositive spans panic.

Directories identify user, panel URL and tenant. Moving the panel to another host or path makes earlier links return `404`.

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

## Troubleshooting

For files lost after release, inspect local storage replacement and migrate existing data to shared storage. For expired private previews, reload page props. Local private disks need a configured mount for signed URLs; bucket presigned URLs go directly to storage.

## See also

- Reference: [Production checklist](checklist.md)
- Testing: [Test events and collaboration](../testing/events-and-notifications.md)
- Explanation: [Security boundaries and responsibilities](../concepts/security.md)
