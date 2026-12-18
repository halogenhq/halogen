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

Give the [panel's](index.md) pages a common width, and give a wide table more room where it needs it. The sidebar follows the window's width, while form layouts follow the width of their own containers.

## Cap the content’s width [#cap-the-contents-width]

Shop's `Panel()` caps the content at `schema.Width6XL` and the account pages' card at `schema.WidthMD`. It also sets an 18rem sidebar that docks from `schema.ScreenSizeMD`. Add these settings to the builder that registers your renderer.

::include[../../../go/examples/shop/docs/panels/layout/admin/panel.go#panels/layout/1]{meta='title="admin/panel.go"'}

The panel centers the content and lets the top bar span the window. `MaxContentWidth` defaults to `schema.Width7XL`. `SimplePageMaxContentWidth` sets the card's width on the account pages outside the panel's layout, such as the login and the password reset, and defaults to `schema.WidthSM`. Both take a `schema.Width`.

| `schema.Width` | Limit | `schema.Width` | Limit |
|---|---|---|---|
| `WidthSM` | 24rem | `Width4XL` | 56rem |
| `WidthMD` | 28rem | `Width5XL` | 64rem |
| `WidthLG` | 32rem | `Width6XL` | 72rem |
| `WidthXL` | 36rem | `Width7XL` | 80rem |
| `Width2XL` | 42rem | `WidthFull` | None |
| `Width3XL` | 48rem | | |

## Give one page its own width

Call `MaxContentWidth(schema.WidthFull)` on the orders resource to lift the cap on its pages. Register it beside the customers resource, since its form selects a customer.

::include[../../../go/examples/shop/docs/panels/layout/admin/orders.go#panels/layout/2]{meta='title="admin/orders.go"'}

Schema pages, record pages and custom pages take the same setter. A card inside the page can still limit the width that its content sees at a [grid breakpoint](../layouts/grid-and-flex.md#container-sizes).

## Set how the sidebar collapses

`halogen.NewSidebar()` is 16rem wide, and the page lies beside it as a sheet. It collapses to a 3rem rail of icons with a 0.5rem margin on each side, and below `schema.ScreenSizeLG` it opens over the page. The sidebar's `Width`, `CollapsedWidth` and `Breakpoint` change these. A width that isn't a CSS length fails the boot:

```text
the sidebar's width "18rem;" isn't a CSS length: give one such as 18rem or 280px
```

`FullyCollapsible` hides the closed sidebar entirely. `WithoutCollapsing` keeps it open on a wide screen, without its toggle, and keeps the overlay below the breakpoint. The toggle and `Cmd+B` or `Ctrl+B` open and close it, and a cookie keeps its state across visits.

The window's breakpoints are 40rem for `ScreenSizeSM`, 48rem for `ScreenSizeMD`, 64rem for `ScreenSizeLG` and 80rem for `ScreenSizeXL`. The React renderer docks the sidebar from `ScreenSizeMD` at the least, whatever the breakpoint.

## Fit narrow screens

Header actions that run out of room move into **More**, with destructive actions last. Tables scroll within their own region. Below 40rem, the breadcrumbs become one back link and dialogs open as bottom sheets.

For another arrangement, [choose a navigation position](navigation.md#choose-a-navigation-position) with `TopNavigation`, `WithoutNavigation` or `WithoutTopbar`.

## Understand the first paint

Before any script runs, the root view draws the navigation that the user may see, with its icons, the top bar and placeholders for the heading and the content. An [icon set's](icons.md#icon-sets) icon draws from its drawing, as a Lucide icon does, and a [custom icon](icons.md#custom-shapes) that your asset module registers keeps a placeholder until the module loads. The shell uses the saved theme and sidebar state. The login page draws a plain form that signs the user in without the bundle, and the other account pages draw a card's placeholder. The renderer takes over when its bundle loads. A panel that calls `SSR` sends [the page itself](../deployment/server-rendering.md) in the shell's place.

The root view links the [messages of the page's locale](../../shared/catalog.md#the-catalogs-module) and, from the Vite manifest that the renderer's package embeds, the code of the panel's pages, each link with the response's CSP nonce:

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
