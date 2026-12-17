---
title: "Set content widths and navigation layout"
description: Set the panel’s page and account widths, choose a sidebar breakpoint and let wide order tables use the available space.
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

Shop's `Panel()` uses `schema.Width6XL` for content and `schema.WidthMD` for account cards. It also sets an 18rem sidebar that docks at `schema.ScreenSizeMD`. Add these options to the builder that registers your renderer.

::include[../../../go/examples/shop/docs/panels/layout/admin/panel.go#panels/layout/1]{meta='title="admin/panel.go"'}

The panel centers the content and lets the top bar fill the window. `MaxContentWidth` defaults to `schema.Width7XL`, and `SimplePageMaxContentWidth` to `schema.WidthSM`. Both take a `schema.Width`.

| `schema.Width` | Limit | `schema.Width` | Limit |
|---|---|---|---|
| `WidthSM` | 24rem | `Width4XL` | 56rem |
| `WidthMD` | 28rem | `Width5XL` | 64rem |
| `WidthLG` | 32rem | `Width6XL` | 72rem |
| `WidthXL` | 36rem | `Width7XL` | 80rem |
| `Width2XL` | 42rem | `WidthFull` | None |
| `Width3XL` | 48rem | | |

## Give one page its own width

Call `MaxContentWidth(schema.WidthFull)` on the orders resource to remove the cap on its pages. Register it beside Customers, since its form selects a customer.

::include[../../../go/examples/shop/docs/panels/layout/admin/orders.go#panels/layout/2]{meta='title="admin/orders.go"'}

Schema pages, record pages and custom pages take the same setter. An inner card can still limit the width available at a [grid breakpoint](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

`halogen.NewSidebar()` is 16rem wide, and the page lies beside it as a sheet. It collapses to a 3rem icon rail with a 0.5rem margin on each side and opens as an overlay below `schema.ScreenSizeLG`. Change these settings with the sidebar's `Width`, `CollapsedWidth` and `Breakpoint`. A width that isn't a CSS length stops the boot:

```text
the sidebar's width "" isn't a CSS length: give one such as 18rem or 280px
```

Use `FullyCollapsible` to hide the closed sidebar. Use `WithoutCollapsing` to keep it open on desktop and retain the mobile overlay. The toggle and `Cmd+B` / `Ctrl+B` change the state. A cookie preserves it across visits.

The window thresholds are 40rem for `ScreenSizeSM`, 48rem for `ScreenSizeMD`, 64rem for `ScreenSizeLG` and 80rem for `ScreenSizeXL`. The React renderer waits until at least `ScreenSizeMD` to dock.

## Fit narrow screens

Header actions that run out of room move into **More**, with destructive actions last. Tables scroll within their own region. Below 640 pixels, breadcrumbs become one back link and dialogs open as bottom sheets.

For a different arrangement, [choose a navigation position](navigation.md#choose-a-navigation-position) with `TopNavigation`, `WithoutNavigation` or `WithoutTopbar`.

## Understand the first paint

Before scripts run, the server draws the authorized navigation with its icons, the top bar and placeholders for the heading and content. An [icon set's](icons.md#icon-sets) icon draws from its drawing, as a Lucide icon does, and a [custom icon](icons.md#custom-shapes) that your asset module registers has a placeholder until the module loads. It uses the saved theme and sidebar state. Account pages get a card placeholder. The renderer takes over when its bundle loads. A panel that calls `SSR` sends [the page itself](../deployment/server-rendering.md) in the shell's place.

The root view links the [messages of the page's locale](../../shared/catalog.md#the-catalogs-module) and, from the Vite manifest that the renderer's package embeds, the code of the panel's pages, each link with the response's CSP nonce. `modulepreload` links, before the bundle's script, let the browser fetch the messages and the visited page with its layout beside the script. `prefetch` links, after it, name what the panel's other pages add, which the browser fetches when it's idle. So the first visit from the login page to the dashboard, or from a list to a record, finds its code in the browser's cache. An error page preloads only the messages and the bundle's own chunks.

## Visits between pages

Inertia keeps the layout mounted as it replaces page props. A link shows a pressed state immediately. If a visit to another page takes over 300 milliseconds, placeholders replace the outgoing page. The layout marks the content busy and announces **Loading**.

Pagination, partial reloads and prefetched visits leave the content in place. A list can draw its create form immediately from the schema it holds. A [lazy table](../tables/large-tables.md#show-the-list-before-its-records) shows its frame and filters before the rows arrive.

The dialog of an action loads its code when the pointer presses its button or focus reaches it, and its data with the click. Charts, tables inside a page and the larger form controls load when the page has one, with a placeholder of the same size in their place.

A visit to a different URL focuses the heading and announces the title. Reloading the same URL preserves focus. Cross-origin links load a full document. See [Where a panel spends its time](../concepts/performance.md) for the costs of deferred data and page code.

## See also

- How-to: [Keep large tables fast](../tables/large-tables.md)
- How-to: [Compose sections, columns and tabs](../layouts/compose.md)
- Reference: [Panel configuration](configuration.md)
- Testing: [Test in a browser](../testing/browser-tests.md)
