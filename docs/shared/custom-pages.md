---
title: "Draw a custom page"
description: Render typed application page props inside the persistent panel layout with breadcrumbs and authorized header actions.
type: how-to
related:
  - shared/pages
  - shared/javascript-react
  - shared/asset-module-contract
prerequisites:
  - shared/schema
---

A custom page draws application content inside the panel shell. The server supplies its title, typed props and allowed header actions.

Declare its query, props, route and handlers as your language's [custom page guide](../rust/pages/custom-pages.md) shows. Generate the page's `.schema.json` and `.schema.d.ts`, and list its registry name in an asset module's pages manifest.

## Draw the page content

The generated `StockReportProps` describes application data nested under `props`. This example expects `lowStockCount`.

```tsx {title="resources/js/halogen/pages/stock-report.tsx"}
import type { CustomPage } from '@halogenhq/react';
import type { StockReportProps } from '../stock-report.schema';

const StockReport: CustomPage<StockReportProps> = ({ props }) => (
    <div className="rounded-lg border bg-card p-6">
        <output className="text-stat tabular-nums">
            {props.lowStockCount}
        </output>
    </div>
);

StockReport.layout = ({ title, maxContentWidth }) => ({
    title,
    maxContentWidth,
    breadcrumbs: [{ title }],
});

export default StockReport;
```

Supply a visible label for the count from the application's catalog when using this content in a store page. The panel draws the title and header; the content doesn't need a duplicate page heading.

## Configure the layout

`CustomPage<P>` accepts `CustomPageProps<P>`. Its optional `layout` callback returns `LayoutProps`, including title, heading, description, breadcrumbs, actions and maximum content width. Without a callback, the renderer uses the server's title and width.

Server `headerActions` follow the component's layout actions. They already reflect visibility and authorization. Keep their triggers in the panel header so the normal action modal, confirmation and request behavior still apply.

A custom-element page uses the same shell. Its properties are `pageTitle`, `maxContentWidth` and `props`; `halogen-layout` can change title and breadcrumbs. Header actions remain outside the element.

## Register the page

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('StockReport',
    () => import('./halogen/pages/stock-report'));
```

The name must match the server page's component and its manifest entry. Names starting with `Halogen/` are reserved. Page, component and element registrations can't share a name.

Build the generated module and compile the theme's utility classes:

```shell
npm run build:halogen
npm run build:theme
```

## Handle requests and partial props

Use the page's authorized server handlers for mutations. A component doesn't bypass their validation or policies. Keep the shared Inertia router and HTTP client through the import map.

A partial visit may omit data it didn't request. Retain data according to the page's delivery mode; explicit null is a value with its own meaning. Put record values inside the page's declared `props`, rather than adding undeclared top-level keys to `HostPageProps`.

## Verify navigation and failure states

Visit the page directly and through navigation. Check its title, breadcrumbs, content width, header-action modal and back navigation. Verify keyboard focus after visits and after closing actions.

A failed page loader shows an error inside the persistent layout. The sidebar stays available. A missing manifest entry is a server boot problem; a declared page whose module doesn't register its name is a browser registration problem.

## See also

- Reference: [Custom-page wire props](pages.md#custom-pages)
- Reference: [React page types](javascript-react.md#pages-and-data)
- Reference: [Asset modules](asset-module-contract.md)
- Testing: [Frontend conformance](frontend-conformance.md)
