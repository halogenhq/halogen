---
title: "Message catalog and translation keys"
description: Message-key grammar, placeholders, plural categories, locale selection, the module that carries a locale's messages and the shipped English catalog.
type: reference
related:
  - shared/javascript-core
  - shared/javascript-react
  - shared/accessibility
  - panels/languages
---

The message catalog maps stable keys to the words that the panel shows. Every word that a renderer or the server shows for Halogen itself is a key of it. The panel serves each locale's messages as a JavaScript module, which a page names in its shared `panel.catalogUrl` prop.

## Format

A catalog is a flat JSON object of strings. A key is one or more dot-separated segments of lowercase letters, digits and underscores, as `^[a-z0-9_]+(\.[a-z0-9_]+)*$` in the contract's `Catalog`. Nested objects aren't a catalog.

```json
{
  "values.true": "Yes",
  "values.false": "No",
  "controls.results.one": ":count result",
  "controls.results.other": ":count results"
}
```

The complete set of keys is [the English catalog](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json), which `@halogenhq/core/lang/en.json` exports, and both backends embed a copy of.

## Placeholders and plurals

A message names a value as `:name`, of letters, digits and underscores. A replacement is a string or a number. Both the server and the browser replace in one pass, so a placeholder inside a replacement stays as it is, and so does a placeholder that has no replacement.

A plural message is one key per CLDR plural category of its locale, `key.zero`, `key.one`, `key.two`, `key.few`, `key.many` and `key.other`, and `key.other` is always among them. Call it by its base key with a numeric `count`. The browser's translator returns a message under the base key itself if the catalog has one. Otherwise it takes the form of the category that `Intl.PluralRules` gives `count` in `panel.locale`, then `.other`, then the key itself. The server picks a form by the same CLDR rules, so both sides word a count alike.

## Locale and direction

Halogen ships English. An application's translations add a locale, or reword some of Halogen's messages, by their keys. A key that the English catalog has no message for fails the boot, but a translation may add the plural forms that its locale needs, such as `key.few`, to a family that English has. A key that a translation leaves out keeps its English message. [Translate a panel](../rust/panels/languages.md) covers how each edition registers them.

A requested tag without messages of its own takes its language's, as `vi-VN` takes `vi`'s. Tags compare without regard to case, and `_` stands for `-`.

`panel.locale` picks the messages. `panel.formattingLocale` writes numbers, amounts of money and dates, and `panel.timezone` gives the dates' zone. The three can differ. `layout.direction` is `ltr` or `rtl`, which core's `directionOf(t)` reads. Use logical start and end placement, so that navigation, notifications and your own content follow it.

## The catalog's module

`panel.catalogUrl` is a path under the panel's own, such as `/admin/lang/vi.js?id=3f2a9c41d07be586`. The module's default export is the `Catalog` of `panel.locale`: Halogen's English messages, under the application's translations for that locale. Its keys are sorted, so every instance of a deploy writes the same bytes and hashes them alike.

| Request | Response |
|---|---|
| The hash of the current messages as `id` | `200`, with `public, max-age=31536000, immutable` |
| Another `id`, or none | `200` with the current messages, and `no-cache` |
| A locale without messages | `404` |

Both `200` responses carry a weak `ETag` and `Vary: Accept-Encoding`, and a matching `If-None-Match` gets a `304`. A reworded message gives the module another URL, and an unchanged one stays in the browser's cache across deploys. A tab that was open during a deploy asks for the hash that it knows, and gets the messages of the deploy that answers.

The response is compressed and needs no session, so the login page reads the same module as the rest of the panel, and every tenant of a panel shares it. The document links it as its first `modulepreload`, with the request's [CSP nonce](renderer-contract.md#root-document).

The module holds Halogen's keys alone. An application's own catalog, and a plugin's, resolve on the server as the panel renders, so their words reach the page already in the request's locale.

## Browser translation

`translator(props)` takes a page's shared props and returns a typed function, `t`. In React, `useTranslator()` gives the one of the page that shows. The renderer loads the module before it renders the page, so both answer at once.

```tsx {title="resources/js/halogen/components/stock-status.tsx"}
import { useTranslator } from '@halogenhq/react';

export default function StockStatus({ available }: { available: boolean }) {
    const t = useTranslator();
    return <span>{t(available ? 'values.true' : 'values.false')}</span>;
}
```

`MessageKey` is the type of Halogen's keys, with a plural family under its base key. A key of your own doesn't type-check: give your component its words through its props, from the server, rather than cast a key to `MessageKey`.

A component's own test has no panel to load the module from. Register the messages at a URL of your choice:

```ts {title="vitest.setup.ts"}
import { registerCatalog } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';

registerCatalog('/lang/en.js', messages);
```

With `panel: { locale: 'en', catalogUrl: '/lang/en.js' }` in its props, `translator(props)` reads these messages.

## Key groups

The English catalog holds 1,071 keys, which the table counts by their first segment, each plural form apart. The catalog file gives each key's exact words and placeholders.

| Group | Keys |
|---|---|
| `actions` | 50 |
| `activity` | 41 |
| `ai` | 64 |
| `auth` | 150 |
| `bulk_actions` | 14 |
| `command_palette` | 12 |
| `controls` | 5 |
| `discussions` | 38 |
| `errors` | 30 |
| `exports` | 22 |
| `forms` | 226 |
| `global_search` | 4 |
| `imports` | 46 |
| `infolists` | 1 |
| `layout` | 19 |
| `mcp` | 2 |
| `network` | 4 |
| `notifications` | 14 |
| `oauth` | 25 |
| `pages` | 1 |
| `realtime` | 8 |
| `relation_managers` | 7 |
| `resources` | 27 |
| `saved_views` | 4 |
| `shortcuts` | 15 |
| `table` | 211 |
| `tenancy` | 8 |
| `uploads` | 1 |
| `values` | 3 |
| `widgets` | 19 |

## Overrides and compatibility

A translation replaces a message by its exact key. Keep every placeholder that the message has, since the control that shows it supplies them, and give a plural family its `.other` form. Translate the accessible names and announcements too, not only the visible buttons.

Every word that core and the renderer show is a key of this catalog, which their lint rules enforce. A key that the page's catalog lacks shows as the key itself, so a missing message shows rather than a word that no one chose.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
