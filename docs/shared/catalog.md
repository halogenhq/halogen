---
title: "Message catalog and translation keys"
description: Message-key grammar, placeholders, plural categories, locale selection and the shipped English catalog.
type: reference
related:
  - shared/javascript-core
  - shared/javascript-react
  - shared/accessibility
  - panels/languages
---

The message catalog maps stable keys to display strings. A request supplies its resolved messages as the shared `translations` prop.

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

## Browser translation

`translator({ panel, translations })` returns a typed function. In React, `useTranslator()` reads those props for you. Custom application strings need their own catalog data; don't cast arbitrary keys to `MessageKey` to bypass the built-in catalog.

```tsx {title="resources/js/halogen/components/stock-status.tsx"}
import { useTranslator } from '@halogenhq/react';

export default function StockStatus({ available }: { available: boolean }) {
    const t = useTranslator();
    return <span>{t(available ? 'values.yes' : 'values.no')}</span>;
}
```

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

Catalogs are a wire extension map of string values, while the renderer's built-in key set is typed and string-linted. Review additions alongside the control that uses them; a string missing from the page's translations falls back to its key instead of silently inventing wording.

## See also

- Explanation: [Declarations and renderers](../rust/concepts/schema-and-renderers.md)
- How-to: [Implement a renderer](write-a-renderer.md)
- Testing: [Frontend conformance](frontend-conformance.md)
