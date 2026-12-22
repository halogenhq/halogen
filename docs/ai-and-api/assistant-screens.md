---
title: Assistant Screens
description: Save a screen of queries, add dashboard widgets and let teammates see results under their own permissions.
type: how-to
related:
  - integrations/assistant
  - integrations/resource-access
  - widgets/dashboards
  - shared/assistant-protocol
prerequisites:
  - integrations/assistant
---

Let staff save a screen of orders and weekly revenue that each teammate can open with their own access.

::include[../../rust/examples/shop/docs/integrations/src/screens.rs#integrations/screens/assistant]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/screens/admin/assistant.go#integrations/screens/assistant]{meta='title="admin/assistant.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Storage | `Panel::screens` | `Panel.Screens` | Enables saved screens alongside the assistant and its conversations. |
| Sharing | `share_screens_for` | `ShareScreensFor` | Lets users with the ability share their screens. Nobody can share by default. |
| Widgets | `widget`, `widget_with` | `Widgets` | Offers a widget by name with its dashboard options. |

## Keep saved screens

Run `laravel halogen:install --assistant` and migrate the screen table alongside the conversation tables. The store encrypts the title and queries. It keeps the owner, panel and tenant with each screen.

::include[../../rust/examples/shop/src/models/screen.rs#integrations/screens/model]{meta='title="src/models/screen.rs"'}

::include[../../go/examples/shop/database/migrations/screens.go#integrations/screens/model]{meta='title="database/migrations/screens.go"'}

Storage requires the assistant. Sharing requires storage. The panel checks both at boot. Users with assistant access can open **Screens** even when the provider is off.

## Choose what a screen shows

The `show-screen` tool can combine up to 12 parts. Each takes the full width unless `width` requests `half` or `third` and there's room.

| Part | Contents |
|---|---|
| `table` | Selected columns with `sort`, `group` and `per_page` up to 50. |
| `stats` | One to six figures using `count`, `sum`, `avg`, `min` or `max`. Set `date` and `days` to compare up to 366 days with the preceding period. |
| `chart` | A `line`, `bar`, `area` or `pie` chart. Group `by` an option, boolean or relationship, or choose a date range. |
| `record` | A single record in a modal. |
| `widget` | A registered widget with its typed filters. |
| `text` | Up to 5,000 characters of Markdown. |

For a date chart, supply `date`, `interval` (`day`, `week`, `month` or `year`) and `last` (1 to 366 buckets). For charts grouped by a relationship, the viewer must be able to read the related record to see its title. Unavailable groups count under **Other**.

A query can select a tab or lens with `read`, apply `filters` and `search`, and identify a nested resource's `parent`.

Titles, headings and figure labels allow 120 characters, descriptions 500 and searches 1,000. A rejected query names the offending part and field, such as `parts[1].date`.

### Offer your widgets

Duplicate widget names fail the boot check. Rename a widget with :rust[`#[widget(name = "weekly-revenue")]`]:go[the widget's `Name` method]. The widget's :rust[`visible_for`]:go[`VisibleFor`] ability applies to each viewer.

## Share, pin and copy a screen

Choose **Open as a page** to inspect the result or **Save** to keep a private, unpinned copy. **Refresh** reruns the queries. From a saved screen, **Replace** adopts another result from the conversation.

Only the owner can rename, replace, share, pin or delete the screen. **Share** makes it available to assistant users in the same panel and tenant. **Pin** puts it under **Screens** in the sidebar for its audience. Another viewer can choose **Save a copy** to keep a private version.

:::warning
Review the title, labels and text before sharing. Everyone sees those words. Only the query results change with the viewer's access.
:::

Each part runs under the viewer's [resource access](resource-access.md), policies and record scope. An unavailable part shows a notice while the rest of the screen stays usable. If the owner loses permission to share, they must unshare before renaming, replacing or pinning the screen.
