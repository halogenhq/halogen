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

Add request middleware and choose panel-wide defaults for writes and file storage.

Before you start: read [How a panel handles a request](../core-concepts/request-lifecycle.md).

## Know the panel's stack

Panel routes use their own middleware group. The layers run in this order:

| Layer | Order |
|---|---|
| Ordinary routes, including login | Compression, encrypted cookies, session, [locale](languages.md) and [time zone](time-zones.md), appearance, Inertia, CSRF expiration handling, then `middleware` |
| Authenticated routes | Panel authentication and access, `auth_middleware`, then email, second-factor and password-confirmation gates where required |
| [Tenant routes](tenancy.md) | `IdentifyTenant`, `tenant_middleware`, then the [subscription check](tenant-billing.md) where required |

Application global middleware runs before these layers. Readiness and CSP report endpoints use separate throttles; reports also have a body limit. Responses carry the panel's [Content Security Policy](../production/csp.md).

:::warning
Keep panel routes outside the application's `web` group and don't wrap them in another Inertia middleware. Nested Inertia middleware causes a loop of `409` responses.
:::

## Add middleware to every request

Write a [Laravel for Rust middleware](https://laravel.com/rust/docs/0.x/middleware.md) function. This one reports elapsed application time in a response header:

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

Add it to the panel with `middleware`:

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

It runs after session, locale, Inertia and CSRF setup and can read `laravel::view::csp_nonce()`. Repeated middleware calls add to the stack.

## Add middleware for logged-in users

Use `auth_middleware` after panel authentication. The example permits revalidation on ordinary routes and forbids caching authenticated responses:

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

With [guest access](../users-and-access/guest-access.md), this layer also runs on the lists and View pages opened to guests. Don't assume every such request has a user.

`tenant_middleware` runs after tenant identification and before subscription checks. Read the tenant through `halogen::tenancy::key` or `request.extension::<Store>()`.

## Change how writes behave

Set transaction, redirect and unsaved-input behavior on the panel:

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

| Method | Effect |
|---|---|
| `database_transactions()` | Wrap resource writes, validation and hooks in a transaction |
| `resource_create_page_redirect(RedirectPage)` | Default destination after create; `Edit` by default |
| `resource_edit_page_redirect(RedirectPage)` | Default destination after edit; `Edit` by default |
| `unsaved_changes_alerts()` | Confirm leaving dirty create/edit forms and action modals |
| `without_history_encryption()` | Store unencrypted page history, including on plain HTTP |

Redirect options are `Edit`, `View` and `Index`. An unauthorized destination falls back to Edit, then View, then Index. Resource redirect hooks override panel defaults. A resource opts out of transaction defaults with `database_transactions = false`.

Versioned updates always use transactions to hold their row lock. Schema page submits and header actions honor the transaction option. Custom pages and dashboards provide their own transaction wrappers. [The life of a write](../core-concepts/writes.md) explains write boundaries.

Disabling history encryption also leaves unsaved [drafts](../forms/drafts-and-autosave.md) as plain browser data.

## Change how uploads and files are kept

Choose a private disk, pending-upload allowance and retention:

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

| Method | Takes | Effect |
|---|---|---|
| `max_pending_upload_bytes` | `u64` | Return a file error with `422` when a user's unsaved uploads exceed the allowance |
| `files_disk` | Disk name | Store pending uploads and exports/imports without their own disk override |
| `allow_public_files_disk` | No argument | Permit an explicitly public disk |
| `exports_retention` | `Span` | Retain queued export/import files; one week by default |

Without an aggregate upload allowance, the 60-per-minute user throttle and each field's `max_size_kb` still apply. The disk must be configured and private unless explicitly allowed public. Halogen can't inspect a remote bucket policy; configure storage access in your application.

Retention accepts fixed units, including 24-hour days, and must be at least one second. Months and years panic during construction. Expired downloads return `410` before scheduled pruning removes their files.

[Store uploads and files](../production/files.md) covers disk setup. [Run queue workers, the scheduler and pruning](../production/workers.md) covers `halogen:prune`.

## See also

- Concept: [The life of a write](../core-concepts/writes.md)
- How-to: [Store uploads and files](../production/files.md)
- Reference: [Content Security Policy](../production/csp.md)
