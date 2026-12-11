---
title: "Serve tenants on their own domains"
description: Route each tenant through a host pattern, share the intended session and generate absolute tenant links.
type: how-to
related:
  - tenancy
  - panels/multiple-panels
  - tenancy/tenant-pages
  - testing/tenancy
  - deployment/deployment
prerequisites:
  - tenancy
filament: Tenancy
---

Serve Audio's records from its own host, such as `audio.shop.example.com/admin/orders`. Configure [tenant membership](set-up.md) and [record ownership](ownership.md) before choosing host routing.

## Set the tenant host pattern

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::{Store, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .tenant::<Store>()
        .tenant_domain("{tenant}.shop.example.com")
}
# fn main() {}
```

Use one `{tenant}` label. The tenant model's route key supplies it, so set `#[model(route_key = "slug")]` on the model. Domain parameters don't support a separate binding column.

Tenant pages answer only on their host. Missing or inaccessible tenants return `404`. Their path-based equivalents aren't alternative entry points. Account and tenant-registration pages remain on the panel domain or the application host.

`tenancy::url(&store)?` builds an absolute tenant home using the configured scheme, port and host pattern. Switching hosts loads a full document. An Inertia redirect from the panel root uses a location response to reach the default tenant host.

## Share the session across intended hosts

```dotenv {title=".env"}
SESSION_DOMAIN=.shop.example.com
```

The cookie domain must cover the panel host and tenant hosts. Configure DNS and TLS for each served host too. Trusted-host checks must permit the selected base domain and its tenant subdomains:

```rust,standalone_crate {title="src/app.rs"}
# use app::*;
use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_middleware(|middleware, _| {
        middleware.trust_hosts([
            "store.example.org",
            "shop.example.com",
            "*.shop.example.com",
        ]);
    })
}
# fn main() {}
```

An explicit trusted-host list replaces the default. Include the application's own host when it also serves account routes. Share a session domain only across subdomains controlled by the same application.

## Reject conflicting routing settings

The pattern contains no scheme, port, path or parameter besides its single tenant label:

```text
its tenant domain `https://{tenant}.shop.example.com` isn't a host with one `{tenant}` label, such as `{tenant}.example.com`
```

Path-specific overrides conflict with host routing:

```text
its tenants answer on their own hosts, `{tenant}.shop.example.com`, where `tenant_route_prefix` has no path to shape: drop it, and find the tenants by their model's route key, as `#[model(route_key = "slug")]` sets it
```

`tenant_slug_attribute` and `tenant_route_prefix` shape paths, so don't combine them with `tenant_domain`. Every tenant option still requires `tenant::<T>()`.

Route keys must fit the host label representation. Unrepresentable tenant keys are omitted from the menu rather than generating invalid destinations. Test both the account host and a tenant host, including denied membership and absolute links back to login.


## See also

- Explanation: [Tenant boundaries](index.md)
- How-to: [Run several panels](../panels/multiple-panels.md)
- Testing: [Test tenant isolation](../testing/tenancy.md)
