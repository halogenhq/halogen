---
title: "Set content widths and navigation layout"
description: Choose content limits, sidebar dimensions and navigation placement, and see what the panel paints before each page arrives.
type: how-to
related:
  - panels/navigation
  - panels/branding
  - layouts/grid-and-flex
  - tables/large-tables
prerequisites:
  - panels
filament: Panel layout
---

Give the [panel's](index.md) pages a common width, and give a wide table more room where it needs it. The sidebar follows the window's width, while form layouts follow the width of their own containers.

## Cap the content’s width [#cap-the-contents-width]

Shop's `panel()` caps the content at `Width::SixExtraLarge` and the account pages' card at `Width::Medium`. It also sets an 18rem sidebar that docks from `ScreenSize::Md`. Add these settings to the builder that registers your renderer.

::include[../../../rust/examples/shop/docs/panels/src/layout.rs#panels/layout/1]{meta='title="src/admin/mod.rs"'}

The panel centers the content and lets the top bar span the window. `Panel::max_content_width` defaults to `Width::SevenExtraLarge`. `Panel::simple_page_max_content_width` sets the card's width on the account pages outside the panel's layout, such as the login and the password reset, and defaults to `Width::Small`.

| `Width` | Limit | `Width` | Limit |
|---|---|---|---|
| `Small` | 24rem | `FourExtraLarge` | 56rem |
| `Medium` | 28rem | `FiveExtraLarge` | 64rem |
| `Large` | 32rem | `SixExtraLarge` | 72rem |
| `ExtraLarge` | 36rem | `SevenExtraLarge` | 80rem |
| `TwoExtraLarge` | 42rem | `Full` | None |
| `ThreeExtraLarge` | 48rem | | |

## Give one page its own width

Set `max_content_width = Width::Full` on `OrderResource` to lift the cap on its pages. The resource uses `Order::number` for its required input, its table column and its record title.

::include[../../../rust/examples/shop/docs/panels/src/layout.rs#panels/layout/2]{meta='title="src/admin/resources/orders.rs"'}

Schema pages and record pages take the same argument of `#[halogen::page]`, and a custom page sets `CustomPage::MAX_CONTENT_WIDTH`. A card inside the page can still limit the width that its content sees at a [grid breakpoint](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

`Sidebar::new()` is 16rem wide, and the page lies beside it as a sheet. It collapses to a 3rem rail of icons with a 0.5rem margin on each side, and below `ScreenSize::Lg` it opens over the page. `Sidebar::width`, `collapsed_width` and `breakpoint` change these. A width that isn't a CSS length panics:

```text
`18rem;` isn't a CSS length: give one such as `18rem` or `280px`
```

`fully_collapsible()` hides the closed sidebar entirely. `without_collapsing()` keeps it open on a wide screen, without its toggle, and keeps the overlay below the breakpoint. The toggle and `Cmd+B` or `Ctrl+B` open and close it, and a cookie keeps its state across visits.

The window's breakpoints are 40rem for `Sm`, 48rem for `Md`, 64rem for `Lg` and 80rem for `Xl`. The React renderer docks the sidebar from `Md` at the least, whatever the breakpoint.

## Fit narrow screens

Header actions that run out of room move into **More**, with destructive actions last. Tables scroll within their own region. Below 40rem, the breadcrumbs become one back link and dialogs open as bottom sheets.

For another arrangement, [choose a navigation position](navigation.md#choose-a-navigation-position) with `top_navigation`, `without_navigation` or `without_topbar`.

## Understand the first paint

Before any script runs, the root view draws the navigation that the user may see, with its icons, the top bar and placeholders for the heading and the content. An [icon set's](icons.md#icon-sets) icon draws from its drawing, as a Lucide icon does, and a [custom icon](icons.md#custom-shapes) that your asset module registers keeps a placeholder until the module loads. The shell uses the saved theme and sidebar state. The login page draws a plain form that signs the user in without the bundle, and the other account pages draw a card's placeholder. The renderer takes over when its bundle loads. A panel with `ssr()` sends [the page itself](../deployment/server-rendering.md) in the shell's place.

The root view links the [messages of the page's locale](../../shared/catalog.md#the-catalogs-module) and, from the bundle's manifest, the code of the panel's pages, each link with the response's CSP nonce:

- `modulepreload` links, before the bundle's script, fetch the messages and the visited page with its layout beside the script.
- `prefetch` links, after it, name what the panel's other pages add, which the browser fetches when it's idle.

The first visit from the login page to the dashboard, or from a list to a record, then finds its code in the browser's cache. An error page preloads only the messages and the bundle's own chunks.

## Visits between pages

Inertia keeps the layout mounted as it replaces the page's props. A link shows its pressed state at once. When a visit to another page takes over 300 milliseconds, placeholders replace the page that it leaves, and the layout marks the content busy and announces **Loading**.

Pagination, partial reloads and prefetched visits leave the content in place. A list draws its create form at once from the schema that it holds. A [lazy table](../tables/large-tables.md#show-the-list-before-its-records) shows its frame and filters before its rows arrive.

An action's dialog loads its code when the pointer presses its button or focus reaches it, and its data with the click. Charts, tables inside a page and the larger form controls load when the page has one, with a placeholder of the same size in their place.

A visit to another URL focuses the heading and announces the page's title. A reload of the same URL keeps the focus where it is. A link to another origin loads a whole document. [Where a panel spends its time](../concepts/performance.md) gives the costs of deferred data and page code.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- Reference: [Panel configuration](configuration.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
