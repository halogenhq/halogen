---
title: "Render hook places"
description: All render-hook wire places, component props, resource and page scopes and guest visibility.
type: reference
related:
  - shared/asset-module-contract
  - shared/pages
  - shared/custom-components
---

Render hooks place application content inside the panel's layout without replacing its pages. The wire identifies each place by a camelCase string.

## Places

| Wire place | Position |
|---|---|
| `headEnd` | In the document's `<head>`, which takes the `<meta>`, `<link>` and `<title>` that the component renders, on every page. |
| `bodyEnd` | The end of the document's body, on every page, such as a support chat. |
| `loginFormBefore` | Above the login form. |
| `loginFormAfter` | Below the login form, such as a link to single sign-on. |
| `requestPasswordResetFormBefore` | Above the form that asks for the login whose password to reset. |
| `requestPasswordResetFormAfter` | Below the form that asks for the login whose password to reset. |
| `resetPasswordFormBefore` | Above the form that sets a replacement password. |
| `resetPasswordFormAfter` | Below the form that sets a replacement password. |
| `sidebarNavStart` | The start of the sidebar's navigation. |
| `sidebarNavEnd` | The end of the sidebar's navigation. |
| `userMenuBefore` | Above the user menu, at the foot of the sidebar. |
| `userMenuAfter` | Below the user menu. |
| `topbarStart` | The start of the bar above each page, before its breadcrumbs. |
| `topbarEnd` | The end of the bar above each page, after its search and its bell. |
| `tenantMenuBefore` | Before the tenant menu, at the top of the sidebar of a panel with tenants. |
| `tenantMenuAfter` | After the tenant menu. |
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

The renderer only draws places present in the page's layout. Sidebar places don't appear in top-navigation layouts. Widget-region hooks surround the region even when it contains no widget. List table hooks belong to resource lists; list tab hooks also serve the activity list. Relation manager hooks surround the manager region on Edit and View pages.

## Registration shape

`panel.renderHooks` contains entries with required `hook`, `component` and `props`. Optional `resources` and `pages` narrow where they render. Optional `propsKey` identifies computed props.

```json
{
  "hook": "sidebarNavEnd",
  "component": "StockNotice",
  "props": { "lowStockCount": 4 },
  "resources": ["products"],
  "pages": ["Halogen/Resources/Index"]
}
```

The component receives `RenderHookProps<P>`, with the supplied value under `props`. It registers through the same component registry as a custom field or widget.

## Scopes

Empty resource and page filters match all. Multiple resources form a set; multiple page components form another set. When both sets are nonempty, both must match. Resource slugs refer to registered resources, and page filters use the [built-in component names](pages.md#page-components).

Scopes control browser placement. They aren't authorization. The server computes every visible registration's requested props regardless of placement scopes, so sensitive data requires a visibility ability in the [server registration](../rust/extending/render-hooks.md).

## Fixed and computed props

Fixed props travel in the registration. A computed registration supplies `props: null` and `propsKey`; a page that displays it requests the optional shared `renderHookProps` map. Read the value at that key rather than treating the null placeholder as the computed result.

The values in `renderHookProps` are an explicit application-data extension point. Their shape belongs to the hook component's own props contract.

## Guests and document content

Fixed content in document and guest-form places can render for guests. Computed props and ability-protected registrations render for signed-in users. Treat fixed guest props as public data.

`headEnd` accepts document metadata, links and titles rather than arbitrary body content. Components creating styles or scripts must preserve the request's CSP nonce. Content in `bodyEnd`, such as a support widget, must release subscriptions when it unmounts.

## See also

- How-to: [Build custom components](custom-components.md)
- Reference: [Core JavaScript exports](javascript-core.md)
- Testing: [Frontend conformance](frontend-conformance.md)
