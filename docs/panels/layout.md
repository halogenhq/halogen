---
title: Set the layout
description: Set how wide the panel's pages grow, how the sidebar collapses and where it opens over the page, and what users see before the script loads.
type: how-to
related:
  - panels/navigation
  - panels/branding
  - forms/grid-and-flex
  - tables/layout
prerequisites:
  - panels
filament: Panel layout
---

Fit the panel's shell to how your team works: how wide the content grows on a large screen, how the sidebar folds away, and how the shell turns into a phone's.

Before you start: these are options of the panel, which [Panels](index.md) describes. Where the navigation shows is in [Organize the navigation](navigation.md).

The shell lays out by the window's width: the sidebar, the bar above the page, and the page's header. Everything inside a page lays out by the width of its own region, its container size, so a form, a table or a widget looks the same in a page, a modal, an aside and a dashboard's column ([`Grid`, `Flex` and container sizes](../forms/grid-and-flex.md)).

## Cap the content's width

In a wide window, a page's content stays centered under a bar that spans the whole width. `max_content_width` caps how wide the content grows:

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

`halogen::Width` takes Tailwind's sizes, which [modals](../actions/modals.md) use too:

| `Width` | Size | `Width` | Size |
|---|---|---|---|
| `Small` | 24rem | `FourExtraLarge` | 56rem |
| `Medium` | 28rem | `FiveExtraLarge` | 64rem |
| `Large` | 32rem | `SixExtraLarge` | 72rem |
| `ExtraLarge` | 36rem | `SevenExtraLarge` | 80rem, 1280 px: the panel's default |
| `TwoExtraLarge` | 42rem | `Full` | No cap |
| `ThreeExtraLarge` | 48rem | | |

`simple_page_max_content_width` sets the width of the login pages: the login, the sign-up, the password reset, the email verification and the password confirmation, `Width::Small` unless set.

## Give one page its own width

A page that needs the whole window takes its own width, whatever the panel's. Shop's orders list has the most columns, so it spans the window:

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

- A resource takes `max_content_width` in `#[halogen::resource]`, for its list, create, edit and View pages.
- A [schema page](schema-pages.md) or a record page takes the same argument in `#[halogen::page]`.
- A [custom page](custom-pages.md) sets `const MAX_CONTENT_WIDTH: Option<Width> = Some(Width::Full);`.

## Set how the sidebar collapses

The toggle in the bar above the page, or `Ctrl+B` (`Cmd+B` on a Mac), narrows the sidebar to a rail of its icons. A cookie keeps it narrow on the user's later visits, and the server paints it narrow from the first frame. On the rail, a group with an icon becomes one menu of its items, a badge shrinks to a dot, and the [collapsed logo](branding.md#add-a-logo-and-icons) takes the logo's place.

`sidebar(Sidebar::new()…)` changes that:

| Method | Takes | Does |
|---|---|---|
| `fully_collapsible()` | | Hides the sidebar entirely instead of narrowing it to a rail |
| `without_collapsing()` | | Keeps it open, without a toggle, on a wide screen |
| `width` | a CSS length | Its width open, `16rem` unless set |
| `collapsed_width` | a CSS length | The rail's width, `3rem` unless set |
| `breakpoint` | `ScreenSize` | The window width under which it opens over the page, `ScreenSize::Lg` unless set |

A length that is empty or holds `;`, `{`, `}`, `<` or `>` panics as the panel is built, with "`…` isn't a CSS length: give one such as `18rem` or `280px`".

`ScreenSize` takes `Sm` (40rem), `Md` (48rem), `Lg` (64rem) and `Xl` (80rem). Under the breakpoint, the sidebar leaves the page and opens over it from its toggle, with a close button, even when it never collapses. The default, `Lg` or 1024 px, gives a tablet held upright the page's whole width. The React renderer docks the sidebar from `Md` at the least, so `Sm` behaves as `Md`.

## How the shell fits a phone

- The bar above the page sticks to the top as the page scrolls, and a table wider than its region scrolls sideways within its own box.
- A heading too long for one line wraps, and the header's actions move into a **More** menu as they stop fitting. The breadcrumbs end in an ellipsis rather than wrap.
- Under `sm` (640 px), the breadcrumbs give way to one link back to the first crumb that leads somewhere, such as **Back to Orders**. Dialogs rise from the bottom of the screen as sheets, and toasts center along their edge.
- On a touch screen, every control keeps a hit area of at least 44 px, whatever the panel's [density](branding.md#set-the-density).

Every page has the same header: its breadcrumbs, its heading, and its actions in one row beside the heading. One action is primary and filled, at the row's end: the list's **New order**, the View page's **Edit**, or a schema or custom page's first action with a color. The others are outlined, and the destructive ones, such as **Delete**, sit apart at the end of the **More** menu. A create or edit page has no primary header action, since its **Save** is primary. A page with a [sub-navigation](clusters.md#order-the-sub-navigation) shows it beside its content.

## What users see before the script loads

A page paints before the renderer's script has loaded. The server writes a frame of the layout into the page's HTML from the props it already holds: the sidebar with the brand and the navigation the user may see, narrowed if the user narrowed it, the bar above the page, and pulsing placeholders where the content goes. The login pages get a card of placeholders instead. The frame uses the design tokens and nothing else, so it looks the same whichever renderer takes over. Screen readers skip it, and its placeholders hold still when the system asks for reduced motion. An error page has no frame, since its layout depends on whether the panel admits the user.

The same HTML preloads the visited page's script chunks with `modulepreload`, so the browser fetches them beside the renderer's entry rather than after it.

From then on, a visit loads only the next page's props:

- A clicked link or row is marked at once. When the next page takes more than about 300 ms, a placeholder shaped like that kind of page, such as a list or a form, holds its place until it arrives.
- A navigation link prefetches its page while the pointer rests on it. A table row prefetches its record's page as the mouse button goes down, so a pointer that sweeps across a list starts nothing.
- A list's create button paints the empty create form at once, from the form the list already holds, while the server sends the rest. Anything typed in the meantime stays in the form.
- After a visit to another page, the focus moves to its heading, and screen readers announce its title, as after a full page load. A visit that keeps the URL, such as a sort or a save that fails validation, leaves the focus where it was.
- The navigation in the top bar, and the tenant menu, load the first time a page shows them, so a panel without them never downloads them.
- A link to another origin, such as another tenant's [domain](tenant-domains.md), loads its page in full.

None of this takes an option. [Performance](../core-concepts/performance.md) explains the budgets behind it.

## See also

- How-to: [Organize the navigation](navigation.md)
- How-to: [Brand a panel](branding.md)
- Reference: [`Grid`, `Flex` and container sizes](../forms/grid-and-flex.md)
- How-to: [Lay out a table on every screen](../tables/layout.md)
- [`Sidebar` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.Sidebar.html)
