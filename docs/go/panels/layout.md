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

Give the order list room for customer names and totals while keeping the sign-in form narrow. The panel controls the outer frame. [Form layouts](../layouts/compose.md) respond to the space inside it.

## Cap the content’s width [#cap-the-contents-width]

Set the two limits independently. Shop centers ordinary pages in 72rem and account cards in 28rem. The top bar still fills the window.

::include[../../../go/examples/shop/docs/panels/layout/admin/panel.go#panels/layout/1]{meta='title="admin/panel.go"'}

The default for `MaxContentWidth` is `schema.Width7XL`. For `SimplePageMaxContentWidth` it's `schema.WidthSM`. Both setters take `schema.Width`.

| Width | Limit |
|---|---|
| `WidthSM` | 24rem |
| `WidthMD` | 28rem |
| `WidthLG` | 32rem |
| `WidthXL` | 36rem |
| `Width2XL` | 42rem |
| `Width3XL` | 48rem |
| `Width4XL` | 56rem |
| `Width5XL` | 64rem |
| `Width6XL` | 72rem |
| `Width7XL` | 80rem |
| `WidthFull` | Available space |

## Give one page its own width

Use `MaxContentWidth` on the orders resource to let the list use the full width. Register it alongside Customers because its form selects a customer.

::include[../../../go/examples/shop/docs/panels/layout/admin/orders.go#panels/layout/2]{meta='title="admin/orders.go"'}

Schema pages, record pages and registered custom pages also take `MaxContentWidth`. A grid inside a narrower card still uses the [card's width](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

`halogen.NewSidebar()` starts at 16rem, with the page beside it as a sheet, and collapses to a 3rem rail with a 0.5rem margin on each side. Change those with `Width` and `CollapsedWidth`. Supply CSS lengths. An empty string stops registration with `the sidebar's width "" isn't a CSS length: give one such as 18rem or 280px`.

Use `FullyCollapsible` to hide the rail or `WithoutCollapsing` to keep the desktop sidebar open. Below `Breakpoint` the sidebar opens over the content in either case. The window thresholds are `schema.ScreenSizeSM` (40rem), `ScreenSizeMD` (48rem), `ScreenSizeLG` (64rem, the default) and `ScreenSizeXL` (80rem). The React renderer docks the sidebar at 48rem or wider even with the smallest setting.

The toggle and Cmd+B or Ctrl+B change the collapsed state. A cookie carries that choice to the next page load.

## Fit narrow screens

Use `TopNavigation` to move links into the top bar. `WithoutNavigation` removes the navigation and `WithoutTopbar` removes the top bar.

Overflowing header actions move into **More**, with destructive actions last. Below 640 pixels a back link replaces the breadcrumb trail and dialogs open as bottom sheets. Wide tables scroll within the table region.

## Understand the first paint

The panel's root view draws the navigation this user may see with its icons, the top bar and placeholders for content. A [custom icon](icons.md#custom-shapes) has a placeholder until your asset module loads. The initial theme and sidebar state come from cookies. Account pages start with a card. A panel that calls `SSR` sends [the page itself](../deployment/server-rendering.md) in the shell's place.

The root view also links the [messages of the page's locale](../../shared/catalog.md#the-catalogs-module) and the code of the panel's pages, which it reads from the Vite manifest that the renderer's package embeds. Each link carries the response's CSP nonce:

- `modulepreload` links, before the bundle's script, hold the messages, what the script imports and the requested page with its layout, which the browser fetches beside the script. An error page has only the messages and the script's imports.
- `prefetch` links, after it, hold what the panel's other pages add, which the browser fetches when it's idle. The first visit from the login page to the dashboard, or from a list to a record, finds its code in the browser's cache.

## Visits between pages

Inertia keeps the layout mounted between visits. A pressed link responds immediately. After 300 milliseconds waiting for a different page, the layout marks the content busy, shows placeholders and announces **Loading**. Pagination, partial reloads and prefetched visits keep the current content. The list can draw its create page from data it already has.

A lazy table displays the header and filters before the rows arrive. An action's dialog loads its code when the pointer presses its button or focus reaches it, and its data with the click. Charts, tables inside a page and the larger form controls load when the page has one, and a placeholder of the same size holds their place.

On a change of URL, focus moves to the page heading and the renderer announces the title. A reload of the same URL keeps focus. A cross-origin link loads a document.

## See also

- How-to: [Brand the panel](branding.md)
- How-to: [Configure Content Security Policy](../deployment/csp.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
