---
title: Calendar
description: Show records by month, week, day or as an agenda, and move them by dragging.
type: how-to
related:
  - tables/layout
  - tables/board
  - tables/editable-cells
  - widgets/dashboards
---

Plan each order's shipment on a calendar beside the list. Users pick **Calendar** under **View**, and saved views remember it.

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Start | `Calendar::new` | `NewCalendar` | Place a record by a column of :rust[dates, wall times or timestamps]:go[dates or timestamps]. |
| End | `end` | `End` | Show how long a record takes. The column holds the same kind of value as the start. |
| Title | `title` | `Title` | Name records by a column other than the resource's record title. |
| First view | `default_view` | `DefaultView` | Open on the week, the day or the agenda. |
| No moves | `without_moves` | `WithoutMoves` | Keep every record in its place. |

Search, filters and tabs narrow the calendar. The list reads only the records of the visible days, up to the table's :rust[`max_selectable_records`]:go[`MaxSelectableRecords`], and says when there are more. A record without a start stays off the calendar. A record whose end is a date takes that whole day.

Timestamps follow the user's [time zone](../panels/languages.md). The calendar can't be combined with cursor pagination or infinite scrolling.

The address keeps the view and the date, as in `?layout=calendar&calendar=week&date=2026-12-24`. Link to a day with it.

## Move and resize records

Users drag a record to another time or drag its end to make it longer. From the keyboard, Space picks up the focused record, the arrow keys move it, Shift with the arrow keys changes its end, Space drops it and Escape puts it back.

A move saves the start and the end through the form's fields of the same names, as an [editable cell](editable-cells.md) does. The form needs those fields. The server checks the policy's :rust[`update`]:go[`Update`] ability, the fields' access and rules, the record's version and that the end follows the start. A refused record goes back and the user reads why.

Keep records in place when the date is a fact, such as when an order was placed.

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/calendar/admin/calendars.go#tables/calendar/2]{meta='title="admin/orders.go"'}

## Open and create records

Clicking a record opens what a row's click does. Selecting a day or a range of hours opens the create page with the start and the end filled in. Users who can't create records can't select.

## Put a calendar on a dashboard

A calendar widget shows a resource's calendar over the records the user may list. The table must offer one.

::include[../../rust/examples/shop/docs/tables/src/calendar.rs#tables/calendar/3]{meta='title="src/admin/widgets/shipments.rs"'}

::include[../../go/examples/shop/docs/tables/calendar/widgets/shipments.go#tables/calendar/3]{meta='title="admin/widgets/shipments.go"'}

Narrow it with :rust[`query_with`]:go[`QueryFunc`] and `filter`, as a [table widget](../widgets/dashboards.md#table-widgets).
