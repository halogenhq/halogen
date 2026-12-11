---
title: Set the layout
description: Set content widths, sidebar behavior and responsive layout, and understand the first paint and page loading.
type: how-to
related:
  - panels/navigation
  - panels/branding
  - layouts/grid-and-flex
  - tables/layout
prerequisites:
  - panels
filament: Panel layout
---

Choose content widths and sidebar behavior for the screens your team uses.

Before you start: configure a panel as described in [Panels](index.md).

## Cap the content's width

Set the panel's content limit and the width of its account forms:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, ScreenSize, Sidebar, Width};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .max_content_width(Width::SixExtraLarge)
        .simple_page_max_content_width(Width::Medium)
        .sidebar(Sidebar::new().width("18rem").breakpoint(ScreenSize::Md))
}
# fn main() {}
```

Content stays centered within `max_content_width`; the top bar spans the window. `simple_page_max_content_width` applies to login, registration, password reset, verification and password confirmation pages.

| `Width` | Limit | `Width` | Limit |
|---|---|---|---|
| `Small` | 24rem; account forms' default | `FourExtraLarge` | 56rem |
| `Medium` | 28rem | `FiveExtraLarge` | 64rem |
| `Large` | 32rem | `SixExtraLarge` | 72rem |
| `ExtraLarge` | 36rem | `SevenExtraLarge` | 80rem; panel default |
| `TwoExtraLarge` | 42rem | `Full` | No limit |
| `ThreeExtraLarge` | 48rem | | |

[Modals](../actions/modals.md) use the same `Width` type. The shell responds to window width. Inside it, forms, tables and widgets respond to their containers; see [`Grid`, `Flex` and container sizes](../layouts/grid-and-flex.md).

## Give one page its own width

Set `max_content_width` on a resource to override the panel for all its pages:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::{Icon, Width};
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    max_content_width = Width::Full,
    record_title_attribute = Order::number
)]
impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
    // …
}
# fn main() {}
```

A [schema page](../pages/schema-pages.md) or record page takes the same argument in `#[halogen::page]`. A [custom page](../pages/custom-pages.md) sets `const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);`.

## Set how the sidebar collapses

Pass a `Sidebar` to `Panel::sidebar`, as in the panel example. Its options control the desktop rail and mobile overlay:

| Method | Effect | Default |
|---|---|---|
| `fully_collapsible()` | Hide the collapsed sidebar entirely | Collapse to an icon rail |
| `without_collapsing()` | Keep the desktop sidebar open | Collapsing enabled |
| `width` | Expanded width as a CSS length | `16rem` |
| `collapsed_width` | Icon rail width as a CSS length | `3rem` |
| `breakpoint` | Window size below which navigation opens over content | `ScreenSize::Lg` |

`ScreenSize::{Sm, Md, Lg, Xl}` corresponds to 40, 48, 64 and 80rem. The React renderer docks no earlier than `Md`, so `Sm` uses the `Md` threshold. Below the threshold, the toggle opens an overlay with a close button, including with `without_collapsing()`.

An empty length or one containing `;`, `{`, `}`, `<` or `>` panics during construction: "`…` isn't a CSS length: give one such as `18rem` or `280px`".

The top bar toggle and `Cmd+B` / `Ctrl+B` collapse the sidebar. A cookie preserves its state for the first server paint. In the rail, icon groups become menus and badges become dots. The [collapsed logo](branding.md#add-a-logo-and-icons) replaces the full logo.

## How the shell fits a phone

The top bar stays visible while the page scrolls. Headings wrap; header actions that don't fit move into **More**. Below 640 px, breadcrumbs become one back link, dialogs open as bottom sheets and toasts center along the screen edge. Tables scroll within their own region.

Each header places actions beside its heading. The list's create action or a View page's **Edit** is primary. A schema or custom page uses its first colored action. Create and edit pages reserve primary emphasis for **Save**. Destructive actions sit at the end of **More**. A [sub-navigation](clusters.md#order-the-sub-navigation) sits beside content on wide screens and above it below `lg`.

Touch targets remain at least 44 px at either [density](branding.md#set-the-density). [Organize the navigation](navigation.md) covers top navigation and layouts without a sidebar or top bar.

## What users see before the script loads

The server renders a layout frame from the page's props: brand, authorized navigation, top bar and content placeholders. It uses the sidebar cookie and theme tokens for the first paint. Account pages receive a card placeholder; error pages omit the frame because their layout depends on access. Screen readers skip the frame, and reduced motion stops its pulse.

The HTML preloads the visited page's script chunks with `modulepreload`. Later Inertia visits replace page props while the layout remains mounted. Navigation links prefetch on hover; record rows prefetch on pointer down. A list can display its create form immediately from the form schema it already holds, preserving input while the response arrives.

A delayed visit shows a page-shaped placeholder after about 300 ms. Visits to another URL focus the heading and announce its title; same-URL visits preserve focus. Top navigation and the tenant menu load when needed. Links across origins, including [tenant domains](../tenancy/domains.md), load a full page. [Performance](../concepts/performance.md) explains the loading budgets.

## See also

- How-to: [Lay out a table on every screen](../tables/layout.md)
- How-to: [Brand a panel](branding.md)
- Reference: [`Sidebar` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Sidebar.html)
