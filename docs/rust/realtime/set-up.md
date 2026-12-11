---
title: Set up broadcasting
description: Connect a panel to Reverb, run its broadcast queue, and authorize the private channels that keep open pages current.
type: how-to
related:
  - realtime/live-data
  - realtime/presence
  - deployment/realtime
  - testing/events-and-notifications
prerequisites:
  - realtime
---

Connect open Shop pages to Reverb so saves can refresh other browsers. Read [Realtime and collaboration](index.md) first and provide a queue connection for broadcasts.

## Turn broadcasting on

Register broadcasting on every panel that needs it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .broadcasting()
}
# fn main() {}
```

After a panel write commits, `RecordsChanged` identifies its panel, tenant, resource, primary key, actor and deletion state. Recipients reload through their own access rules. Changes outside the panel need an application event or polling.

## Connect to Reverb

Enable the framework's Reverb support alongside your database driver:

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.3", features = ["database-postgres", "reverb"] }
```

Configure the application credentials and connection:

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Start the server separately:

```shell
laravel reverb:start
```

The browser receives the public connection settings; the secret stays on the server. The panel adds the configured connection origin to its Content Security Policy. The framework's [broadcasting guide](https://laravel.com/rust/docs/0.x/broadcasting) covers application connection configuration.

A non-Reverb connection or empty Reverb key supplies no browser socket. Lists then poll every 15 seconds when the panel enables broadcasting. Forms and badges load with their page. A configured socket losing its connection doesn't enable polling.

## Run a queue worker

Record-change broadcasts wait on the queue. Start the worker as well as Reverb. A delivery failure is logged after the record has committed; it doesn't reverse that write. Follow [realtime deployment](../deployment/realtime.md) for process supervision.

## Know the channels

| Channel | Required access |
|---|---|
| `halogen.{panel}.{resource}` | Resource `view_any` |
| `halogen.{panel}.{resource}.{key}` | Scoped record View or Edit access |
| `presence-halogen.{panel}.{resource}.{key}` | The record's channel access |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | Record update and writable field |
| `halogen.{panel}.{page}` | Page admission |
| `halogen-user.{key}` | The matching user |

The table omits the transport's private prefix. Authorization uses `POST {panel}/broadcasting/auth` through the panel middleware. Record channels use primary keys, even when page URLs use a different route key. A dot or unsupported channel character in a key prevents its record channel.

Panel paths remove outer slashes and replace inner slashes with semicolons. Domain-bound panels also include their domain. [Broadcasts](../../shared/broadcasts.md) defines the wire names and data.

## Broadcast under tenants

Tenant channels include the tenant's URL segment after the panel segment. Their authorization endpoint is `POST {panel}/{tenant}/broadcasting/auth`, with membership checked before subscription. The endpoint outside the tenant group authorizes only the user's notification channel.

## Send a notification to open tabs

Broadcast a notification to its recipient:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Notification, Status};

use crate::models::{Order, User};

/// Tells the admin who took the order that it left the warehouse.
pub async fn tell_shipped(order: &Order, admin: &User) -> laravel::Result<()> {
    Notification::new(format!("Order #{} shipped", order.number))
        .status(Status::Success)
        .broadcast(admin)
        .await
}
# fn main() {}
```

A closed tab misses live delivery. Store a database notification too when the message must wait for the user. [Broadcast a notification](../notifications/broadcast.md) covers combined delivery.

## Troubleshooting

A missing refresh pill can mean an idle queue, missing key or unavailable Reverb server. A `403` from channel authorization means the resource, record, panel or tenant check refused access. Check proxy routing and any additional `connect-src` policy when the connection is blocked.

## See also

- How-to: [Keep data live](live-data.md)
- How-to: [Show other editors](presence.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events and notifications](../testing/events-and-notifications.md)
