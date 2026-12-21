---
title: Catalog and icons
description: Load translated messages, replace placeholders and resolve icon names to SVG drawings.
type: reference
related:
  - shared/pages
  - shared/javascript-core
  - shared/renderer-contract
---

Use `panel.locale` for interface text, `panel.formattingLocale` for formatted values and `panel.timezone` for dates and times.

## The catalog's module [#the-catalogs-module]

`panel.catalogUrl` points to a public ES module such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. Its default export maps dotted keys to strings. The server layers host overrides and locale messages over [English](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json). Core also ships [Vietnamese](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/vi.json).

| Request | Response |
|---|---|
| Matching content hash in `id` | `200`, public and immutable for one year |
| Missing or stale hash | `200`, current catalog with `no-cache` |
| Matching `If-None-Match` | `304` |
| Unknown locale | `404` |

Both successful bodies carry a weak `ETag` and `Vary: Accept-Encoding`. Preload the catalog first. Await `loadCatalog` before drawing. Concurrent loads share a promise and a later visit can retry a failure.

## Browser translation

Use `translator` with the page props. Give it the base key and named replacements. The exact key wins. A numeric `count` then selects the locale's plural category, followed by `.other`. A missing message displays its key. For example, `t('controls.results', { count: 1 })` reads `controls.results.one` in English and returns **1 result**.

Replace `:name` placeholders in one pass. Leave unknown placeholders intact. Set document direction from `layout.direction` with `directionOf`. Use `localeName` for language choices.

## Icons [#icons]

Read [IconAlias](https://github.com/halogenhq/halogen/blob/main/contract/v1/icons.schema.json) for the keys of `panel.icons`. Values are Lucide names in kebab-case or `custom:<name>`. Prefix an icon set's names with its ID and a hyphen.

| Place | Alias |
|---|---|
| Navigation and bell | `dashboardNavigationItem`, `sidebarGroupCollapseButton`, `topbarOpenDatabaseNotificationsButton` |
| User menu | `themeSwitcherLightButton`, `themeSwitcherDarkButton`, `themeSwitcherSystemButton`, `userMenuLogoutButton` |
| Table | `tablesSearchField`, `tablesFiltersTriggerButton` |
| Records | `createAction`, `viewAction`, `editAction`, `deleteAction`, `restoreAction`, `forceDeleteAction` |
| Relationships | `attachAction`, `detachAction`, `associateAction`, `dissociateAction` |
| Transfers | `exportAction`, `importAction` |

### Drawings

Cache `iconNodes` by full wire name as each prop arrives. The page, panel, menus, navigation groups, resource, widgets, notifications, JSON responses and flashed toasts can each carry drawings. Rows use `recordIconNodes`.

Prefer a supplied drawing. For a missing custom drawing, look up the name registered without `custom:` through `registerHalogenIcon` after hydration. Load missing Lucide drawings dynamically. Hide decorative icons from assistive technology and label icon-only controls.

### What a drawing holds

Each node lists tag and attribute pairs on a 24 by 24 grid.

```json
[["circle",{"cx":"12","cy":"12","r":"8"}]]
```

Use `circle`, `ellipse`, `line`, `path`, `polygon`, `polyline` or `rect`. Pass only [IconElement geometry and paint attributes](https://github.com/halogenhq/halogen/blob/main/contract/v1/icons.schema.json) as strings under their SVG names. Geometry includes `cx`, `cy`, `d`, `height`, `pathLength`, `points`, `r`, `rx`, `ry`, `transform`, `width`, `x`, `x1`, `x2`, `y`, `y1` and `y2`. Paint accepts `clip-rule`, `fill`, `fill-opacity`, `fill-rule`, `opacity`, `stroke`, `stroke-dasharray`, `stroke-dashoffset`, `stroke-linecap`, `stroke-linejoin`, `stroke-miterlimit`, `stroke-opacity` and `stroke-width`. Defaults are no fill, a two-unit `currentColor` stroke and round joins and caps. Reject scripts, links, event handlers and styles.
