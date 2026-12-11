---
title: "Set content widths and navigation layout"
description: Choose content limits, sidebar dimensions and navigation placement for wide and narrow screens.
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

Keep record pages readable and let navigation fit the space around them. Start with a [panel](index.md); layouts within forms respond separately to their containers.

## Cap the content’s width [#cap-the-contents-width]

Set the normal content limit, account-card limit and sidebar together:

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

The content is centered; the top bar fills the window. `Width::SevenExtraLarge` is the panel default at 80rem. Account forms default to `Small`, 24rem. Other limits are Medium 28rem, Large 32rem, ExtraLarge 36rem, TwoExtraLarge 42rem, ThreeExtraLarge 48rem, FourExtraLarge 56rem, FiveExtraLarge 64rem and SixExtraLarge 72rem. `Full` removes the limit.

## Give one page its own width

Override the panel on a resource:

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

Schema and record pages accept the same `max_content_width` macro argument. Custom pages set `MAX_CONTENT_WIDTH`. The narrower containing card still determines [grid breakpoints](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

`Sidebar::new()` starts at 16rem, collapses to a 3rem icon rail and becomes an overlay below `ScreenSize::Lg`. `width`, `collapsed_width` and `breakpoint` override these values.

`fully_collapsible()` hides the closed sidebar. `without_collapsing()` keeps the desktop sidebar open while retaining the mobile overlay. Invalid CSS lengths panic during construction. A cookie preserves the collapsed state for first paint; `Cmd+B` / `Ctrl+B` and the toggle change it.

Window thresholds for `Sm`, `Md`, `Lg` and `Xl` are 40, 48, 64 and 80rem. The React renderer docks no earlier than `Md`, including when the setting is `Sm`.

## Fit narrow screens

Header actions that don't fit move into **More**. Destructive actions appear at its end. Below 640 pixels, breadcrumbs reduce to a back link and dialogs use bottom sheets. Tables scroll inside their own region.

`top_navigation`, `without_navigation` and `without_topbar` select the surrounding arrangement; [navigation](navigation.md#choose-a-navigation-position) lists valid combinations.

## Understand the first paint

The server sends an authorized shell with navigation and content placeholders, informed by theme and sidebar cookies. Account pages use card placeholders. The visited page's chunks are preloaded; later Inertia visits replace props while the layout remains mounted.

A delayed visit shows a placeholder after about 300 milliseconds. URL changes focus and announce the heading; same-URL reloads preserve focus. Cross-origin destinations load a document. Read [performance](../concepts/performance.md) for how deferred data and page chunks affect loading.


## See also

- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- Reference: [Panel configuration](configuration.md)
- Testing: [Browser tests](../testing/browser-tests.md)
