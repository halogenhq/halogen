---
title: "Add panel middleware"
description: Add middleware at the panel, authenticated-user or tenant boundary without duplicating the panel’s request stack.
type: how-to
related:
  - concepts/request-lifecycle
  - deployment/csp
  - deployment/files
  - concepts/writes
  - tenancy
prerequisites:
  - concepts/request-lifecycle
filament: Middleware
---

Run application checks at the point where their required request context exists. Start with the [request lifecycle](../concepts/request-lifecycle.md); the panel supplies sessions, Inertia and CSRF handling itself.

## Define request middleware

This middleware measures time spent in the rest of the request:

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

## Register the middleware

Attach it to the panel through `Panel::middleware`:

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

The panel runs this middleware on account pages as well as resource and page requests. It runs inside the session, locale, appearance, Inertia, CSRF-expiration handling and Content Security Policy layers. It can read the CSP nonce through `laravel::view::csp_nonce()`.

## Choose the boundary

| Method | Runs after | Includes |
|---|---|---|
| `middleware` | The panel’s base stack | Login and protected routes |
| `auth_middleware` | Authentication and panel admission | Authenticated routes |
| `tenant_middleware` | Tenant lookup and membership checks | Routes under the selected tenant |

For example, set private cache headers at each boundary:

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

Use `auth_middleware` when your code requires a logged-in user. Email verification and second-factor gates follow this application middleware. Use `tenant_middleware` when the check requires `halogen::tenancy::key::<Store>()?`; the subscription check follows it.

The provider registers panel routes with `routing().routes()`. Don't wrap them in the application's `web()` group: a second Inertia middleware can turn visits into repeated `409` responses.

## Add application endpoints

`Panel::routes` registers endpoints under the panel path and base stack, accessible to guests. `authenticated_routes` adds authentication and panel admission. Both remain at the panel root in a tenant-aware panel. A route's handler must perform any record-level authorization it needs.

Fixed application routes take precedence over resource slugs. Give them distinct paths and name handlers by their resource operation, such as `index` or `store`.

Write transactions, post-save redirects and form defaults belong in [Panel configuration](configuration.md). Upload disks and retention belong in [Store uploads and generated files](../deployment/files.md).


## See also

- How-to: [Set up a tenant-aware panel](../tenancy/set-up.md)
- Explanation: [Security boundaries](../concepts/security.md)
- Testing: [Test authorization](../testing/authorization.md)
