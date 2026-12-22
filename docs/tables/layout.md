---
title: Layout
description: Style a table's rows, choose what a click does, show records as cards and word an empty list.
type: reference
related:
  - tables/columns
  - tables/image-column
  - tables/relationship-columns
  - tables/custom-data
---

## Introduction

A table shows a row for each record and a column for each value. If your team needs to know what a list is for, you may give the table a :rust[`heading`]:go[`Heading`] and a :rust[`description`]:go[`Description`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/heading]{meta='title="src/admin/resources/products.rs" preview="A Stock count heading over a line of text and two products with their stock."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/heading]{meta='title="admin/products.go"'}

To size, align or hide a single column, use the methods that [every column](columns.md) has.

## Styling the rows

To help the eye follow a wide row, use the :rust[`striped`]:go[`Striped`] method. It shades every other record:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/striped]{meta='title="src/admin/resources/products.rs" preview="Three products with a shaded row in the middle."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/striped]{meta='title="admin/products.go"'}

You may also draw a line between the columns using :rust[`column_borders`]:go[`ColumnBorders`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/column-borders]{meta='title="src/admin/resources/products.rs" preview="A line between the Name and Stock columns."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/column-borders]{meta='title="admin/products.go"'}

By default, rows are compact. For taller rows, pass :rust[`TableDensity::Comfortable` to `density`]:go[`schema.TableDensityComfortable` to `Density`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/density]{meta='title="src/admin/resources/products.rs" preview="Two products in taller rows."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/density]{meta='title="admin/products.go"'}

Your team may change the density for themselves in the [column manager](#column-manager).

### Coloring a row

You may tint a row by the state of its record using :rust[`record_color_with`]:go[`RecordColorFunc`]. This list marks the products that run low:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/5]{meta='title="src/admin/resources/products.rs" preview="A red tint behind the product with 25 units left."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/5]{meta='title="admin/products.go"'}

The function runs on the server for each row. Return :rust[`None`]:go[an empty string] to leave a row as it is.

### Placing the row's actions

By default, a row's actions come after its last column. To put them between the checkbox and the first column, pass :rust[`BeforeColumns` to `record_actions_position`]:go[`schema.RecordActionsPositionBeforeColumns` to `RecordActionsPosition`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/record-actions-position]{meta='title="src/admin/resources/products.rs" preview="An actions button before each product’s name."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/record-actions-position]{meta='title="admin/products.go"'}

Use :rust[`BeforeCells`]:go[`schema.RecordActionsPositionBeforeCells`] to put them before the checkbox as well. In each position, the actions stay in view while a wide table scrolls sideways.

## Grouping columns under a heading

You may put one heading over several columns using :rust[`column_group`]:go[`ColumnGroup`]. The table shows the group after its other columns:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/3]{meta='title="src/admin/resources/orders.rs" preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/3]{meta='title="admin/orders.go"'}

By default, the heading sits in the center on one line. You may move it with :rust[`alignment`]:go[`Alignment`]. If the heading is longer than its columns, :rust[`wrap_header`]:go[`WrapHeader`] lets it take several lines:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/column-group-alignment]{meta='title="src/admin/resources/orders.rs" preview="A Fulfilment and delivery heading at the start of the Ships to and Shipped at columns."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/column-group-alignment]{meta='title="admin/orders.go"'}

## Arranging the column manager [#column-manager]

Once a column is [toggleable](columns.md), the table has a column manager under **View** and **Columns**. Your team can use it to hide, reorder, pin and resize the columns. The browser remembers each user's choices.

By default, the manager opens as a popover with one list. For a table with many columns, you may open it as a modal using :rust[`column_manager_layout`]:go[`ColumnManagerLayout`]. The :rust[`column_manager_columns`]:go[`ColumnManagerColumns`] method splits it into up to four lists side by side:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/4]{meta='title="src/admin/resources/orders.rs" preview="A Columns modal listing Number, Status and Total in two columns."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/4]{meta='title="admin/orders.go"'}

## Choosing what a click does

By default, clicking a row opens the record's edit page. If the user may only view the record, it opens the view page instead.

You may send the user to another address using :rust[`record_url_with`]:go[`RecordURLFunc`]. Here a click opens the product's page in the store. The :rust[`open_record_url_in_new_tab`]:go[`OpenRecordURLInNewTab`] method keeps the list open:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/record-url]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/record-url]{meta='title="admin/products.go"'}

:rust[Return `None`]:go[Return an empty string] for a record that shouldn't link anywhere. The address may be relative, or start with `http`, `https`, `mailto` or `tel`. A row with any other address isn't a link.

To leave every row without a link, use :rust[`without_record_url`]:go[`WithoutRecordURL`]. The row's actions still open the record:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/without-record-url]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/without-record-url]{meta='title="admin/products.go"'}

### Previewing a record

If your team reads many orders in a row, you may keep them on the list. Pass :rust[`RecordClick::Preview` to `record_click`]:go[`schema.RecordClickPreview` to `RecordClick`] to open the view page in a modal:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/record-click]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/record-click]{meta='title="admin/orders.go"'}

### Selecting a record

If your team mostly picks rows for a [bulk action](../actions/bulk-actions.md), you may select a row with a click anywhere on it. Pass :rust[`RecordClick::Select`]:go[`schema.RecordClickSelect`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/record-click-select]{meta='title="src/admin/resources/orders.rs" preview="Two orders, the first one selected, with a Delete selected button above the table."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/record-click-select]{meta='title="admin/orders.go"'}

The table needs a bulk action for this. Without one, you may make the table :rust[`selectable`]:go[`Selectable`] and [read the selection from a row's action](../actions/bulk-actions.md#reading-the-selection-from-a-row).

### Expanding a row

Some details are only useful for one record at a time. You may put them under the row with the :rust[`expand`]:go[`Expand`] method, which takes an [infolist](../infolists/index.md):

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/expand]{meta='title="src/admin/resources/orders.rs" preview="A button before each order’s number that shows its delivery note."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/expand]{meta='title="admin/orders.go"'}

Halogen loads the details when the user expands the row. A button at the start of the row expands it. In this example, a click on the row does so too.

Use :rust[`expand_single`]:go[`ExpandSingle`] to close one row when the user opens another.

## Showing records as cards

On a phone, each record becomes a card with its values one above the other. You may [choose which values appear](columns.md) on that card.

If your team needs to compare values across records, you may keep the rows on a phone using :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`]. The table then scrolls sideways:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/without-stacked-on-mobile]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/without-stacked-on-mobile]{meta='title="admin/products.go"'}

### Laying out a card

To show cards on every screen, pass your columns to :rust[`columns_layout`]:go[`ColumnsLayout`]. A split puts its parts side by side:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/split]{meta='title="src/admin/resources/products.rs" preview="Two product cards, each with the name at the start and the price at the end."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/split]{meta='title="admin/products.go"'}

The :rust[`from`]:go[`From`] method sets how wide a card must be for this. Below that width, the price moves under the name. The name fills the space that the price leaves because the column uses [:rust[`grow`]:go[`Grow`]](columns.md).

To put parts one above the other, use a stack. You may align its parts using :rust[`alignment`]:go[`Alignment`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/stack]{meta='title="src/admin/resources/products.rs" preview="Product cards with the SKU under the name and the stock under the price."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/stack]{meta='title="admin/products.go"'}

A table of cards has no headings to click. If a column is sortable, the user chooses the order under **View**.

### Hiding details in a panel

For details that few people need, you may use a :rust[`CollapsiblePanel`]:go[panel]. It draws its parts on a surface of their own at the foot of the card. The :rust[`collapsed`]:go[`Collapsed`] method keeps it closed until the user presses **Show details**:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/panel]{meta='title="src/admin/resources/products.rs" preview="A product card with its panel open on the SKU and the stock, over a card with a Show details button."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/panel]{meta='title="admin/products.go"'}

Use :rust[`collapsible`]:go[`Collapsible`] instead to start with the panel open. Without either method, the panel is always open and has no button.

### Placing cards side by side

By default, each card takes a whole line. You may fit more on a line using :rust[`content_grid`]:go[`ContentGrid`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/content-grid]{meta='title="src/admin/resources/products.rs" preview="Two product cards beside each other."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/content-grid]{meta='title="admin/products.go"'}

Halogen shows up to this many cards on a line, as long as each has at least `14rem`. To choose the count for each width yourself, pass a responsive value :rust[to the same method]:go[to `ResponsiveContentGrid`]:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/responsive-content-grid]{meta='title="src/admin/resources/products.rs" preview="Three product cards beside each other."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/responsive-content-grid]{meta='title="admin/products.go"'}

The widths are those of the list, not the window. The list shows one card on a line until it reaches the first width.

## Making a table read-only

You may let some users read a table without changing it. Pass a policy ability to :rust[`read_only_for`]:go[`ReadOnlyFor`]. In this example, only admins may change the catalog:

::include[../../rust/examples/shop/docs/tables/src/layout.rs#tables/layout/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/readonly/products.go#tables/layout/6]{meta='title="admin/products.go"'}

For these users, the table has no actions, selection checkboxes or [reordering](reordering.md). [Editable columns](editable-columns.md) still show their values, but nobody can change them. Halogen checks the ability on every request and answers a refused change with a `403`.

The ability covers the table, not the record's own pages. If the edit page offers an action, the user may still run it there. Halogen asks only your ability here, not the panel's authorization hooks.

## Wording an empty table

By default, an empty table reads "No products". On the resource's list, users who may open its create page also see a button for it.

You may explain what belongs in the list using :rust[`empty_state_heading`, `empty_state_description` and `empty_state_icon`]:go[`EmptyStateHeading`, `EmptyStateDescription` and `EmptyStateIcon`]:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-1]{meta='title="src/admin/resources/products.rs" preview="An empty product list under its Name header, with a package icon, No products in the catalog and Products show here once an admin adds them."'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/admin/products.go#tables/layout/empty-state-1]{meta='title="admin/products.go"'}

When a search or a filter finds nothing, Halogen shows a different message and a button to clear them.

### Offering an action

You may offer an action that fills the list using :rust[`empty_state_action`]:go[`EmptyStateAction`]. The action must be one of the list page's header actions:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-2]{meta='title="src/admin/resources/products.rs" preview="An empty product list with a Sync supplier catalog button at the top of the page and another under No products."'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/action/products.go#tables/layout/empty-state-2]{meta='title="admin/products.go"'}

Call the method again for each action you want to add.

### Using your own component

You may also draw the empty state with a React component. First describe the values that the component receives:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-3]{meta='title="src/admin/components/catalog_empty.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-3]{meta='title="admin/catalog_empty.go"'}

Then pass :rust[the component]:go[its name] and the values to :rust[`empty_state`]:go[`EmptyState`]:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-4]

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-4]{meta='title="admin/products.go"'}

Register the component in your [asset module](../customization/custom-components.md) under the name `CatalogEmpty`.

## Available methods

You may use these methods on a table. The last rows list the parts of a card.

| Option | Rust | Go | Does |
|---|---|---|---|
| Table text | `heading`, `description` | `Heading`, `Description` | Add a heading and a line of text above the table. |
| Row style | `striped`, `column_borders` | `Striped`, `ColumnBorders` | Shade every other row or draw lines between columns. |
| Row height | `density` | `Density` | Start with compact or comfortable rows. |
| Row color | `record_color_with` | `RecordColorFunc` | Tint a row by its record. |
| Actions | `record_actions_position` | `RecordActionsPosition` | Put the row's actions before or after the columns. |
| Shared heading | `column_group`, `ColumnGroup` | `ColumnGroup`, `NewColumnGroup` | Put a heading over several columns. |
| Heading style | `alignment`, `wrap_header` | `Alignment`, `WrapHeader` | Align a group's heading or let it wrap. |
| Column manager | `column_manager_layout`, `column_manager_columns` | `ColumnManagerLayout`, `ColumnManagerColumns` | Choose a popover or modal with one to four lists. |
| Row link | `record_url_with`, `without_record_url`, `open_record_url_in_new_tab` | `RecordURLFunc`, `WithoutRecordURL`, `OpenRecordURLInNewTab` | Choose where a row leads and in which tab. |
| Row click | `record_click` | `RecordClick` | Open, preview, select or expand the record. |
| Selection | `selectable` | `Selectable` | Show checkboxes for row actions that read the selection. |
| Expansion | `expand`, `expand_single` | `Expand`, `ExpandSingle` | Show details under a row. |
| Phones | `without_stacked_on_mobile` | `WithoutStackedOnMobile` | Keep rows on a phone. |
| Cards | `columns_layout`, `content_grid` | `ColumnsLayout`, `ContentGrid`, `ResponsiveContentGrid` | Show records as cards and set how many fit on a line. |
| Access | `read_only_for` | `ReadOnlyFor` | Remove changes for the users an ability allows. |
| Empty table | `empty_state_heading`, `empty_state_description`, `empty_state_icon` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon` | Explain what belongs here. |
| First step | `empty_state_action` | `EmptyStateAction` | Offer a header action in an empty list. |
| Own component | `empty_state` | `EmptyState` | Draw the empty state yourself. |
| Side by side | `Split`, `from` | `NewSplit`, `From` | Put parts beside each other from a card width. |
| Stack | `Stack`, `alignment` | `NewStack`, `Alignment` | Put parts one above the other. |
| Panel | `CollapsiblePanel`, `collapsible`, `collapsed` | `NewPanel`, `Collapsible`, `Collapsed` | Put details on their own surface. |
