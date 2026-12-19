---
title: "Message catalog and translation keys"
description: Find English and Vietnamese interface messages, use placeholders and plural forms, and load the catalog for a page.
type: reference
related:
  - shared/javascript-core
  - shared/javascript-react
  - shared/accessibility
  - panels/languages
---

Halogen maintains two official locales, English (`en`) and Vietnamese (`vi`). Core and every official plugin ship complete translations for both. A host can [add languages or override individual messages](../rust/panels/languages.md) through its own catalog.

## Format

A catalog maps stable keys to strings in a flat JSON object. Keys consist of lowercase letters, digits and underscores in segments separated by dots. The contract's `Catalog` accepts `^[a-z0-9_]+(\.[a-z0-9_]+)*$`. Nested objects fail validation.

```json
{
  "values.true": "Yes",
  "values.false": "No",
  "controls.results.one": ":count result",
  "controls.results.other": ":count results"
}
```

The [English catalog](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json) defines the interface keys and fallback text. Both backends embed it. The package exports it as `@halogenhq/core/lang/en.json`. The [Vietnamese messages](https://github.com/halogenhq/halogen/blob/main/rust/examples/demo/resources/lang/halogen/vi.json) use the same keys, with plural forms appropriate to Vietnamese.

## Placeholders and plurals

A placeholder begins with `:` followed by letters, digits or underscores. The browser and server substitute strings and numbers in one pass. They leave unmatched placeholders intact and never expand placeholders inside a replacement.

Call a counted message by its base key with a numeric `count`. For example, `controls.results` with a count of 1 gives **1 result** in English and **1 kết quả** in Vietnamese.

The browser looks for the base key first. Otherwise `Intl.PluralRules` selects the CLDR category for `panel.locale`. Possible suffixes are `.zero`, `.one`, `.two`, `.few`, `.many` and `.other`. The server uses the same plural rules. Every family needs `.other`, which also covers a missing category. Vietnamese uses it for every count.

## Locale and direction

The panel matches tags without regard to case and treats `_` as `-`. A regional tag without its own messages uses its language's catalog. For example, `vi-VN` uses `vi`.

| Setting | Controls |
|---|---|
| `panel.locale` | Interface messages and plural rules |
| `panel.formattingLocale` | Number, currency and date formatting |
| `panel.timezone` | The time zone for dates and times |
| `layout.direction` | The catalog message that sets `ltr` or `rtl` |

Core reads the direction with `directionOf(t)`. Use logical start and end alignment so controls follow the document's direction.

## The catalog's module

`panel.catalogUrl` names a module under the panel's path, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. Its default export is the merged `Catalog` for `panel.locale`. The server sorts the keys so each instance produces identical bytes and the same content hash.

| Request | Response |
|---|---|
| Current hash in `id` | `200` with `public, max-age=31536000, immutable` |
| Another hash or no `id` | `200` with the current messages and `no-cache` |
| Locale without messages | `404` |

Both successful responses carry a weak `ETag` and `Vary: Accept-Encoding`. A matching `If-None-Match` gives `304`. Changing a message changes the URL. An open tab requesting a stale URL receives the serving instance's messages.

The compressed module needs no session. The login page and every tenant share it. The document's first `modulepreload` links to it with the request's [CSP nonce](renderer-contract.md#root-document).

The module contains Halogen's interface keys. Application and plugin labels arrive in the page's props, translated on the server.

## Browser translation

The renderer loads the module before drawing the page. Pass shared props to `translator(props)` to get a typed translation function. In React, `useTranslator()` reads the active page.

```tsx {title="resources/js/halogen/components/stock-status.tsx"}
import { useTranslator } from '@halogenhq/react';

export default function StockStatus({ available }: { available: boolean }) {
    const t = useTranslator();
    return <span>{t(available ? 'values.true' : 'values.false')}</span>;
}
```

`MessageKey` includes the base key of each plural family. Pass a component's own labels through props. A component test can register its catalog at a local URL.

```ts {title="vitest.setup.ts"}
import { registerCatalog } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';

registerCatalog('/lang/en.js', messages);
```

With `panel: { locale: 'en', catalogUrl: '/lang/en.js' }` in the test props, `translator(props)` reads those messages.

## Key groups

The English catalog has 1,307 keys, counting each plural form separately. The table groups keys by their first segment.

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

A host can translate interface messages one at a time. An omitted message keeps its English text. Preserve each placeholder and translate accessible names and announcements along with visible labels.

At boot Halogen rejects unknown message keys. A translation may add plural categories to an existing family or name a column under `validation.attributes.*`. The boot check also verifies every declared key in each locale a registered application or plugin catalog supplies.

If the browser can't find a message or its fallback form in the loaded module, it shows the key.

## See also

- [Declarations and renderers](../rust/concepts/schema-and-renderers.md) (explanation)
- [Implement a renderer](write-a-renderer.md) (how-to)
- [Frontend conformance](frontend-conformance.md) (testing)
