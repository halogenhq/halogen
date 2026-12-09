---
title: Translation keys
description: The keys of Halogen's message catalog by group, their format, plurals and placeholders, and how to reword or translate them.
type: reference
related:
  - panels/languages
  - panels/accessibility
  - reference/javascript
  - reference/boot-errors
---

Every word Halogen shows, on the server or in the renderer, is a message of its catalog: the toasts, the buttons, the pagers, the login pages, the screen reader announcements. The `en` catalog ships in the crate, at `crates/halogen/resources/lang/en.json`, and every other locale falls back to it key by key. Your own labels aren't in it: they're your code's, as text or as keys of [a catalog of yours](../panels/languages.md).

## The format

The catalog is a flat JSON object from keys to messages:

```json {title="crates/halogen/resources/lang/en.json"}
{
    "resources.created": "Created.",
    "resources.saved": "Saved.",
    "layout.back": "Back to :title",
    "auth.throttled.one": "Too many attempts. Try again in :count second.",
    "auth.throttled.other": "Too many attempts. Try again in :count seconds."
}
```

- **Keys** are dot-separated, starting with their group, in snake case.
- **Placeholders** are `:name`, filled in where the message is shown, such as `:title` and `:count`.
- **Plurals** have one key per CLDR plural category of the locale, as `key.one` and `key.other`; Vietnamese needs only `key.other`, Polish `key.one`, `key.few`, `key.many` and `key.other`. The renderer picks the form with `Intl.PluralRules`. The server's own counted messages, such as an import's, have `one` and `other` alone.
- **`layout.direction`** is `ltr` or `rtl`, which sets `<html dir>` for the locale.

## Translate or reword

`Panel::translations(locale, json)` adds a locale's messages, or, given `en`, rewords some of Halogen's English ones. A key the JSON leaves out keeps its `en` message. `Panel::locale` sets the panel's locale:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::{Department, dashboard, resources};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        .form_defaults(FormDefaults::new().without_seconds())
        .translations("en", r#"{ "resources.created": "Added." }"#) // [!code ++]
        .translations("vi", r#"{ "resources.created": "Đã tạo." }"#) // [!code ++]
        .locale("vi") // [!code ++]
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
# fn main() {}
```

The boot checks the JSON: a key Halogen doesn't have, such as a misspelt one, fails with "the `vi` translations name messages that Halogen doesn't have", and a panel locale with no messages fails too. See [Boot checks and errors](boot-errors.md#languages-and-time-zones).

## The groups

| Group | Keys | Holds |
|---|---|---|
| `actions` | 50 | The built-in actions' labels, confirmations, toasts and undo: **New**, **Edit**, **Delete**, **Cancel**, "Undone." |
| `activity` | 32 | The activity log's page and a View page's timeline |
| `auth` | 146 | The login, password reset, registration, verification, email change, impersonation, password confirmation and multi-factor pages, and their throttles |
| `bulk_actions` | 14 | A bulk run's outcome: "Deleted :deleted, skipped :skipped." |
| `command_palette` | 9 | The command palette: its placeholder, sections and empty state |
| `controls` | 6 | What controls announce: "Loading", ":count results", ":label removed" |
| `discussions` | 38 | Discussions on records and pages |
| `errors` | 26 | Error pages and the toasts of failed requests: "Forbidden", "Not found", "Expired" |
| `exports` | 22 | The export dialog and its notifications |
| `forms` | 203 | Fields, layouts, uploads, editors, repeaters and builders: their buttons, hints and announcements |
| `global_search` | 4 | The global search's states |
| `imports` | 34 | The import dialog and its notifications |
| `infolists` | 1 | An entry that loads after the page |
| `layout` | 16 | The shell: skip link, breadcrumbs, navigation, sidebar, user menu, theme, and `layout.direction` |
| `network` | 4 | The offline banner and the failed visit's and write's toasts |
| `notifications` | 14 | The bell and the database notifications' drawer |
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

The counts are of the `en` catalog's keys, plural forms included. Open the file of your release for every key and its English message; your editor's search finds a message by its text.

## Keys in your frontend code

`@halogenhq/core` types the catalog: `MessageKey` is every key of `en.json`, a plural by its base key, so a typo fails to type-check. A React component of yours reads the page's messages through `useTranslator`:

```tsx {title="resources/js/halogen/components/out-of-stock.tsx"}
import { useTranslator } from '@halogenhq/react';

export function OutOfStock() {
    const t = useTranslator();

    return <span>{t('values.empty')}</span>;
}
```

`t('table.records', { count: 3, label: 'orders' })` fills placeholders and picks a plural form by `count`. Code where a hook can't run uses core's `translator({ panel, translations })`.

## See also

- How-to: [Translate a panel](../panels/languages.md)
- Reference: [`@halogenhq/core` and `@halogenhq/react`](javascript.md)
- How-to: [Accessibility](../panels/accessibility.md)
- Reference: [Boot checks and errors](boot-errors.md)
