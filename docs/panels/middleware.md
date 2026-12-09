---
title: Add middleware and change requests
description: Add middleware to panel requests and configure transactions, redirects, uploads and file retention.
type: how-to
related:
  - core-concepts/request-lifecycle
  - production/csp
  - production/files
  - core-concepts/writes
  - panels/tenancy
prerequisites:
  - core-concepts/request-lifecycle
filament: Middleware
---

Add middleware to Shop's panel requests and configure writes, uploads and file retention.

Before you start: read [How a panel handles a request](../core-concepts/request-lifecycle.md) for where middleware sits between the route and the handler.

## Know the panel's stack

A panel's routes stay out of your application's `web` group. They pass through a stack of the panel's own, in this order:

1. **The ordinary panel routes**, the login page included: compression, encrypted cookies, the session, the request's [locale](languages.md) and [time zone](time-zones.md), the light or dark appearance, Inertia, and the CSRF check, which turns an expired page into a toast. Your `middleware(..)` runs last here.
2. **The routes of logged-in users**: `Authenticate`, which asks the panel's access rule, then your `auth_middleware(..)`, then the gates: a verified email, the second factor's challenge and set-up, and a recent password confirmation where a page asks for one.
3. **The routes under a tenant**, in a panel with [tenants](tenancy.md): `IdentifyTenant`, then your `tenant_middleware(..)`, then the [subscription](tenant-billing.md) when the panel requires one.

Readiness probes and CSP report endpoints bypass this stack and use their own throttles. CSP reports also have a body limit. Your application's global middleware runs before the panel's stack. Every panel response carries its Content Security Policy (see [Content Security Policy](../production/csp.md)).

Never put a panel's routes in the `web` group, or add the framework's Inertia middleware around them: two nested Inertia middlewares answer every visit with `409` in a loop.

## Add middleware to every request

`Panel::middleware(..)` adds middleware to the ordinary panel routes, including account pages. It runs inside Halogen's session, locale, Inertia and CSRF middleware. It can read the CSP nonce with `laravel::view::csp_nonce()`.

A [Laravel for Rust middleware](https://laravel.com/rust/docs/0.x/middleware.md) is an async function marked `#[middleware]`. This example adds a `Server-Timing` header visible in the browser's developer tools:

```rust,standalone_crate {title="src/http/middleware/server_timing.rs"}
# use app::*;
use std::time::Instant;

use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn add_server_timing(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let response = next.run(request).await;
    let duration = started.elapsed().as_millis();
    response.with_header("server-timing", format!("app;dur={duration}"))
}
# fn main() {}
```

Register it on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod http {
#     pub mod middleware {
#         use laravel::http::{Next, Request, Response, middleware};
#         #[middleware]
#         pub async fn add_server_timing(request: Request, next: Next) -> Response {
#             next.run(request).await
#         }
#     }
# }
use halogen::Panel;
use halogen_react::React;

use crate::http::middleware::add_server_timing;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .middleware(add_server_timing)
}
# fn main() {}
```

Each call adds to what the panel has, so `middleware` and the other two may be called several times.

## Add middleware for logged-in users

`auth_middleware(..)` adds middleware to the routes of logged-in users, which runs once the panel lets the user in. On a panel with [guest access](../users-and-access/guest-access.md), it also runs for the guests of the lists and View pages that it opens. Laravel for Rust's `CacheHeaders` keeps browsers from storing a logged-in user's pages, so that nobody reads an order from the browser's cache after a member of the team logs out on a shared computer:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;
use laravel::http::middleware::CacheHeaders;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .middleware(CacheHeaders::new().private().no_cache())
        .auth_middleware(CacheHeaders::new().private().no_store())
}
# fn main() {}
```

`tenant_middleware(..)` adds middleware to the routes under a tenant, as Filament's `tenantMiddleware`. It runs once `IdentifyTenant` found the tenant, so it reads the tenant with `halogen::tenancy::key` or `request.extension::<Store>()`, and before the subscription check.

## Change how writes behave

These options set defaults across the panel:

| Method | Takes | Does |
|---|---|---|
| `database_transactions` | | Runs each write in a database transaction: the policy check, the validation, the resource's hooks and the write with the model's hooks, so a failure in any of them rolls it back |
| `resource_create_page_redirect` | `RedirectPage` | Where every create page goes after it creates a record: `Edit` unless set, or `Index` or `View` |
| `resource_edit_page_redirect` | `RedirectPage` | Where every edit page goes after a save: `Edit` unless set |
| `unsaved_changes_alerts` | | Asks before leaving a create or edit form, or an action's modal, with unsaved changes, through a link, by closing the tab or by reloading it |
| `without_history_encryption` | | Keeps the pages in the browser's history unencrypted, which a panel served over plain HTTP needs |

Shop's team goes back to the orders after each save, and runs every write in a transaction:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, RedirectPage};
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_transactions()
        .resource_create_page_redirect(RedirectPage::Index)
        .resource_edit_page_redirect(RedirectPage::Index)
        .unsaved_changes_alerts()
}
# fn main() {}
```

A redirect to a page that the user may not open falls back to the edit page, then the View page, then the list. A resource's own `create_page_redirect` and `edit_page_redirect` hooks override the panel's, and `#[halogen::resource(.., database_transactions = false)]` opts one resource out (see [The life of a write](../core-concepts/writes.md)). A schema page runs its submit and its header actions in the transaction too. A custom page or a dashboard opens one of its own in its handlers, since Halogen has no database driver to open one for it.

An update that carries the edit page's version runs in a transaction either way, since the version check locks the row until the write ends. Without history encryption, the browser also keeps the forms' unsaved [drafts](../forms/drafts-and-autosave.md) as plain data.

## Change how uploads and files are kept

| Method | Takes | Does |
|---|---|---|
| `max_pending_upload_bytes` | `u64` | Refuses an upload, with a `422` on the file, once one user's uploads that wait for a save would hold more than that many bytes |
| `files_disk` | `impl Into<String>` | Keeps the panel's own files on that disk rather than the default one: uploads that wait for a save, and exports and imports that set no `file_disk` of their own |
| `allow_public_files_disk` | | Accepts a public disk for those files |
| `exports_retention` | `Span` | Keeps the files of queued exports and imports for that long rather than a week |

Shop keeps its exports for two days, on a private disk:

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
        .max_pending_upload_bytes(64 * 1024 * 1024)
        .files_disk("local")
        .exports_retention(2.days())
}
# fn main() {}
```

- **Pending uploads.** Without `max_pending_upload_bytes`, the per-user throttle of 60 uploads a minute and each field's `max_size_kb` bound them.
- **A private disk.** The panel serves its files only through its own authorized downloads, so the disk must be private. The panel fails to boot when the disk isn't configured, or when anyone may download its files, as from the `public` disk, unless `allow_public_files_disk()`. The panel cannot inspect an S3 bucket's policy; check that the bucket is private yourself. Use the opt-out only for a disk whose public URLs nobody can guess or list.
- **Retention.** A download of an older file answers `410` with a page that says the file expired, even before the scheduled `halogen:prune` deletes it. The span counts days of 24 hours or shorter units. A span of months or years has no fixed length and panics as the panel is built. The retention must be at least one second.

[Store uploads and files](../production/files.md) covers the disks in production, and [Run queue workers, the scheduler and pruning](../production/workers.md) the pruning.

## See also

- Concept: [How a panel handles a request](../core-concepts/request-lifecycle.md)
- Reference: [Content Security Policy](../production/csp.md)
- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Store uploads and files](../production/files.md)
