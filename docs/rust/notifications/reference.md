---
title: Notification options
description: Look up notification content, appearance, lifetime, follow-up actions and delivery requirements.
type: reference
related:
  - notifications/toasts
  - notifications/database
  - notifications/broadcast
  - testing/events-and-notifications
prerequisites:
  - notifications
filament: Notification
---

`Notification` builds the message shared by toast, database and broadcast delivery.

## Usage

Create the content before choosing its delivery. `Notification::new` takes the title and defaults to `Status::Info`:

```rust,standalone_crate {title="src/notifications/saved.rs" preview="An info toast titled Saved."}
# use app::*;
use halogen::Notification;

fn saved_notification() -> Notification {
    Notification::new("Saved.")
}
# fn main() {}
```

**Binds to:** no model column. A notification is message content, independent of a resource.

**Compiles only on:** database recipients implement `Receives<Database>`; broadcast recipients implement `Authenticatable`. A notification's record action requires `A: Action<R, Input = ()>` and `R: ModelResource`.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Title](#title) | `new` | `impl Into<String>` | Constructs the message with an info status. |
| [Body](#body) | `body`, `markdown_body` | text; `&str` Markdown | Places text below the title. |
| [Status](#status) | `status` | `Status` | Sets the default icon and icon color. |
| [Background](#background) | `color` | `Color` | Tints the background. |
| [Icon](#icon) | `icon`, `icon_color` | `Icon`; `Color` | Overrides the status appearance. |
| [Actions](#actions) | `actions` | iterable of `NotificationAction` | Replaces the follow-up actions. |
| [Lifetime](#lifetime) | `duration`, `persistent` | `Duration`; no argument | Chooses timed or manual dismissal. |

[Show a toast](toasts.md) covers request delivery and panel placement. Database and broadcast delivery use the same content options.

## Content

### Title

Pass a readable outcome to `new`, such as **Order #10263 shipped.** Titles are application text, not action IDs. `String` and `&str` also convert to a notification where a result accepts one.

[Notification constructor](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.new).

### Status

`Success` confirms a completed operation:

```rust,standalone_crate {preview="A success toast titled Order #10263 shipped."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Order #10263 shipped.").status(Status::Success)
}
# fn main() {}
```

`Warning` calls attention to a condition the user can address:

```rust,standalone_crate {preview="A warning toast titled Pulse Sport Earbuds is out of stock."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Pulse Sport Earbuds is out of stock").status(Status::Warning)
}
# fn main() {}
```

`Danger` reports a failure and uses immediate screen-reader announcements:

```rust,standalone_crate {preview="A danger toast titled Order #10263 could not be shipped."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Order #10263 could not be shipped").status(Status::Danger)
}
# fn main() {}
```

`Info` is the default. Status determines the fallback icon and icon color; a separate background color is optional.

[Status option](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.status).

### Body

`body` shows plain text beneath the title:

```rust,standalone_crate {preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."}
# use app::*;
use halogen::Notification;

fn stock_notification() -> Notification {
    Notification::new("Stock received")
        .body("Added 20 units of Pulse Sport Earbuds.")
}
# fn main() {}
```

`markdown_body` supports tables and strikethrough as well as emphasis. The server renders and sanitizes it with the rich editor's HTML rules. Calling either body method clears the other body representation.

[Body options](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.markdown_body).

### Background

Set `color` to tint the background. This sample also formats the order number with Markdown:

```rust,standalone_crate {preview="An info-tinted Gift order toast with order number #10263 in bold in its body."}
# use app::*;
use halogen::{Color, Notification, Status};

fn gift_notification() -> Notification {
    Notification::new("Gift order")
        .markdown_body("Order **#10263** asks for gift wrap.")
        .status(Status::Info)
        .color(Color::Info)
}
# fn main() {}
```

The background color doesn't change the status or its announcement priority.

[Background option](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.color).

### Icon

`icon` replaces the status icon without changing the status:

```rust,standalone_crate {preview="An Order #10263 shipped toast with a truck icon."}
# use app::*;
use halogen::{Icon, Notification};

fn shipping_notification() -> Notification {
    Notification::new("Order #10263 shipped").icon(Icon::Truck)
}
# fn main() {}
```

`icon_color` replaces the icon's color:

```rust,standalone_crate {preview="An Order #10263 shipped toast with a primary-colored truck icon."}
# use app::*;
use halogen::{Color, Icon, Notification};

fn shipping_notification() -> Notification {
    Notification::new("Order #10263 shipped")
        .icon(Icon::Truck)
        .icon_color(Color::Primary)
}
# fn main() {}
```

Choose from the panel's [icons](../panels/icons.md) and [colors](../panels/colors.md).

[Icon options](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.icon_color).

## Follow-up work

### Actions

Pass labelled `NotificationAction` builders to `actions`. They appear as links by default:

```rust,standalone_crate {preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

fn order_notification() -> Notification {
    Notification::new("Order #10263 created")
        .status(Status::Success)
        .actions([
            NotificationAction::new("View order").url("/admin/orders/10263"),
            NotificationAction::new("Dismiss").button().close(),
        ])
}
# fn main() {}
```

The label derives the action's kebab-case name by the [contract's naming rule](../reference/routes.md). Appearance uses the [action trigger options](../actions/placing-actions.md): `link`, `button`, `icon_button`, `icon`, `color`, `tooltip`, `size`, `outlined`, `badge`, `icon_position`, `labeled_from`, `count_badge` and `label`.

| Behaviour | Method | Result |
|---|---|---|
| Link | `url(url)` | Opens the URL. |
| Another tab | `open_url_in_new_tab()` | Keeps the panel page open. |
| Record action | `run::<R, A>(&key)?` | Posts to the typed action without a modal. |
| Dismissal | `close()` | Closes after selection. |
| Read state | `mark_as_read()`, `mark_as_unread()` | Changes stored-message state. |

The run below collects no input. Register `MarkAsShipped` in `OrderResource::record_actions`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn offer_shipping(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} created", order.number))
        .status(Status::Success)
        .actions([
            NotificationAction::new("Ship now")
                .button()
                .run::<OrderResource, MarkAsShipped>(&order.id)?
                .close(),
        ])
        .send()
}
# fn main() {}
```

The server checks scope, authorization, visibility, disabled state, password confirmation and rate limits. An absent registration or out-of-scope record returns `404`. URL construction fails if the resource's panel isn't registered.

A link, or an action with neither URL nor run, dismisses a toast automatically. A run retains it unless `close()` is set. Stored-message read-state changes happen before same-tab navigation or a run; another-tab navigation opens immediately while the request proceeds.

URLs must be relative or use `http`, `https`, `mailto` or `tel`. All three delivery methods reject unsafe URLs before delivery:

```text
the `open` action of the notification `Ready` opens `javascript:alert(1)`: a notification's action opens a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`
```

[Notification actions](https://docs.rs/halogen/latest/halogen/struct.NotificationAction.html).

### Lifetime

Use `persistent` for a message that should wait for a decision:

```rust,standalone_crate {preview="A success toast titled Price list ready with a Download link and a close button."}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

fn price_list_notification() -> Notification {
    Notification::new("Price list ready")
        .status(Status::Success)
        .persistent()
        .actions([NotificationAction::new("Download").url("/admin/price-list.csv")])
}
# fn main() {}
```

Use `duration` for timed dismissal:

```rust,standalone_crate
# use app::*;
use std::time::Duration;

use halogen::Notification;

fn saved_notification() -> Notification {
    Notification::new("Saved.").duration(Duration::from_secs(10))
}
# fn main() {}
```

The builder serializes the duration in milliseconds. Without either setting, the renderer chooses the timeout. The last lifetime setting wins. Stored messages remain in the database until removed, regardless of toast duration.

[Lifetime options](https://docs.rs/halogen/latest/halogen/struct.Notification.html#method.duration).

## Testing

Check flashed messages through the action test kit and stored or broadcast delivery through the framework fakes. [Test events, notifications and realtime](../testing/events-and-notifications.md) shows recipient and content assertions. A preview illustrates content; it neither sends nor stores the message.


## See also

- How-to: [Show a toast](toasts.md)
- How-to: [Keep database notifications](database.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
