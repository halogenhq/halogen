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

`laravel halogen:install --assistant` writes the `Screen` model and the `halogen_screens` table beside the conversations'. A row holds the screen's ULID, its owner's key, its place, its title, its queries, and whether it is shared and pinned. The application's key encrypts the title and the queries, as it encrypts a conversation's messages, since a screen comes out of a conversation and its words may name what the conversation read.

The place keeps each panel's screens apart: the panel's path, after its domain when the panel has one, and in a panel with tenants the tenant's key after it, as `/admin/1` or `admin.example.com/admin/1`.

::include[../../../rust/examples/shop/src/models/screen.rs#integrations/screens/model]{meta='title="src/models/screen.rs"'}

Register the store with `screens::<Screen>()`, beside `conversations`. A panel that keeps screens and has no assistant fails to boot.

::include[../../../rust/examples/shop/docs/integrations/src/screens.rs#integrations/screens/assistant]{meta='title="src/admin/mod.rs"'}

The sidebar shows **Screens** to each user whom the assistant admits. A saved screen opens with no provider, so the team reads its screens while the assistant is off. An admin who acts as someone else gets a `404`, as from the assistant.

## Read what a screen shows

The model names a resource and a query for each part, with the arguments that `list-records` takes: `read` for a tab or a lens, `search`, `filters`, and for a table `sort`, `group` and `per_page`. A nested resource's part names its parent's key in `parent`.

| Part | Shows |
|---|---|
| `table` | Some of the resource's columns, which page, sort, search and filter in place, with **Open the list** |
| `stats` | 1 to 6 figures. Each is `count`, `sum`, `avg`, `min` or `max` over the query's records. With a `date`, it covers the last `days`, 30 unless set, compared with as many days before them |
| `chart` | `line`, `bar`, `area` or `pie`: over a `date` by `interval` and `last`, or `by` a column whose type has options, a boolean, or a relation to one record |
| `record` | A record as its View page shows it in a modal |
| `widget` | A widget that the panel [offers](#offer-your-widgets) |
| `text` | Markdown between the other parts |

Each part takes the screen's whole width unless its `width` is `half` or `third`, where the screen is wide enough.

A figure computes what a typed [`Stat`](../../widgets/stats.md), [`Trend`](../../widgets/charts.md#trends) or [`Partition`](../../widgets/charts.md#partitions) computes over the same records, in the same query. `count` takes no column, and the others take a number column. A figure wears its column's number format, such as an amount in dollars.

A chart over a `date` buckets the records by `interval`, a `day` unless set, `week`, `month` or `year`, and covers the last 30 buckets unless `last` sets another number. A chart `by` a column with options has a group for each option, in their order, with `0` for one that no record holds. A boolean's groups are **Yes** and **No**. A chart `by` a relation, such as `customer`, groups the records by their foreign key and names each group by the related record's title. The table must show that relation's column. Rows without a value count under **Other**.

### What each viewer sees

Each part is read again, as the viewer, every time the screen opens. It passes the gates of `list-records` and `get-record`: the resource's [`fn ai`](resource-access.md), the policy, the tenant's and the resource's scope, and the columns that the viewer's table hides or `fn ai` keeps out. A chart by a relation names only the related records that the viewer may view, and counts the others under **Other**.

When an admin shares a screen of the orders, a member of staff who reads only some orders sees the figures over those alone.

The words stay the owner's. A screen's title, description, headings, labels and text are what the model wrote for the user who saved it, and no viewer's reading changes them. So the header of another user's screen names its owner and the day it was saved: "Written by Ada, saved Dec 17, 2026. The figures show what you may see." An owner whose account is gone reads as "a former user".

A part that names something gone, or closed to the viewer, shows "This part isn't available to you." in its place, and the other parts show. The words say nothing of what the part named. The assistant gets that fault with its path, such as `parts[1].date`.

## Share, pin and copy a screen

A screen in the conversation has **Open as a page** and **Save**. **Save** keeps it as the user's own, private and unpinned, under its title, and opens its page. On the page of a screen that the user saved, a screen of the conversation offers **Replace**, which gives the saved screen its queries. **Refresh** reads the parts again. Only a screen that the assistant showed saves or replaces: a call that it refused, or that its answer never ran, answers `404`.

- **Share.** A user whom `share_screens_for` allows shares a screen with those who may open the assistant in that panel and tenant. Nobody shares one unless the panel sets it.
- **Pin.** A pinned screen shows in the sidebar under **Screens**: for its owner, and once shared, for the team.
- **Copy.** **Save a copy** on another user's shared screen keeps the same queries as the viewer's own private screen.

Only a screen's owner renames, shares, pins, replaces or deletes it, and another user's change answers `403`. What the team sees takes `share_screens_for` too. An owner whom it doesn't allow gets a `403` for a share, and for a new title, new queries or a pin of a screen that they shared before. They can still unshare it, then change it as their own, and delete it. A screen that the user may not open answers `404`.

## Offer your widgets

`Assistant::widget::<W>()` offers the widget `W` to the assistant's screens by its name, and `widget_with::<W>(configure)` offers it with the options that a dashboard's `add_with` sets, such as `visible_for`. The model shows it as a `widget` part with values for its `Filters`, which decode as the widget's typed filters. Its `content` runs for the viewer. A table widget shows only to a user who may list its records, one with `visible_for` only to a user whom the ability allows, and one that the viewer may not see shows the notice.

The sample above offers `RevenuePerWeek`. Offering two widgets of one name panics as the panel builds, so it fails to boot: give one of them another with `#[widget(name = "..")]`.

## Know the limits

| Limit | What happens past it |
|---|---|
| 12 parts | The screen is refused at `parts` |
| 6 figures in a stats part | Refused at `parts[i].stats` |
| 366 buckets of a chart's `last`, 366 days of a figure's `days` | Refused at `parts[i].last` or `parts[i].stats[j].days` |
| 50 rows of a table's `per_page` | Refused at `parts[i].per_page` |
| The contract's lengths: 120 characters of a title, a heading or a figure's label, 500 of a description, 1,000 of a search, 5,000 of a text | Refused at the text's path |
| A filter that the list doesn't declare | Refused at `parts[i].filters.{name}` |
| A column that the viewer doesn't see, or that `fn ai` keeps out | Refused where it is named, as `parts[i].column`, `date`, `by` or `columns[j]` |
| A column of the wrong type for its aggregate, its `date` or its `by` | Refused where it is named |
| A `per_page` that the table doesn't offer | The largest page size that it offers below it, or its smallest |
| 50 groups | A chart by options shows its first 49, and one by a relation the 49 related records of the most value. The rest count under **Other** |

The server checks a screen against the contract's schema each time it resolves one, for the assistant, for a saved screen and for each part's data. When the assistant shows a screen with a fault, the tool refuses it whole, with every fault and its path, and the model corrects the parts and shows it again. A saved screen past its bounds shows the notice in place of each part, and none of its parts answers its data.

## See also

- How-to: [Add the in-panel assistant](assistant.md)
- Reference: [Chart widgets](../../widgets/charts.md)
- Reference: [Assistant protocol](../../shared/assistant-protocol.md)
- Testing: [Test the assistant](../testing/assistant.md)
