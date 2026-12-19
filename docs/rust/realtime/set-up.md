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

Connect Shop to Reverb so a committed change in one browser can refresh another. You'll need a queue connection and a worker. [Realtime and collaboration](index.md) explains which pages subscribe.

## Turn broadcasting on

Call `Panel::broadcasting` on each panel that should publish changes. Shop's `panel` function returns a `Panel<User>` with the React renderer and `AdminPolicy::view_panel`.

::include[../../../rust/examples/shop/docs/realtime/src/set_up.rs#realtime/set-up/1]{meta='title="src/admin/mod.rs"'}

After a write commits, `RecordsChanged` identifies the panel, tenant, resource, primary keys and actor. It also indicates deletion. A bulk action, an import or a reorder sends one event for up to 100 records. Browsers reload under their own access rules.

A write of a resource that has a `navigation_badge` also sends `halogen.navigation-badges` to the panel's navigation channel, once for a whole run. The event carries nothing. Every badge in the sidebar follows that one channel, so a page asks for one authorization however many badges it shows, and each browser counts its badges again under its own user's access. For writes outside the panel, [publish an event or poll](live-data.md).

## Connect to Reverb

Enable the `reverb` feature alongside your application's database driver. This application uses PostgreSQL.

```toml {title="Cargo.toml"}
[dependencies]
laravel-rust = { version = "0.4", features = ["database-postgres", "reverb"] }
```

Set the broadcast connection and give the application and local Reverb server matching credentials.

```ini {title=".env"}
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Start the local server in a separate terminal.

```shell
laravel reverb:start
```

The browser receives the public connection settings. Keep `REVERB_APP_SECRET` on the server. Halogen adds the connection origin to `connect-src`. See [Laravel for Rust broadcasting](https://laravel.com/rust/docs/0.x/broadcasting) for connection options.

An empty Reverb key or a different broadcaster leaves the browser without a socket. Lists on a broadcasting panel then poll every 15 seconds by default. Forms and badges load with the page. Losing an already configured socket doesn't activate polling.

## Run a queue worker

Run `laravel queue:work` for the broadcast queue if your development process doesn't start a worker. Reverb needs the worker to publish queued changes. Delivery errors appear in the logs after commit and leave the write intact. See [Realtime deployment](../deployment/realtime.md) for supervision.

## Know the channels

The browser requests authorization at `POST {panel}/broadcasting/auth` through the panel's middleware. The table leaves off the transport's `private-` prefix.

| Channel | Required access |
|---|---|
| `halogen.{panel}.{resource}` | Resource `view_any` |
| `halogen.{panel}.{resource}.{key}` | Scoped record View or Edit access |
| `presence-halogen.{panel}.{resource}.{key}` | The record's channel access |
| `halogen-collaboration.{panel}.{resource}.{key}.{field}` | Record update and writable field |
| `halogen.{panel}.{page}` | Page admission |
| `halogen-navigation.{panel}` | Panel admission |
| `halogen-user.{key}` | The matching user |

Record channels use primary keys even when the URL uses an order number. A dot or unsupported character in the key prevents a record channel.

Strip the panel path's outer slashes and replace inner slashes with semicolons. Domain-bound panels include their domain too. [Channels, events and broadcast payloads](../../shared/broadcasts.md) gives the exact names and payloads.

Anyone whom the panel admits may follow the navigation channel. A staff member who can't list orders therefore learns that some resource with a badge changed at that moment, though never which resource, which record or who wrote it. Each such write makes every open page of the panel reload its badges, at most once every two seconds, and only the counts that the user may see come back.

## Broadcast under tenants

Insert the tenant's URL segment after the panel segment, as `halogen-navigation.admin.acme`. `POST {panel}/{tenant}/broadcasting/auth` checks membership before granting a subscription and refuses another tenant's channels. Outside the tenant group the endpoint authorizes only the user's notification channel.

## Send a notification to open tabs

Call `tell_shipped` from the shipping action with the order and the admin who took it. The async function builds a success notification with the order number and returns the result of `broadcast(admin)`.

::include[../../../rust/examples/shop/docs/realtime/src/set_up.rs#realtime/set-up/5]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

A closed tab misses the broadcast. Add [database delivery](../notifications/broadcast.md) if the message needs to wait for the recipient.

## Troubleshooting

If a list never offers **Refresh**, check the queue worker, public key and Reverb connection. A 403 from the authorization endpoint points to panel, tenant, resource or record access. For a blocked connection, check proxy routing and any additional `connect-src` policy.

## See also

- How-to: [Keep lists, records and widgets live](live-data.md)
- How-to: [Show who else is editing](presence.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
