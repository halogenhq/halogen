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

The message catalog maps stable keys to display strings. The panel serves each locale's messages as a JavaScript module, which a page names in its shared `panel.catalogUrl` prop.

## Format

Catalog keys match lowercase letters, digits and underscores in dot-separated segments. Values are strings; nested JSON objects aren't the catalog format.

```json
{
  "values.yes": "Yes",
  "values.no": "No",
  "controls.results.one": ":count result",
  "controls.results.other": ":count results"
}
```

This illustrates a catalog fragment. The complete built-in keys are in [the English catalog](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json), exported as `@halogenhq/core/lang/en.json`. Every renderer-facing built-in string belongs there.

## Placeholders and plurals

A `:name` placeholder takes a string or number replacement. Substitution runs once; placeholder-like text inside a replacement isn't expanded again. An unknown placeholder remains unchanged.

Plural keys have a CLDR category suffix, such as `.one` or `.other`. Every plural family includes `.other`. Call the base key with numeric `count`; the translator uses `Intl.PluralRules` for `panel.locale`, then falls back to `.other`. A direct base-key message takes precedence if supplied. If no message resolves, the translator returns the key.

## Locale and direction

Halogen supplies English messages. Application overrides supply another locale or reword selected messages. Host catalogs also name application labels. [Translate a panel](../rust/panels/languages.md) covers their server registration and boot checks.

Message selection uses `panel.locale`. Numbers and dates use `panel.formattingLocale`, and dates use the request's time zone. Those settings can differ. `layout.direction` selects the writing direction; use logical start and end placement so navigation, notification placement and custom content follow it.

## The catalog's module

`panel.catalogUrl` is a path on the panel's own origin, such as `/admin/lang/es.js?id=3f2a9c41d07be586`. The module's default export is the whole catalog of the page's locale: Halogen's English messages with the application's on top.

| Request | Response |
|---|---|
| The URL that the page names | The messages, `public, max-age=31536000, immutable` |
| Another `?id=`, or none | The current messages, `no-cache`, with an `ETag` |
| A locale without messages | `404` |

The `id` is a hash of the content, so a reworded message gives the module another URL and an unchanged one stays in the browser's cache across deploys. A tab that was open during a deploy asks for the hash that it knows, and gets the messages of the deploy that answers.

The response is compressed and needs no session, so the login page reads the same module as the rest of the panel. Every tenant of a panel shares it. The document preloads it with the request's [CSP nonce](renderer-contract.md#root-document), and the panel's `script-src` needs no source for it.

## Browser translation

`translator(props)` takes a page's shared props and returns a typed function. In React, `useTranslator()` does it for the page that shows. The renderer loads the module before the page renders, so both answer at once. Custom application strings need their own catalog data; don't cast arbitrary keys to `MessageKey` to bypass the built-in catalog.

```tsx {title="resources/js/halogen/components/stock-status.tsx"}
import { useTranslator } from '@halogenhq/react';

export default function StockStatus({ available }: { available: boolean }) {
    const t = useTranslator();
    return <span>{t(available ? 'values.yes' : 'values.no')}</span>;
}
```

A component's own test has no panel to load the module from. Register messages at a URL of your choice, and name it in the props of the page:

```ts {title="vitest.setup.ts"}
import { registerCatalog } from '@halogenhq/core';
import messages from '@halogenhq/core/lang/en.json';

registerCatalog('/lang/en.js', messages);
```

With `panel: { locale: 'en', catalogUrl: '/lang/en.js' }` in the props, `translator(props)` reads these messages.

## Key groups

The table counts the keys in the repository's English catalog, including individual plural forms. The catalog file supplies the exact text and placeholder names for each key.

| Group | Keys |
|---|---|
| `actions` | 49 |
| `activity` | 35 |
| `ai` | 55 |
| `auth` | 146 |
| `bulk_actions` | 14 |
| `command_palette` | 12 |
| `controls` | 5 |
| `discussions` | 38 |
| `errors` | 30 |
| `exports` | 22 |
| `forms` | 219 |
| `global_search` | 4 |
| `imports` | 40 |
| `infolists` | 1 |
| `layout` | 19 |
| `mcp` | 6 |
| `network` | 4 |
| `notifications` | 14 |
| `oauth` | 17 |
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

An override replaces a message by its exact key. Preserve every placeholder the surrounding control supplies and the plural family's `.other` form. A translation must also preserve accessible labels and announcements, not only visible buttons.

Catalogs are a wire extension map of string values, while the renderer's built-in key set is typed and string-linted. Review additions alongside the control that uses them; a string that the page's catalog lacks shows its key instead of silently inventing wording.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
