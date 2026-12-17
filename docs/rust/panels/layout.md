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

Set a common width for [panel](index.md) pages and give wide tables more room where they need it. The sidebar follows the window width. Form layouts follow their own containers.

## Cap the content’s width [#cap-the-contents-width]

Shop's `panel()` uses `Width::SixExtraLarge` for content and `Width::Medium` for account cards. It also sets an 18rem sidebar that docks at `ScreenSize::Md`. Add these options to the builder that registers your renderer.

::include[../../../rust/examples/shop/docs/panels/src/layout.rs#panels/layout/1]{meta='title="src/admin/mod.rs"'}

The panel centers the content and lets the top bar fill the window. `Panel::max_content_width` defaults to `SevenExtraLarge`. `Panel::simple_page_max_content_width` defaults to `Small`.

| `Width` | Limit | `Width` | Limit |
|---|---|---|---|
| `Small` | 24rem | `FourExtraLarge` | 56rem |
| `Medium` | 28rem | `FiveExtraLarge` | 64rem |
| `Large` | 32rem | `SixExtraLarge` | 72rem |
| `ExtraLarge` | 36rem | `SevenExtraLarge` | 80rem |
| `TwoExtraLarge` | 42rem | `Full` | None |
| `ThreeExtraLarge` | 48rem | | |

## Give one page its own width

Set `max_content_width = Width::Full` on `OrderResource` to remove the cap on its pages. The resource uses `Order::number` for its required input, table column and record title.

::include[../../../rust/examples/shop/docs/panels/src/layout.rs#panels/layout/2]{meta='title="src/admin/resources/orders.rs"'}

Schema and record pages take the same macro argument. Custom pages set `MAX_CONTENT_WIDTH`. An inner card can still limit the width available at a [grid breakpoint](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

By default the sidebar is 16rem wide, and the page lies beside it as a sheet. It collapses to a 3rem icon rail with a 0.5rem margin on each side and opens as an overlay below `ScreenSize::Lg`. Change these settings with `Sidebar::width`, `collapsed_width` and `breakpoint`. Invalid CSS lengths panic during construction.

Use `fully_collapsible()` to hide the closed sidebar. Use `without_collapsing()` to keep it open on desktop and retain the mobile overlay. The toggle and `Cmd+B` / `Ctrl+B` change the state. A cookie preserves it across visits.

The window thresholds are 40rem for `Sm`, 48rem for `Md`, 64rem for `Lg` and 80rem for `Xl`. The React renderer waits until at least `Md` to dock.

## Fit narrow screens

Header actions that run out of room move into **More**, with destructive actions last. Tables scroll within their own region. Below 640 pixels, breadcrumbs become one back link and dialogs open as bottom sheets.

For a different arrangement, [choose a navigation position](navigation.md#choose-a-navigation-position) with `top_navigation`, `without_navigation` or `without_topbar`.

## Understand the first paint

Before scripts run, the server draws the authorized navigation with its icons, the top bar and placeholders for the heading and content. An [icon set's](icons.md#icon-sets) icon draws from its drawing, as a Lucide icon does, and a [custom icon](icons.md#custom-shapes) that your asset module registers has a placeholder until the module loads. It uses the saved theme and sidebar state. Account pages get a card placeholder. The renderer takes over when its bundle loads. A panel with `ssr()` sends [the page itself](../deployment/server-rendering.md) in the shell's place.

The root view links the [messages of the page's locale](../../shared/catalog.md#the-catalogs-module) and, from the bundle's manifest, the code of the panel's pages, each link with the response's CSP nonce. `modulepreload` links, before the bundle's script, let the browser fetch the messages and the visited page with its layout beside the script. `prefetch` links, after it, name what the panel's other pages add, which the browser fetches when it's idle. So the first visit from the login page to the dashboard, or from a list to a record, finds its code in the browser's cache. An error page preloads only the messages and the bundle's own chunks.

## Visits between pages

Inertia keeps the layout mounted as it replaces page props. A link shows a pressed state immediately. If a visit to another page takes over 300 milliseconds, placeholders replace the outgoing page. The layout marks the content busy and announces **Loading**.

Pagination, partial reloads and prefetched visits leave the content in place. A list can draw its create form immediately from the schema it holds. A [lazy table](../tables/large-tables.md#show-the-list-before-its-records) shows its frame and filters before the rows arrive.

The dialog of an action loads its code when the pointer presses its button or focus reaches it, and its data with the click. Charts, tables inside a page and the larger form controls load when the page has one, with a placeholder of the same size in their place.

A visit to a different URL focuses the heading and announces the title. Reloading the same URL preserves focus. Cross-origin links load a full document. See [Where a panel spends its time](../concepts/performance.md) for the costs of deferred data and page code.

## See also

- **How-to** [Keep large tables fast](../tables/large-tables.md)
- **How-to** [Compose sections, columns and tabs](../layouts/compose.md)
- **Reference** [Panel configuration](configuration.md)
- **Testing** [Browser tests](../testing/browser-tests.md)
