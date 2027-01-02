---
title: Planner
description: Show records in a row for each person, room or other related record, by day, week or month.
---

## Introduction

A [calendar](calendar.md) shows when something happens. A planner also shows where, or with whom. It has a row for each related record, such as a room or a person, and places your records along it by time.

To add one, pass a planner to the table's :rust[`planner`]:go[`Planner`]:php[`planner`] method. Here, each category has a row with the sales of its products:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/1]{meta='title="src/admin/resources/products.rs" preview="The week of November 8 to 14, 2026, with a row each for Bags, Headphones and Lighting. Trail Backpack is on sale from Tuesday to Saturday in the row of the bags."'}

::include[../../go/examples/shop/docs/tables/planner/admin/resource.go#tables/planner/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/Planner/ProductResource.php#tables/planner/1]{meta='title="app/Admin/ProductResource.php"'}

The list still opens as rows. Your team chooses **Planner** in the toolbar, or under **Display** where the list is narrow. A [saved view](tabs-and-saved-views.md#saved-views) remembers the choice.

The search, the filters and the tabs apply to the planner too. A product without a start date doesn't appear on it.

## Choosing the rows

:::rust
The `relationship` method takes the foreign key and the column of the related model that names each row. A planner without it doesn't compile.
:::

:::go
The `Relationship` method takes a belongs-to relation and the field of the related model that names each row. A panel whose planner has none doesn't start.
:::

:::php
The `relationship` method takes the column of a belongs-to relation that names each row. A panel whose planner has none doesn't start.
:::

The related model needs a [resource](../resources/index.md) in the panel. Only a user who may list its records sees them as rows.

A filter of the same relation chooses the rows as well. If someone filters the products by two categories, the planner has two rows.

### Showing records without a related one

:::rust
If the foreign key may be null, the planner starts with a row for the records without a related one.
:::

:::go
If the foreign key is a pointer, the planner starts with a row for the records without a related one.
:::

:::php
To start the planner with a row for the records without a related one, call the `nullable` method.
:::

Your team may plan the rest from there. For example, they drag a visit without a doctor to the row of the doctor who takes it.

### Showing more rows

By default, the planner shows the first 50 related records by name. To show more or fewer, use the :rust[`options_limit`]:go[`OptionsLimit`]:php[`optionsLimit`] method:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/options-limit]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/planner/admin/planners.go#tables/planner/options-limit]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/planner.php#tables/planner/options-limit]{meta='title="app/Admin/ProductResource.php"'}

## Choosing the dates

The start and the end work as on a [calendar](calendar.md#choosing-the-dates). So do :rust[`title`]:go[`Title`]:php[`title`], which names the records, and :rust[`color`]:go[`Color`]:php[`color`], which colors them. To give each record a color of its own, use :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`], as [the calendar does](calendar.md#coloring-the-records).

If a record has a time but no end, it takes one hour. If its column holds dates without a time, it takes one day.

### Choosing the first view

Your team may switch between the day, the week and the month. By default, the planner opens on the day. If its columns hold dates without a time, it has no day and opens on the week.

To open on another view, pass it to :rust[`default_view`]:go[`DefaultView`]:php[`defaultView`]:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/default-view]{meta='title="src/admin/resources/products.rs" preview="November 2026 by the day, with five sales in the rows of Bags, Headphones and Lighting."'}

::include[../../go/examples/shop/docs/tables/planner/admin/planners.go#tables/planner/default-view]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/planner.php#tables/planner/default-view]{meta='title="app/Admin/ProductResource.php"'}

The address keeps the view and the date, so you may link to a week with `?layout=planner&planner=week&date=2027-01-04`.

### Limiting the hours

By default, a day shows all 24 hours. To show only the hours when your store is open, pass the first and the last to :rust[`hours`]:go[`Hours`]:php[`hours`]:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/hours]{meta='title="src/admin/resources/products.rs" preview="November 17, 2026 from 8 AM to 6 PM, with a sale of a few hours in each of the three rows."'}

::include[../../go/examples/shop/docs/tables/planner/admin/planners.go#tables/planner/hours]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/planner.php#tables/planner/hours]{meta='title="app/Admin/ProductResource.php"'}

:::rust
To show the day until midnight, pass `time(0, 0, 0, 0)` as the last hour.
:::

:::go
To show the day until midnight, pass `"24:00"` as the last hour.
:::

:::php
To show the day until midnight, pass `'24:00'` as the last hour.
:::

If a record lies outside these hours, the day widens to show it.

## Shading the time that a row isn't free

People take leave, and rooms close. You may shade that time using the :rust[`unavailable_with`]:go[`UnavailableFunc`]:php[`unavailableUsing`] method. It takes a function that returns the row, the start and the end of each stretch.

For example, suppose your store leaves a week between two sales of a category. This planner shades the week after each sale:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/unavailable]{meta='title="src/admin/resources/products.rs" preview="November 2026 with sales in three rows. The days after each sale are shaded in the row of its category."'}

::include[../../go/examples/shop/docs/tables/planner/admin/rest.go#tables/planner/unavailable]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/planner.php#tables/planner/unavailable]{meta='title="app/Admin/ProductResource.php"'}

The function runs once for each page. It receives the keys of the rows and the period that the planner shows, so that one query may load the time of every row.

:::rust
The period ends at the moment after the last day. If the columns hold dates without a time, it ends with the last day, and the function takes and returns dates.
:::

:::go
The period ends at the moment after the last day. If the columns hold a `date.Date`, it ends with the last day, and the function takes and returns dates.
:::

:::php
The period ends at the moment after the last day. If your model casts the columns to a `date`, it ends with the last day.
:::

The day shades the exact hours. The week and the month shade the days on which the row isn't free at all.

The shade only informs your team, and a record may still go there. To refuse one that overlaps another, [compare it with the other records](../resources/lifecycle-hooks.md#comparing-with-other-records).

## Moving records

Your team may drag a record to another time, to another row or both. If the planner has an end, they may also drag the edge of a record to make it longer or shorter.

On the keyboard, Space picks up the focused record. The left and right arrow keys change its time, and the up and down arrow keys change its row. Shift with the left and right arrow keys changes its end. Space or Enter puts the record down, and Escape returns it to its place.

One request saves the time and the row, like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the start, for the relation, and for the end if you use it, or the panel doesn't start
- the rules of those fields check the values
- the end can't come before the start
- the user needs the :rust[`update`]:go[`Update`]:php[`update`] ability for the record
- the user may see both dates
- if the table has a [board](board.md) by the same relation, its rule for moves applies to a change of row

If the server refuses the move, the record goes back and the user reads why.

### Keeping records in place

To keep each record at its time and in its row, use :rust[`without_moves`]:go[`WithoutMoves`]:php[`withoutMoves`]:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/without-moves]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/planner/admin/planners.go#tables/planner/without-moves]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/planner.php#tables/planner/without-moves]{meta='title="app/Admin/ProductResource.php"'}

The form then doesn't need the three fields.

## Opening and creating records

A click on a record does the same as a [click on its row](layout.md#choosing-what-a-click-does).

If the user may create records, they may also select a few hours or days in a row. The create page then opens with the start, the end and the related record filled in.

## Showing many records

The planner loads up to 1,000 records at a time, and tells the user when there are more. To change this number, set the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

If the table is large, give it an index on the foreign key and the start.

Since the planner loads the visible days at once, it can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Putting a planner on a dashboard

You may show the planner of a resource on a [dashboard](../widgets/dashboards.md). :rust[Return a `PlannerWidget` from your widget]:go[Return a `widgets.NewPlannerWidget` from your widget]:php[Extend `PlannerWidget` and name the resource]. This one opens on the month, using the :rust[`view`]:go[`View`]:php[`view`] method:

::include[../../rust/examples/shop/docs/tables/src/planner.rs#tables/planner/widget]{meta='title="src/admin/widgets/sales_by_category.rs" preview="A widget headed Sales by category that shows November 2026 in the rows of Bags, Headphones and Lighting."'}

::include[../../go/examples/shop/docs/tables/planner/widgets/sales_by_category.go#tables/planner/widget]{meta='title="admin/widgets/sales_by_category.go"'}

::include[../../php/examples/shop/docs/app/Tables/Planner/SalesByCategory.php#tables/planner/widget]{meta='title="app/Admin/Widgets/SalesByCategory.php"'}

The resource's table must have a planner of its own. The widget shows it across the width of the dashboard, to users who may list the records.

You may narrow the records using :rust[`scope`]:go[`Scope`]:php[`queryUsing`] and :rust[`filter`]:go[`Filter`]:php[`filter`], as in a [table widget](../widgets/dashboards.md#table-widgets).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Planner | `planner` on the table | `Planner` on the table | `planner` on the table | Offer a planner beside the rows. |
| Start | `Planner::new` | `NewPlanner` | `Planner::make` | Choose the date that places a record. |
| End | `end` | `End` | `end` | Show how long a record takes. |
| Rows | `relationship` | `Relationship` | `relationship` | Give each related record a row. |
| First row | | | `nullable` | Start with the records without a related one. |
| Number of rows | `options_limit` | `OptionsLimit` | `optionsLimit` | Show more or fewer than 50 rows. |
| Name | `title` | `Title` | `title` | Name the records by another column. |
| Color | `color` | `Color` | `color` | Draw the records in another color. |
| Color by record | `color_with` | `ColorFunc` | `colorUsing` | Give each record a color of its own. |
| First view | `default_view` | `DefaultView` | `defaultView` | Open on the day, the week or the month. |
| Hours | `hours` | `Hours` | `hours` | Show some hours of the day. |
| Shade | `unavailable_with` | `UnavailableFunc` | `unavailableUsing` | Shade the time that a row isn't free. |
| Moves | `without_moves` | `WithoutMoves` | `withoutMoves` | Keep the records in place. |

### Planner widget

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Widget | `PlannerWidget::new` | `NewPlannerWidget` | `PlannerWidget` | Show the planner of a resource. |
| First view | `view` | `View` | `view` | Open on another view than the table's. |
| Records | `scope` | `Scope` | `queryUsing` | Narrow the records for good. |
| Filter | `filter` | `Filter` | `filter` | Set a filter to start with. |
