---
title: "Message catalog and translation keys"
description: Look up the built-in interface catalogs, use plural forms and placeholders, and load a panel's translated messages.
type: reference
related:
  - panels/languages
  - shared/javascript-core
  - shared/javascript-react
  - shared/accessibility
---

Both backends embed English and Vietnamese. The panel selects a language for each request and merges the host's [interface overrides](../rust/panels/languages.md) into its messages. Official plugins supply both languages too.

| Language | Source | Package export |
|---|---|---|
| English (`en`) | [en.json](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json) | `@halogenhq/core/lang/en.json` |
| Vietnamese (`vi`) | [vi.json](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/vi.json) | `@halogenhq/core/lang/vi.json` |

## Format

English defines the interface keys and fallback text. A catalog is a flat JSON object of strings. The contract's `Catalog` accepts keys matching `^[a-z0-9_]+(\.[a-z0-9_]+)*$`. Use dots to separate segments. Nested objects fail validation.

```json
{
  "values.true": "Yes",
  "values.false": "No",
  "controls.results.one": ":count result",
  "controls.results.other": ":count results"
}
```

## Placeholders and plurals

A colon followed by letters, digits or underscores marks a placeholder. The browser and server replace matching names with strings or numbers in one pass. Unmatched placeholders stay visible. A replacement containing `:name` keeps that text.

Pass a numeric `count` with the base key. Calling `controls.results` with `1` gives **1 result** in English and **1 kết quả** in Vietnamese.

The browser checks the base key first. Otherwise it picks a suffix with `Intl.PluralRules` for `panel.locale`. The server uses the same CLDR categories. Every counted message needs `.other`, which covers missing categories. Vietnamese uses it for every count. Other possible suffixes are `.zero`, `.one`, `.two`, `.few` and `.many`.

## Locale and direction

Tags ignore case and treat `_` as `-`. If a regional tag lacks a catalog, Halogen tries its language. For example, `vi-VN` selects `vi`.

| Setting | Controls |
|---|---|
| `panel.locale` | Interface text and plural rules |
| `panel.formattingLocale` | Number, currency and date formats |
| `panel.timezone` | Time zone for dates and times |
| `layout.direction` | Reading direction in the catalog, `ltr` or `rtl` |

Read the direction with `directionOf(t)`. Use logical start and end alignment to follow the document direction.

## The catalog's module

The browser reads one module at `panel.catalogUrl`, for example `/admin/lang/vi.js?id=3f2a9c41d07be586`. Its default export contains the panel's merged interface messages. Application and plugin labels arrive separately in page props after the server translates them.

The server sorts keys so each instance produces the same bytes and hash. A message change gives the module a different URL. An open tab requesting a stale URL receives the serving instance's messages.

| Request | Response |
|---|---|
| Current hash in `id` | `200` with `public, max-age=31536000, immutable` |
| Different hash or no `id` | `200` with the current messages and `no-cache` |
| Unknown locale | `404` |

Both successful responses include a weak `ETag` and `Vary: Accept-Encoding`. A matching `If-None-Match` gives `304`. The login page and all tenants share the compressed module. It needs no session. The first `modulepreload` link carries the request's [CSP nonce](renderer-contract.md#root-document).

## Browser translation

The renderer loads the module before drawing the page. Call `translator(props)` with the shared props for a typed translation function. A React component can use `useTranslator()`.

```tsx {title="resources/js/halogen/components/stock-status.tsx"}
import { useTranslator } from '@halogenhq/react';

export default function StockStatus({ available }: { available: boolean }) {
    const t = useTranslator();
    return <span>{t(available ? 'values.true' : 'values.false')}</span>;
}
```

`MessageKey` includes each plural family's base key. Pass application labels through props. For a component test, register the catalog at the URL in the test's `panel.catalogUrl` and set `panel.locale` to `vi`.

```ts {title="vitest.setup.ts"}
import { registerCatalog } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/vi.json';

registerCatalog('/lang/vi.js', messages);
```

## Key groups

The English catalog contains 1,307 keys when each plural form counts separately. The first segment identifies the group.

| Group | Keys |
|---|---|
| `actions` | 53 |
| `activity` | 41 |
| `ai` | 66 |
| `assistant` | 92 |
| `auth` | 150 |
| `bulk_actions` | 14 |
| `command_palette` | 13 |
| `controls` | 5 |
| `discussions` | 38 |
| `errors` | 32 |
| `exports` | 22 |
| `forms` | 235 |
| `global_search` | 4 |
| `imports` | 46 |
| `infolists` | 1 |
| `layout` | 20 |
| `mcp` | 2 |
| `network` | 4 |
| `notifications` | 14 |
| `oauth` | 25 |
| `pages` | 1 |
| `realtime` | 8 |
| `relation_managers` | 7 |
| `resources` | 27 |
| `saved_views` | 4 |
| `screens` | 24 |
| `shortcuts` | 15 |
| `table` | 213 |
| `tenancy` | 8 |
| `uploads` | 1 |
| `validation` | 95 |
| `values` | 3 |
| `widgets` | 24 |

## Overrides and compatibility

A host can replace one message at a time. Omitted keys keep the locale's translation or fall back to English. Preserve each placeholder and include accessible names and announcements when translating a language.

At boot Halogen rejects unknown interface keys. A host may add plural categories to an existing family, its column names under `validation.attributes.*` and its own [activity log events](../rust/resources/activity-log.md#record-background-work) under `activity.event.*`. Every language in a registered application or plugin catalog must cover its declared keys.

When the loaded module has neither the message nor its fallback form, the browser displays the key.

## See also

- [Declarations and renderers](../rust/concepts/schema-and-renderers.md) (explanation)
- [Implement a renderer](write-a-renderer.md) (how-to)
- [Frontend conformance](frontend-conformance.md) (testing)
