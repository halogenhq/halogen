---
title: Calendar
description: Show records by month, week or day, and let your team move them to another time.
---

## Introduction

If your team plans by date, a calendar is easier to read than a list. It shows each record on its day, such as each product on the day its sale starts. Pass a calendar of that date to the table's :rust[`calendar`]:go[`Calendar`]:php[`calendar`] method:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/1]{meta='title="src/admin/resources/products.rs" preview="November 2026 with five products on the days that their sales start, two of them on November 27."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/resource.go#tables/calendar/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/Calendar/ProductResource.php#tables/calendar/1]{meta='title="app/Admin/ProductResource.php"'}

The list still opens as rows. Your team chooses **Calendar** in the toolbar, or under **Display** where the list is narrow. A [saved view](tabs-and-saved-views.md#saved-views) remembers the choice.

The search, the filters and the tabs apply to the calendar too. A product without a start date doesn't appear on it.

## Choosing the dates

:::rust
`Calendar::new` takes a column that holds a date, a date with a time or a timestamp.
:::

:::go
`table.NewCalendar` takes a pointer to a field that holds a `time.Time` or a `date.Date`. The field may also be a pointer to one.
:::

:::php
`Calendar::make` takes a column that your model casts to a `date` or a `datetime`.
:::

Times appear in the [time zone of the panel](../panels/languages.md#time-zones), or in the user's own if you set one. A date without a time takes the whole day.

### Showing how long a record takes

A sale lasts several days. To draw it from its first moment to its last, pass the second date to :rust[`end`]:go[`End`]:php[`end`]:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/end]{meta='title="src/admin/resources/products.rs" preview="November 2026 with bars across the days of each sale, such as Trail Backpack from November 10 to 14."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/end]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/end]{meta='title="app/Admin/ProductResource.php"'}

Both columns must hold the same kind of value. If they hold dates without a time, the end is the last day of the record.

If a record has a time but no end, it takes one hour in the week and the day, and shows its start alone.

### Naming the records

By default, a record appears under the title of its resource. If your team knows the products by their code, you may show another column using :rust[`title`]:go[`Title`]:php[`title`]:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/title]{meta='title="src/admin/resources/products.rs" preview="The same sales in November 2026, named by codes such as BAG-2002."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/title]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/title]{meta='title="app/Admin/ProductResource.php"'}

### Coloring the records

By default, the records have the primary color of your panel. If that color is dark, they look gray. To make them stand out, pass another color to :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/color]{meta='title="src/admin/resources/products.rs" preview="The sales of November 2026 as green bars."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/color]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/color]{meta='title="app/Admin/ProductResource.php"'}

You may use one of the six colors of the panel or [a color of your own](../panels/appearance.md#adding-a-color).

To tell the records apart, give each one a color of its own using :rust[`color_with`]:go[`ColorFunc`]:php[`colorUsing`]. Here the first letters of a code say what kind of product is on sale, and the color follows them:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/color-with]{meta='title="src/admin/resources/products.rs" preview="The sales of November 2026 by code. AUD-1001 and AUD-1002 are blue, BAG-2001 and BAG-2002 are green, and HOM-3001 has the panel’s primary color."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/color-with]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/color-with]{meta='title="app/Admin/ProductResource.php"'}

The function runs on the server for each record that the calendar shows. Return :rust[`None`]:go[an empty string]:php[`null`] to keep the color of the calendar. In the agenda, a record has a dot of its color beside it.

Not everyone can tell two colors apart, and a screen reader doesn't read them. Name the records so that the name says what the color does, as the codes do here.

The color belongs to the calendar alone. To tint a record in the list and on a [board](board.md), [color its row](layout.md#coloring-a-row).

## Choosing the first view

Your team may switch between the month, the week, the day and an agenda, which lists the month's records by day. By default, the calendar opens on the month. Where a month has no room, as on a phone, it opens on the agenda.

To open on the orders of a week, hour by hour, pass the week to :rust[`default_view`]:go[`DefaultView`]:php[`defaultView`]:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/default-view]{meta='title="src/admin/resources/orders.rs" preview="The week of November 8 to 14, 2026 by the hour, with orders at the times that they were placed."'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/default-view]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/default-view]{meta='title="app/Admin/OrderResource.php"'}

The address keeps the view and the date, so you may link to a week with `?layout=calendar&calendar=week&date=2026-12-24`.

### Showing a busy month

A day of the month shows three records. If there are more, a link such as **+2 more** opens that day.

The calendar loads up to 1,000 records at a time, and tells the user when there are more. To change this number, set the table's [selection limit](sorting-and-pagination.md#limiting-bulk-selection).

Since the calendar loads the visible days at once, it can't be combined with [cursor pagination or infinite scrolling](sorting-and-pagination.md#paginating-large-tables).

## Moving records

Your team may drag a record to another day or time. If the calendar has an end, they may also drag the edge of a record to make it longer or shorter.

On the keyboard, Space picks up the focused record and the arrow keys move it. Shift with the arrow keys changes its end. Space puts the record down, and Escape returns it to its place.

A move saves the dates like an [editable column](editable-columns.md#saving-a-change). This means that:

- the form needs a field for the start, and one for the end if you use it, or the panel doesn't start
- the rules of those fields check the dates
- the end can't come before the start
- the user needs the :rust[`update`]:go[`Update`]:php[`update`] ability for the record
- the user may see both dates

If the server refuses the move, the record goes back and the user reads why.

To refuse a move onto days that another record takes, [compare it with the other records](../resources/lifecycle-hooks.md#comparing-with-other-records).

### Keeping records in place

Some dates are facts, such as when an order was placed. To keep the records where they are, use :rust[`without_moves`]:go[`WithoutMoves`]:php[`withoutMoves`]:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/without-moves]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/without-moves]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/calendar.php#tables/calendar/without-moves]{meta='title="app/Admin/OrderResource.php"'}

The form then doesn't need a field for the date.

## Opening and creating records

A click on a record does the same as a [click on its row](layout.md#choosing-what-a-click-does).

If the user may create records, they may also select a day or a few hours. The create page then opens with the start and the end filled in.

## Putting a calendar on a dashboard

You may show the calendar of a resource on a [dashboard](../widgets/dashboards.md). :rust[Return a `CalendarWidget` from your widget]:go[Return a `widgets.NewCalendarWidget` from your widget]:php[Extend `CalendarWidget` and name the resource]. This one opens on the agenda, using the :rust[`view`]:go[`View`]:php[`view`] method:

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/widget]{meta='title="src/admin/widgets/sales.rs" preview="A widget headed Sales that lists the products of November 2026 by the day that their sales start."'}

::include[../../go/examples/shop/docs/tables/calendar/widgets/sales.go#tables/calendar/widget]{meta='title="admin/widgets/sales.go"'}

::include[../../php/examples/shop/docs/app/Tables/Calendar/Sales.php#tables/calendar/widget]{meta='title="app/Admin/Widgets/Sales.php"'}

The resource's table must have a calendar of its own. The widget shows it across the width of the dashboard, to users who may list the records.

You may narrow the records using :rust[`scope`]:go[`Scope`]:php[`queryUsing`] and :rust[`filter`]:go[`Filter`]:php[`filter`], as in a [table widget](../widgets/dashboards.md#table-widgets).

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Calendar | `calendar` on the table | `Calendar` on the table | `calendar` on the table | Offer a calendar beside the rows. |
| Start | `Calendar::new` | `NewCalendar` | `Calendar::make` | Choose the date that places a record. |
| End | `end` | `End` | `end` | Show how long a record takes. |
| Name | `title` | `Title` | `title` | Name the records by another column. |
| Color | `color` | `Color` | `color` | Draw the records in another color. |
| Color by record | `color_with` | `ColorFunc` | `colorUsing` | Give each record a color of its own. |
| First view | `default_view` | `DefaultView` | `defaultView` | Open on the week, the day or the agenda. |
| Moves | `without_moves` | `WithoutMoves` | `withoutMoves` | Keep the records in place. |

### Calendar widget

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Widget | `CalendarWidget::new` | `NewCalendarWidget` | `CalendarWidget` | Show the calendar of a resource. |
| First view | `view` | `View` | `view` | Open on another view than the table's. |
| Records | `scope` | `Scope` | `queryUsing` | Narrow the records for good. |
| Filter | `filter` | `Filter` | `filter` | Set a filter to start with. |
