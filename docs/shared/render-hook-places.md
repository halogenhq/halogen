---
title: "Render hook places"
description: All render-hook wire places, component props, resource and page scopes, computed props per page and guest visibility.
type: reference
related:
  - shared/element-contract
  - shared/pages
  - shared/custom-components
---

Render hooks place application content inside the panel's layout without replacing its pages. The wire names each place by a camelCase string, and the server's registration chooses the component that renders there.

## Places

The shell's and the pages' places:

| Wire place | Position |
|---|---|
| `headEnd` | In the document's `<head>`, which takes the `<meta>`, `<link>` and `<title>` that the component renders, on every page. |
| `bodyEnd` | The end of the document's body, on every page, such as a support chat. |
| `loginFormBefore` | Above the login form. |
| `loginFormAfter` | Below the login form, such as a link to single sign-on. |
| `requestPasswordResetFormBefore` | Above the form that asks for the email address whose password to reset. |
| `requestPasswordResetFormAfter` | Below the form that asks for the email address whose password to reset. |
| `resetPasswordFormBefore` | Above the form that sets a replacement password. |
| `resetPasswordFormAfter` | Below the form that sets a replacement password. |
| `sidebarNavStart` | The start of the sidebar's navigation. |
| `sidebarNavEnd` | The end of the sidebar's navigation. |
| `userMenuBefore` | Above the user menu, at the foot of the sidebar. |
| `userMenuAfter` | Below the user menu. |
| `userMenuItemsBefore` | Inside the user menu, above its items, as a group of the menu of its own. |
| `userMenuItemsAfter` | Inside the user menu, below its items and above its appearance and language choices, as a group of the menu of its own. |
| `topbarStart` | The start of the bar above each page, before its breadcrumbs. |
| `topbarEnd` | The end of the bar above each page, after its search and its bell. |
| `tenantMenuBefore` | Before the tenant menu, at the top of the sidebar of a panel with tenants. |
| `tenantMenuAfter` | After the tenant menu. |
| `tenantMenuItemsBefore` | Inside the tenant menu, above its tenants. |
| `tenantMenuItemsAfter` | Inside the tenant menu, below its items and above the registration of a tenant. |
| `globalSearchBefore` | Before the global search. |
| `globalSearchAfter` | After the global search. |
| `contentBefore` | Above each page's heading. |
| `contentAfter` | Below each page's content. |
| `pageHeaderHeadingBefore` | Above the page's heading, inside its header, after the breadcrumbs. |
| `pageHeaderHeadingAfter` | Below the page's heading and its description, such as a banner about the record. |
| `pageHeaderActionsBefore` | Before the actions of the page's header. |
| `pageHeaderActionsAfter` | After the actions of the page's header. |
| `pageHeaderWidgetsBefore` | Above the widgets at the top of a page. |
| `pageHeaderWidgetsAfter` | Below the widgets at the top of a page. |
| `pageFooterWidgetsBefore` | Above the widgets at the foot of a page. |
| `pageFooterWidgetsAfter` | Below the widgets at the foot of a page. |
| `subNavigationBefore` | Before the sub-navigation of a record's or a cluster's pages. |
| `subNavigationAfter` | After the sub-navigation. |
| `listRecordsTabsStart` | The start of a list's tabs. |
| `listRecordsTabsEnd` | The end of a list's tabs. |
| `listRecordsTableBefore` | Above a list's table. |
| `listRecordsTableAfter` | Below a list's table. |
| `relationManagerBefore` | Above the relation managers of a record's page. |
| `relationManagerAfter` | Below the relation managers. |

The places of the parts that a page holds, wherever the part renders:

| Wire place | Position |
|---|---|
| `tableToolbarStart` | The start of a table's toolbar, before its search. |
| `tableToolbarEnd` | The end of a table's toolbar, after its Filters and View buttons. |
| `tableEmptyStateEnd` | The end of a table's empty state, below its heading, its description and its actions, such as a link to import records. |
| `tableRecordActionsBefore` | Before each row's actions, once per row: the component receives the row's record's route key as `recordKey` beside its props. |
| `tableRecordActionsAfter` | After each row's actions, once per row, with the row's record's route key as `recordKey`. |
| `formStart` | The start of the form of a resource's create or edit page or of a schema page, above its fields. |
| `formEnd` | The end of the form, below its fields and above its buttons. |
| `actionModalContentBefore` | Above an action modal's content and form, below its heading. |
| `actionModalContentAfter` | Below an action modal's form, above its buttons. |
| `tableWidgetStart` | The start of a table widget, above its heading and its table. |
| `tableWidgetEnd` | The end of a table widget, below its table. |

The renderer draws only the places that the page's layout has. Sidebar places don't appear in a layout with top navigation. Widget-region hooks surround the region even when it holds no widget. The list's table hooks belong to a resource's list, and its tab hooks to the activity list too. The relation manager hooks surround the managers on edit and View pages.

A table's hooks render in every table of the page: a resource's list, a relation manager's table and a table widget's. The toolbar's hooks hide while records are selected, since the selection bar takes the toolbar's row. The menus' item hooks render once the menu opens; the user menu holds each hook's components in a group of the menu of its own, after which a separator follows.

## Registration shape

`panel.renderHooks` holds entries with the required `hook`, `component` and `props`. The optional `resources` and `pages` narrow where they render, and the optional `propsKey` names computed props.

```json
{
  "hook": "pageHeaderHeadingAfter",
  "component": "ProductSales",
  "props": null,
  "propsKey": "0",
  "resources": ["products"],
  "pages": ["Halogen/Resources/Edit"]
}
```

The component receives `RenderHookProps<P>`: the value under `props`, and in a row's hook the row's record's route key as `recordKey`. It registers through the same component registry as a custom field or widget, and a custom element receives each as a property.

```ts
import type { RenderHookProps } from '@halogenhq/core';

type OrderLinesProps = RenderHookProps<{ label: string }>;
// { props: { label: 'Order lines' }, recordKey: '42' }
```

## Scopes

Empty resource and page filters match every page. Several resources form a set, and several page components another; when both are set, both must match. Resource slugs name registered resources, and page filters use the [built-in component names](pages.md#page-components).

Scopes decide where the browser draws a component. They aren't authorization: give sensitive data a visibility ability in the server's registration ([Insert content with render hooks](../rust/extending/render-hooks.md)).

## Fixed and computed props

Fixed props travel in the registration. A computed registration has `props: null` and a `propsKey`; a page that shows it asks for the optional shared prop `renderHookProps` once the component scrolls into view, and reads the value at that key. Don't treat the `null` placeholder as the computed result.

The server computes the props for the user on the page that asks for them. A resource's page names its resource's slug, and a record's edit, View, record and relation pages name the record's key, once the page read the record under its policy; the server's callback receives both. A registration scoped to resources has its props computed on those resources' pages alone, and `renderHookProps` leaves its key out elsewhere. Page filters apply in the browser.

The values in `renderHookProps` are an extension point of the application's data: their shape belongs to the hook component's own props contract.

## Guests and document content

Fixed content in the document's places and the guest forms' places renders for guests. Computed props and registrations behind an ability render for logged-in users. Treat fixed guest props as public data.

`headEnd` takes document metadata, links and titles rather than body content. A component that creates styles or scripts keeps the request's CSP nonce. Content in `bodyEnd`, such as a support widget, releases its subscriptions when it unmounts.

## See also

- How-to: [Build custom components](custom-components.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](write-a-renderer.md#frontend-conformance)
