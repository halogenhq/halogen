---
title: Layout
description: Style a table's rows, choose what a click does, show records as cards and word an empty list.
---

## Introduction

A table shows a row for each record and a column for each value. If your team needs to know what a list is for, you may give the table a :rust[`heading`]:go[`Heading`]:php[`heading`] and a :rust[`description`]:go[`Description`]:php[`description`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/heading]{meta='title="src/admin/resources/products.rs" preview="A Stock count heading over a line of text and two products with their stock."'}

::include[../../go/examples/shop/docs/tables/layout/admin/resource.go#tables/layout/heading]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/Layout/ProductResource.php#tables/layout/heading]{meta='title="app/Admin/ProductResource.php"'}

To size, align or hide a single column, use the methods that [every column](columns.md) has.

## Styling the rows

To help the eye follow a wide row, you may shade every other record using :rust[`striped`]:go[`Striped`]:php[`striped`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/striped]{meta='title="src/admin/resources/products.rs" preview="Three products with a shaded row in the middle."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/striped]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/striped]{meta='title="app/Admin/ProductResource.php"'}

You may also draw a line between the columns using :rust[`column_borders`]:go[`ColumnBorders`]:php[`columnBorders`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/column-borders]{meta='title="src/admin/resources/products.rs" preview="A line between the Name and Stock columns."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/column-borders]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/column-borders]{meta='title="app/Admin/ProductResource.php"'}

By default, rows are compact. For taller rows, pass :rust[`TableDensity::Comfortable` to `density`]:go[`schema.TableDensityComfortable` to `Density`]:php[`TableDensity::Comfortable` to `density`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/density]{meta='title="src/admin/resources/products.rs" preview="Two products in taller rows."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/density]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/density]{meta='title="app/Admin/ProductResource.php"'}

Your team may change the density for themselves under **Display**.

### Coloring a row

You may tint a row by the state of its record using :rust[`record_color_with`]:go[`RecordColorFunc`]:php[`recordColorUsing`]. This list marks the products that run low:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/5]{meta='title="src/admin/resources/products.rs" preview="A red tint behind the product with 25 units left."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/5]{meta='title="app/Admin/ProductResource.php"'}

The function runs on the server for each row. To leave a row as it is, return :rust[`None`]:go[an empty string]:php[`null`]. On a phone and on a [board](board.md), the record's card takes the tint.

Not everyone can tell two colors apart, so show a column that says the same, as the stock does here.

### Placing the row's actions

By default, a row's actions come after its last column. To put them between the checkbox and the first column, pass :rust[`BeforeColumns` to `record_actions_position`]:go[`schema.RecordActionsPositionBeforeColumns` to `RecordActionsPosition`]:php[`RecordActionsPosition::BeforeColumns` to `recordActionsPosition`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/record-actions-position]{meta='title="src/admin/resources/products.rs" preview="An actions button before each product’s name."'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/record-actions-position]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/record-actions-position]{meta='title="app/Admin/ProductResource.php"'}

To put them before the checkbox as well, use :rust[`BeforeCells`]:go[`schema.RecordActionsPositionBeforeCells`]:php[`RecordActionsPosition::BeforeCells`]. In each position, the actions stay in view while a wide table scrolls sideways.

## Grouping columns under a heading

You may put one heading over several columns using :rust[`column_group`. The table shows the group after its other columns]:go[`ColumnGroup`. The table shows the group after its other columns]:php[`ColumnGroup`. Place the group among the table's columns]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/3]{meta='title="src/admin/resources/orders.rs" preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/3]{meta='title="app/Admin/OrderResource.php"'}

By default, the heading sits in the center on one line. You may move it with :rust[`alignment`]:go[`Alignment`]:php[`alignment`]. If the heading is longer than its columns, :rust[`wrap_header`]:go[`WrapHeader`]:php[`wrapHeader`] lets it take several lines:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/column-group-alignment]{meta='title="src/admin/resources/orders.rs" preview="A Fulfilment and delivery heading at the start of the Ships to and Shipped at columns."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/column-group-alignment]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/column-group-alignment]{meta='title="app/Admin/OrderResource.php"'}

## Letting users arrange the columns [#column-manager]

Your team can show, hide, reorder, pin and resize a table's columns under **Display**, once at least one column is [toggleable](columns.md#letting-users-choose-their-columns):

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/4]{meta='title="src/admin/resources/orders.rs" preview="A list of orders with a Display button, whose panel lists Number, Status and Total with a checkbox and a pin each."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/4]{meta='title="app/Admin/OrderResource.php"'}

The browser remembers each user's choices, and **Reset layout** brings yours back. If the table has ten columns or more, the panel also has a search box.

## Choosing what a click does

By default, clicking a row opens the record's edit page. If the user may only view the record, it opens the view page instead.

You may send the user to another address using :rust[`record_url_with`]:go[`RecordURLFunc`]:php[`recordUrlUsing`]. Here, a click opens the product's page in the store:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/record-url]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/record-url]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/record-url]{meta='title="app/Admin/ProductResource.php"'}

:rust[Return `None`]:go[Return an empty string]:php[Return `null`] for a record that shouldn't link anywhere. The address may be relative, or start with `http`, `https`, `mailto` or `tel`. A row with any other address isn't a link.

To leave every row without a link, use :rust[`without_record_url`]:go[`WithoutRecordURL`]:php[`withoutRecordUrl`]. The row's actions still open the record:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/without-record-url]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/without-record-url]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/without-record-url]{meta='title="app/Admin/ProductResource.php"'}

### Previewing a record

If your team reads many orders in a row, you may keep them on the list. Pass :rust[`RecordClick::Preview` to `record_click`]:go[`schema.RecordClickPreview` to `RecordClick`]:php[`RecordClick::Preview` to `recordClick`] to open the view page in a modal, under the [title of the record](../resources/labels-and-urls.md#name-individual-records):

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/record-click]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/record-click]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/record-click]{meta='title="app/Admin/OrderResource.php"'}

### Selecting a record

If your team mostly picks rows for a [bulk action](../actions/bulk-actions.md), a click anywhere on a row may select it. Pass :rust[`RecordClick::Select`]:go[`schema.RecordClickSelect`]:php[`RecordClick::Select`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/record-click-select]{meta='title="src/admin/resources/orders.rs" preview="Two orders, the first one selected, with a Delete button in the header."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/record-click-select]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/record-click-select]{meta='title="app/Admin/OrderResource.php"'}

The table needs a bulk action for this. Without one, you may make the table :rust[`selectable`]:go[`Selectable`]:php[`selectable`] and [read the selection from a row's action](../actions/bulk-actions.md#reading-the-selection-from-a-row).

### Expanding a row

Some details are only useful for one record at a time. You may put them under the row using :rust[`expand`]:go[`Expand`]:php[`expand`], which takes an [infolist](../infolists/index.md):

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/expand]{meta='title="src/admin/resources/orders.rs" preview="A button before each order’s number that shows its delivery note."'}

::include[../../go/examples/shop/docs/tables/layout/admin/orders.go#tables/layout/expand]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/expand]{meta='title="app/Admin/OrderResource.php"'}

A button at the start of each row opens the details, and Halogen only loads them then. In this example, a click on the row opens them too.

To close one row when the user opens another, use :rust[`expand_single`]:go[`ExpandSingle`]:php[`expandSingle`].

### In widgets and relation managers

A [table widget](../widgets/dashboards.md#table-widgets) uses the address that you set here. Without one, its rows open the record's own page, even if a click previews or selects a record on the list.

A [relation manager](../resources/managing-relationships.md) has a table of its own, so set the address on that table. Without one, clicking a row opens the form of its **Edit** button, or else of its **View** button. If the user has neither, a click does nothing.

## Showing records as cards

On a phone, each record becomes a card with its values one above the other. You may [choose which values appear](columns.md#cards) on that card.

If your team needs to compare values across records, you may keep the rows on a phone using :rust[`without_stacked_on_mobile`]:go[`WithoutStackedOnMobile`]:php[`withoutStackedOnMobile`]. The table then scrolls sideways:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/without-stacked-on-mobile]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/admin/products.go#tables/layout/without-stacked-on-mobile]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/without-stacked-on-mobile]{meta='title="app/Admin/ProductResource.php"'}

### Laying out a card

To show cards on every screen, :rust[pass your columns to `columns_layout`]:go[pass your columns to `ColumnsLayout`]:php[place the columns in a `Split`, a `Stack` or a `Panel`]. A split puts its parts side by side:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/split]{meta='title="src/admin/resources/products.rs" preview="Two product cards, each with the name at the start and the price at the end."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/split]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/split]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`from`]:go[`From`]:php[`from`] method sets how wide a card must be for this. Below that width, the price moves under the name. The name fills the space that the price leaves because its column uses [:rust[`grow`]:go[`Grow`]:php[`grow`]](columns.md#fitting-the-available-space).

To put parts one above the other, use a stack. You may align its parts using :rust[`alignment`]:go[`Alignment`]:php[`alignment`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/stack]{meta='title="src/admin/resources/products.rs" preview="Product cards with the SKU under the name and the stock under the price."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/stack]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/stack]{meta='title="app/Admin/ProductResource.php"'}

A table of cards has no headings to click. If a column is sortable, the user chooses the order under **Display**.

### Hiding details in a panel

For details that few people need, you may add a :rust[`CollapsiblePanel`]:go[panel]:php[`Panel`] at the foot of the card. To keep it closed until the user presses **Show details**, use :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/panel]{meta='title="src/admin/resources/products.rs" preview="A product card with its panel open on the SKU and the stock, over a card with a Show details button."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/panel]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/panel]{meta='title="app/Admin/ProductResource.php"'}

To start with the panel open, use :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] instead. Without either method, the panel is always open and has no button.

### Placing cards side by side

By default, each card takes a whole line. You may fit more on a line using :rust[`content_grid`]:go[`ContentGrid`]:php[`contentGrid`]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/content-grid]{meta='title="src/admin/resources/products.rs" preview="Two product cards beside each other."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/content-grid]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/content-grid]{meta='title="app/Admin/ProductResource.php"'}

Halogen shows up to this many cards on a line, as long as each has at least `14rem`. To choose the count for each width yourself, pass :rust[a responsive value to the same method]:go[a responsive value to `ResponsiveContentGrid`]:php[an array to the same method]:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/responsive-content-grid]{meta='title="src/admin/resources/products.rs" preview="Three product cards beside each other."'}

::include[../../go/examples/shop/docs/tables/layout/cards/products.go#tables/layout/responsive-content-grid]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/responsive-content-grid]{meta='title="app/Admin/ProductResource.php"'}

The widths are those of the list, not the window. :rust[The list shows one card on a line until it reaches the first width.]:go[The list shows one card on a line until it reaches the first width.]:php[The `default` is the count until the list reaches the first width.]

## Making a table read-only

You may let some users read a table without changing it. Pass a policy ability to :rust[`read_only_for`]:go[`ReadOnlyFor`]:php[`readOnlyFor`]. In this example, only admins may change the catalog:

::include[../../rust/examples/shop/docs/tables/src/layout/mod.rs#tables/layout/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/tables/layout/readonly/products.go#tables/layout/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Policies/ProductPolicy.php#tables/layout/6]{meta='title="app/Policies/ProductPolicy.php"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/6]{meta='title="app/Admin/ProductResource.php"'}

For these users, the table has no actions:php[ except the one that opens the view page], no checkboxes and no [reordering](reordering.md). [Editable columns](editable-columns.md) still show their values, but nobody can change them. Halogen checks the ability on every request and answers a refused change with a `403`.

:::warning
The ability covers the table, not the record's own pages. If the edit page offers an action, the user may still run it there. Halogen asks only your ability here, not the function that [answers before the policies](../users/authorization.md#answering-before-the-policies).
:::

## Wording an empty table

Before the first product, the resource's list reads "No products yet". Users who may add one see a **New product** button there. In any other table, such as one on a record's page, the words are "No products".

A table without records shows no search, filters or **Display**. They come with the first record. If the list has [tabs](tabs-and-saved-views.md), saved views or a filter for deleted records, those stay, so users can look there.

You may explain what belongs in the list using :rust[`empty_state_heading`, `empty_state_description` and `empty_state_icon`]:go[`EmptyStateHeading`, `EmptyStateDescription` and `EmptyStateIcon`]:php[`emptyStateHeading`, `emptyStateDescription` and `emptyStateIcon`]:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-1]{meta='title="src/admin/resources/products.rs" preview="An empty product list with a package icon, No products in the catalog and Products show here once an admin adds them."'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/admin/products.go#tables/layout/empty-state-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/empty-state-1]{meta='title="app/Admin/ProductResource.php"'}

When a search or a filter finds nothing, Halogen keeps the tools, and shows a different message and a button to clear them. A list that opens with [default filters](filters.md#setting-default-values) keeps its tools too, and reads "No products" until someone searches or changes a filter.

### Offering an action

You may offer an action that fills the list using :rust[`empty_state_action`]:go[`EmptyStateAction`]:php[`emptyStateActions`]. The action must be one of the list page's header actions:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-2]{meta='title="src/admin/resources/products.rs" preview="An empty product list with a Sync supplier catalog button at the top of the page and another under No products yet."'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/action/products.go#tables/layout/empty-state-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Tables/EmptyList/ProductResource.php#tables/layout/empty-state-2]{meta='title="app/Admin/ProductResource.php"'}

::include[../../php/examples/shop/docs/app/Tables/EmptyList/SyncSupplierCatalog.php#tables/layout/empty-state-2]{meta='title="app/Admin/Actions/SyncSupplierCatalog.php"'}

:::rust
To offer more than one, call the method again for each action.
:::

:::go
To offer more than one, call the method again for each action.
:::

:::php
To offer more than one, pass each action to the method.
:::

### Using your own component

You may also draw the empty state with a [component of your own](../customization/custom-components.md).

:::rust
First, describe the values that the component receives:
:::

:::go
First, describe the values that the component receives:
:::

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-3]{meta='title="src/admin/components/catalog_empty.rs"'}

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-3]{meta='title="admin/catalog_empty.go"'}

:rust[Then pass the component and the values to `empty_state`]:go[Then pass its name and the values to `EmptyState`]:php[Pass its name and the values that it receives to `emptyState`]:

::include[../../rust/examples/shop/docs/tables/src/layout/empty_state.rs#tables/layout/empty-state-4]

::include[../../go/examples/shop/docs/tables/layout/empty-state/component/catalog_empty.go#tables/layout/empty-state-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/tables/layout.php#tables/layout/empty-state-4]{meta='title="app/Admin/ProductResource.php"'}

Register the component in your [asset module](../customization/custom-components.md) under the name `CatalogEmpty`.

## Available methods

You may use these methods on a table. The last rows list the parts of a card.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Table text | `heading`, `description` | `Heading`, `Description` | `heading`, `description` | Add a heading and a line of text above the table. |
| Row style | `striped`, `column_borders` | `Striped`, `ColumnBorders` | `striped`, `columnBorders` | Shade every other row or draw lines between columns. |
| Row height | `density` | `Density` | `density` | Start with compact or comfortable rows. |
| Row color | `record_color_with` | `RecordColorFunc` | `recordColorUsing` | Tint a row by its record. |
| Actions | `record_actions_position` | `RecordActionsPosition` | `recordActionsPosition` | Put the row's actions before or after the columns. |
| Shared heading | `column_group`, `ColumnGroup` | `ColumnGroup`, `NewColumnGroup` | `ColumnGroup` | Put a heading over several columns. |
| Heading style | `alignment`, `wrap_header` | `Alignment`, `WrapHeader` | `alignment`, `wrapHeader` | Align a group's heading or let it wrap. |
| Row link | `record_url_with`, `without_record_url` | `RecordURLFunc`, `WithoutRecordURL` | `recordUrlUsing`, `withoutRecordUrl` | Choose where a row leads. |
| Row click | `record_click` | `RecordClick` | `recordClick` | Open, preview, select or expand the record. |
| Selection | `selectable` | `Selectable` | `selectable` | Show checkboxes for row actions that read the selection. |
| Expansion | `expand`, `expand_single` | `Expand`, `ExpandSingle` | `expand`, `expandSingle` | Show details under a row. |
| Phones | `without_stacked_on_mobile` | `WithoutStackedOnMobile` | `withoutStackedOnMobile` | Keep rows on a phone. |
| Cards | `columns_layout`, `content_grid` | `ColumnsLayout`, `ContentGrid`, `ResponsiveContentGrid` | `contentGrid` | Show records as cards and set how many fit on a line. |
| Access | `read_only_for` | `ReadOnlyFor` | `readOnlyFor` | Remove changes for the users an ability allows. |
| Empty table | `empty_state_heading`, `empty_state_description`, `empty_state_icon` | `EmptyStateHeading`, `EmptyStateDescription`, `EmptyStateIcon` | `emptyStateHeading`, `emptyStateDescription`, `emptyStateIcon` | Explain what belongs here. |
| First step | `empty_state_action` | `EmptyStateAction` | `emptyStateActions` | Offer a header action in an empty list. |
| Own component | `empty_state` | `EmptyState` | `emptyState` | Draw the empty state yourself. |
| Side by side | `Split`, `from` | `NewSplit`, `From` | `Split`, `from` | Put parts beside each other from a card width. |
| Stack | `Stack`, `alignment` | `NewStack`, `Alignment` | `Stack`, `alignment` | Put parts one above the other. |
| Panel | `CollapsiblePanel`, `collapsible`, `collapsed` | `NewPanel`, `Collapsible`, `Collapsed` | `Panel`, `collapsible`, `collapsed` | Put details on their own surface. |
