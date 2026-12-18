---
title: Save and share the assistant's screens
description: Keep the screens that the assistant composes, share and pin them, offer your widgets, and see what each viewer reads of them.
type: how-to
related:
  - integrations/assistant
  - widgets/charts
  - integrations/mcp-server
  - testing/assistant
prerequisites:
  - integrations
roadmap: [P56]
---

The [assistant](assistant.md) answers a question with a screen: tables, figures, charts, records, your widgets and text. A screen holds queries, never data. The panel reads each part as the user who opens it, so a screen that the team shares never shows anyone what they may not read.

## Keep the screens that staff save

`laravel halogen:install --assistant` writes the `Screen` model and the `halogen_screens` table beside the conversations'. Each row holds a ULID, its owner, the panel and tenant it belongs to, a title, the screen's queries, and whether it is shared and pinned.

::include[../../../rust/examples/shop/src/models/screen.rs#integrations/screens/model]{meta='title="src/models/screen.rs"'}

Register the store with `screens::<Screen>()`, beside the conversations. The panel fails to boot when it keeps screens and has no assistant.

::include[../../../rust/examples/shop/docs/integrations/src/screens.rs#integrations/screens/assistant]{meta='title="src/admin/mod.rs"'}

A saved screen opens with no provider, so the team reads its screens while the assistant is off.

## Read what a screen shows

The model names a resource and a query for each part, with the arguments that `list-records` takes: `read` for a tab or a lens, `search`, `filters`, and for a table `sort`, `group` and `per_page`.

| Part | Shows |
|---|---|
| `table` | Some of the resource's columns, which page, sort, search and filter in place, with **Open the list** |
| `stats` | 1 to 6 figures. Each is `count`, `sum`, `avg`, `min` or `max` over the query's records, and with a `date` and its `days`, the last days compared with the days before them |
| `chart` | `line`, `bar`, `area` or `pie`: over a `date` by `interval` and `last`, or `by` a column whose type has options, a boolean, or a relation to one record |
| `record` | A record as its View page shows it in a modal |
| `widget` | A widget that the panel [offers](#offer-your-widgets) |
| `text` | Markdown between the other parts |

A figure computes what a typed [`Stat`](../widgets/stats.md), [`Trend`](../widgets/charts.md#trends) or [`Partition`](../widgets/charts.md#partitions) computes over the same records, in the same query. `count` takes no column, and the others take a number column. A figure wears its column's number format, such as an amount in dollars.

A chart `by` a column with options has a group for each option, in their order, with `0` for one that no record holds. A boolean's groups are **Yes** and **No**. A chart `by` a relation, such as `customer`, groups the records by their foreign key and names each group by the related record's title. Rows without a value count under **Other**.

### What each viewer sees

Each part is read again, as the viewer, every time the screen opens. It passes the gates of `list-records` and `get-record`: the resource's [`fn ai`](resource-access.md), the policy, the tenant's and the resource's scope, and the columns that the viewer's table hides or `fn ai` keeps out. A chart by a relation shows the related records that the viewer may view, and counts the others under **Other**.

So when an admin shares a screen of the orders, a member of staff who reads only some orders sees their figures over those alone.

The words stay the owner's. A screen's title, description, headings, labels and text are what the model wrote for the user who saved it, and no viewer's reading changes them. So the header of another user's screen names its owner and the day it was saved, as "Written by Ada, saved Dec 17, 2026. The figures show what you may see."

A part that names something gone, or closed to the viewer, shows "This part isn't available to you." in its place, and the other parts show. The words say nothing of what the part named. The assistant gets that fault with its path, such as `parts[1].date`.

## Share, pin and copy a screen

**Save** on a screen of the conversation keeps it as the user's own: private and unpinned, under its title.

- **Share.** A user whom `share_screens_for` allows shares a screen with those who may open the assistant in that panel and tenant. Nobody shares one unless the panel sets it.
- **Pin.** A pinned screen shows in the sidebar under **Screens**: for its owner, and once shared, for the team.
- **Copy.** Someone who opens another user's shared screen saves a copy, which is theirs and private, with the same queries.

Only a screen's owner renames, shares, pins or deletes it. Another user's change answers `403`, and a screen that the user may not open answers `404`.

## Offer your widgets

`Assistant::widget::<W>()` offers the widget `W` to the assistant's screens by its name, for each user who may list its model's records. `widget_with::<W>(configure)` sets its options as a dashboard's `add_with` does, such as `visible_for`, which offers it to the users whom a policy's ability allows too. The model shows it as a `widget` part with values for its `Filters`, which decode as the widget's typed filters, and a viewer who may not see it reads the notice in its place.

The sample above offers `RevenuePerWeek`. The panel fails to boot when it offers two widgets of one name.

## Know the limits

| Limit | What happens past it |
|---|---|
| 12 parts | The screen is refused at `parts` |
| 6 figures in a stats part | Refused at `parts[i].stats` |
| 366 buckets of a chart's `last`, 366 days of a figure's `days` | Refused at `parts[i].last` or `parts[i].stats[j].days` |
| The contract's lengths: 120 characters of a title, a heading or a figure's label, 500 of a description, 1,000 of a search, 5,000 of a text | Refused at the text's path |
| A filter that the list doesn't declare | Refused at `parts[i].filters.{name}` |
| A column that the viewer doesn't see, or that `fn ai` keeps out | Refused where it is named, as `parts[i].column`, `date`, `by` or `columns[j]` |
| A column of the wrong type for its aggregate, its `date` or its `by` | Refused where it is named |
| A `per_page` that the table doesn't offer | Clamped to a page size that it offers |
| 50 groups | The 49 of the most value show, and the rest count under **Other** |

The server checks a screen against the contract's schema each time it resolves one, for the assistant and for a saved screen. A screen with a fault is refused whole when the assistant shows it, with every fault and its path, so that the model corrects the parts and shows it again, and a saved screen past its bounds shows the notice in place of each part. A chart's `interval` is a `day`, a `week`, a `month` or a `year`.

## See also

- How-to: [Add the in-panel assistant](assistant.md)
- Reference: [Chart widgets](../widgets/charts.md)
- How-to: [Serve an MCP server](mcp-server.md)
- Testing: [Test the assistant](../testing/assistant.md)
