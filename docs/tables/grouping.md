---
title: Groups and summaries
description: Group records by value, day or relationship and summarize the records that match.
type: how-to
related:
  - tables/search
  - tables/text-column
  - tables/relationship-columns
---

Group orders by status to see each queue together, or by day to compare the work arriving each morning.

::include[../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/1]{meta='title="src/admin/resources/orders.rs" preview="Orders grouped under the days they were placed, newest first: November 21, November 20 and November 14, 2026, each over its order."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/1]{meta='title="admin/orders.go"'}

## Groups [#grouping]

| Option | Rust | Go | Does |
|---|---|---|---|
| Choices | `groups`, `default_group` | `Groups`, `DefaultGroup` | Offer several groupings or put one first and open it by default. |
| Value | `Group::new` | `NewGroup` | Put equal values together. |
| Day | `Group::date` | `NewDateGroup` | Use calendar days in the request’s time zone. |
| Relationship | `Group::relationship` | `NewRelationshipGroup` | Group by a related record and use its field for the title. |
| Names | `label`, `labels` | `Label`, `Labels` | Name the control and give each value a title in the order you want. |
| Order | `descending` | `Descending` | Start with the highest value. Users can reverse the order. |
| Folding | `collapsible` | `Collapsible` | Let users close a group to hide its rows. |

### Keep categories with the same name apart

Use a belongs-to relationship when the record’s identity matters. Products without a category form a separate group.

::include[../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/grouping/admin/products.go#tables/grouping/2]{meta='title="admin/products.go"'}

### Open the list by day

The default group applies when the URL omits the group. An explicit `group=` clears it.

::include[../../rust/examples/shop/docs/tables/src/grouping.rs#tables/grouping/3]{meta='preview="Orders 10265, 10264 and 10263 under the day headings Saturday, November 21, Friday, November 20 and Saturday, November 14, 2026."'}

::include[../../go/examples/shop/docs/tables/grouping/admin/orders.go#tables/grouping/3]{meta='title="admin/orders.go"'}

## Summaries

A summary appears under its column. Compare total units with the average quantity per order line.

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-1]{meta='title="admin/order_items.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Calculation | `summarize` | `Summarize` | Attach one or more summaries to a text column, or one count to an icon column. |
| Numbers | `Sum`, `Average` | `NewSum`, `NewAverage` | Add the values or take their mean. |
| Count | `Count` | `NewCount` | Count records with a value. |
| Range | `Range` | `NewRange` | Find the lowest and highest number, text value or moment. |
| Icons | `icons` | `Icons` | Split a count by the values with assigned icons. |
| Custom calculation | `CustomSummary` | `NewCustomSummary` | Name an aggregate expression and supply its result type. |
| Presentation | `label`, `locale` | `Label`, `Locale` | Set the heading and the locale for the result. |

### Summaries of the page and of all records

Compare the current page with all records that match the search, filters and tab. When grouping, each group also gets its own results. A withheld column contributes no summary.

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-2]{meta='title="admin/orders.go"'}

A sum requires a number. :rust[The compiler rejects a sum over an order number stored as text.]:go[Panel registration rejects a sum over an order number stored as text.]

:::rust
::include[../../rust/examples/shop/tests/compile_fail/tables/grouping/pick_summaries_2.rs#tables/grouping/summaries-3]{lang="rust,compile_fail"}

```text
error[E0277]: a stat or a trend can't add up a column of type `String`
```
:::

### Write a summary of your own

To count distinct customers, give the aggregate a lowercase identifier such as `customers` and choose an integer result. The aggregate runs with the other summaries. It needs a model query, so a table filled by a custom source can’t use it.

### Count each icon

Use a fixed mapping so the database can count each value. A callback that picks an icon per record can’t supply those groups.

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-count-icons]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-count-icons]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/tables/src/grouping/summaries.rs#tables/grouping/summaries-4]

::include[../../go/examples/shop/docs/tables/grouping/summaries/admin/orders.go#tables/grouping/summaries-4]{meta='title="admin/order_items.go"'}
