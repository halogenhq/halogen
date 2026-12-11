---
title: Translation keys
description: Message catalog format, translation registration, key groups and frontend translation helpers.
type: reference
related:
  - panels/languages
  - panels/accessibility
  - reference/javascript
  - reference/boot-errors
---

Halogen's message catalog supplies the labels, toasts, errors and announcements that the server and the renderer show.

## The format

Halogen's English catalog is [`packages/core/lang/en.json`](https://github.com/halogenhq/halogen/blob/main/packages/core/lang/en.json), a flat object of message keys and strings. `@halogenhq/core` ships it as `@halogenhq/core/lang/en.json`, and the `halogen` crate embeds a copy of it:

```json {title="packages/core/lang/en.json"}
{
    "resources.created": "Created.",
    "resources.saved": "Saved.",
    "layout.back": "Back to :title",
    "auth.throttled.one": "Too many attempts. Try again in :count second.",
    "auth.throttled.other": "Too many attempts. Try again in :count seconds."
}
```

Keys use dot-separated groups and snake-case names. A placeholder such as `:title` receives a value when the message is rendered. Counted messages carry a suffix for each CLDR plural category, such as `.one` and `.other`, and the renderer chooses between them with `Intl.PluralRules`. Counted messages on the server select `one` for 1 and `other` for every other count.

`layout.direction` sets the document's direction to `ltr` or `rtl`. Application labels belong to your code or to [your own catalog](../panels/languages.md).

## Translate or reword

Register messages with `Panel::translations(locale, json)`. The `en` locale replaces English wording, and any other locale supplies translations, with missing keys falling back to English. `Panel::locale` chooses the panel's message locale:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::User;

pub fn panel() -> Panel<User> {
    crate::admin::panel()
        .translations("en", r#"{ "resources.created": "Added." }"#)
        .translations("vi", r#"{ "resources.created": "Đã tạo." }"#)
        .locale("vi")
}
# fn main() {}
```

The [boot check](boot-errors.md) rejects a key outside Halogen's catalog and a panel locale with no matching messages. Invalid JSON and values other than strings fail the check too. [Boot checks and errors](boot-errors.md#languages-and-time-zones) lists the diagnostics.

## The groups

| Group | Keys | Holds |
|---|---|---|
| `actions` | 50 | The built-in actions' labels, confirmations, toasts and undo: **New**, **Edit**, **Delete**, **Cancel**, "Undone." |
| `activity` | 32 | The activity log's page and a View page's timeline |
| `ai` | 55 | Personal access tokens, connected clients and AI access controls |
| `auth` | 146 | The login, password reset, registration, verification, email change, impersonation, password confirmation and multi-factor pages, and their throttles |
| `bulk_actions` | 14 | A bulk run's outcome: "Deleted :deleted, skipped :skipped." |
| `command_palette` | 9 | The command palette: its placeholder, sections and empty state |
| `controls` | 3 | What controls announce: "Loading", ":count results" |
| `discussions` | 38 | Discussions on records and pages |
| `errors` | 26 | Error pages and the toasts of failed requests: "Forbidden", "Not found", "Expired" |
| `exports` | 22 | The export dialog and its notifications |
| `forms` | 217 | Fields, layouts, uploads, editors, repeaters and builders: their buttons, hints and announcements |
| `global_search` | 4 | The global search's states |
| `imports` | 34 | The import dialog and its notifications |
| `infolists` | 1 | An entry that loads after the page |
| `layout` | 16 | The shell: skip link, breadcrumbs, navigation, sidebar, user menu, theme, and `layout.direction` |
| `network` | 4 | The offline banner and the failed visit's and write's toasts |
| `notifications` | 14 | The bell and the database notifications' drawer |
| `oauth` | 17 | Client consent, authorization and grant errors |
| `pages` | 1 | The default dashboard's title |
| `realtime` | 8 | Who else is here, and who saved or deleted the record |
| `relation_managers` | 7 | Relation managers' toasts and labels |
| `resources` | 27 | The resource pages' titles and breadcrumbs, and the create and save toasts: "Create :label", "Edit :title", "Created." |
| `saved_views` | 4 | Saved views' toasts |
| `shortcuts` | 15 | The keyboard shortcut sheet |
| `table` | 198 | Lists: search, sort, filters, groups, pagination, selection, column manager, empty states and cards |
| `tenancy` | 8 | The tenant menu, the wait for a tenant, and billing |
| `uploads` | 1 | The upload quota's message |
| `values` | 3 | "Yes", "No" and "Empty", as a boolean or a missing value reads |
| `widgets` | 19 | Widgets' loading, empty and failed states, and charts' data tables |

The counts include each plural form. Search the English catalog for a message's text to find its exact key.

## Keys in your frontend code

`MessageKey` from `@halogenhq/core` types catalog keys, with plurals named by their base key. `useTranslator` reads the messages shared with the React page:

```tsx {title="resources/js/halogen/components/out-of-stock.tsx"}
import { useTranslator } from '@halogenhq/react';

export function OutOfStock() {
    const t = useTranslator();

    return <span>{t('values.empty')}</span>;
}
```

`t('table.pagination.results', { count: 3 })` gives "Showing 3 results" in English: the `count` selects a plural form and fills its placeholder. Outside a component, use `translator({ panel, translations })` from core.

[Translate a panel](../panels/languages.md) covers application catalogs and locale selection. The [JavaScript reference](javascript.md) lists the frontend imports, and [Accessibility](../panels/accessibility.md) covers translated announcements.
