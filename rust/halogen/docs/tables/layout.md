# Layout

Style a table's rows, choose what a click does, show records as cards and word an empty list.

## Introduction

A table shows a row for each record and a column for each value. If your team needs to know what a list is for, you may give the table a `heading` and a `description`:

```rs title="src/admin/resources/products.rs" preview="A Stock count heading over a line of text and two products with their stock."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .heading("Stock count")
            .description("Compare each shelf with these numbers.")
            .columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::stock),
            ))
    }
}
```

To size, align or hide a single column, use the methods that [every column](columns.md) has.

## Styling the rows

To help the eye follow a wide row, you may shade every other record using `striped`:

```rs title="src/admin/resources/products.rs" preview="Three products with a shaded row in the middle."
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::stock),
    ))
    .striped()
```

You may also draw a line between the columns using `column_borders`:

```rs title="src/admin/resources/products.rs" preview="A line between the Name and Stock columns."
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::stock),
    ))
    .column_borders()
```

By default, rows are compact. For taller rows, pass `TableDensity::Comfortable` to `density`:

```rs title="src/admin/resources/products.rs" preview="Two products in taller rows."
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::stock),
    ))
    .density(TableDensity::Comfortable)
```

Your team may change the density for themselves under **Display**.

### Coloring a row

You may tint a row by the state of its record using `record_color_with`. This list marks the products that run low:

```rs title="src/admin/resources/products.rs" preview="A red tint behind the product with 25 units left."
use halogen::Color;
use halogen::table::{Table, TextColumn};

use crate::models::*;

pub fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((
            TextColumn::new(Product::name),
            TextColumn::new(Product::stock),
        ))
        .record_color_with(|product: &Product| {
            (product.stock < 30).then_some(Color::Danger)
        })
}
```

The function runs on the server for each row. To leave a row as it is, return `None`. On a phone and on a [board](board.md), the record's card takes the tint.

Not everyone can tell two colors apart, so show a column that says the same, as the stock does here.

### Placing the row's actions

By default, a row's actions come after its last column. To put them between the checkbox and the first column, pass `BeforeColumns` to `record_actions_position`:

```rs title="src/admin/resources/products.rs" preview="An actions button before each product’s name."
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::stock),
    ))
    .record_actions_position(RecordActionsPosition::BeforeColumns)
```

To put them before the checkbox as well, use `BeforeCells`. In each position, the actions stay in view while a wide table scrolls sideways.

## Grouping columns under a heading

You may put one heading over several columns using `column_group`. The table shows the group after its other columns:

```rs title="src/admin/resources/orders.rs" preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."
table.column_group(ColumnGroup::new(
    "Fulfilment",
    (
        TextColumn::new(Order::shipping_country).label("Ships to"),
        TextColumn::new(Order::shipped_at)
            .date_time()
            .placeholder("Not yet"),
    ),
))
```

By default, the heading sits in the center on one line. You may move it with `alignment`. If the heading is longer than its columns, `wrap_header` lets it take several lines:

```rs title="src/admin/resources/orders.rs" preview="A Fulfilment and delivery heading at the start of the Ships to and Shipped at columns."
table.column_group(
    ColumnGroup::new(
        "Fulfilment and delivery",
        (
            TextColumn::new(Order::shipping_country).label("Ships to"),
            TextColumn::new(Order::shipped_at)
                .date()
                .placeholder("Not yet"),
        ),
    )
    .alignment(Alignment::Start)
    .wrap_header(),
)
```

## Letting users arrange the columns

Your team can show, hide, reorder, pin and resize a table's columns under **Display**, once at least one column is [toggleable](columns.md#letting-users-choose-their-columns):

```rs title="src/admin/resources/orders.rs" preview="A list of orders with a Display button, whose panel lists Number, Status and Total with a checkbox and a pin each."
use halogen::table::{Table, TextColumn};

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table.columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::status).toggleable(),
        TextColumn::new(Order::total).money("USD").toggleable(),
    ))
}
```

The browser remembers each user's choices, and **Reset layout** brings yours back. If the table has ten columns or more, the panel also has a search box.

## Choosing what a click does

By default, clicking a row opens the record's edit page. If the user may only view the record, it opens the view page instead.

You may send the user to another address using `record_url_with`. Here, a click opens the product's page in the store:

```rs title="src/admin/resources/products.rs"
table
    .columns([TextColumn::new(Product::name)])
    .record_url_with(|product: &Product| {
        (product.status == ProductStatus::Active)
            .then(|| format!("/products/{}", product.slug))
    })
```

Return `None` for a record that shouldn't link anywhere. The address may be relative, or start with `http`, `https`, `mailto` or `tel`. A row with any other address isn't a link.

To leave every row without a link, use `without_record_url`. The row's actions still open the record:

```rs title="src/admin/resources/products.rs"
table
    .columns([TextColumn::new(Product::name)])
    .without_record_url()
```

### Previewing a record

If your team reads many orders in a row, you may keep them on the list. Pass `RecordClick::Preview` to `record_click` to open the view page in a modal, under the [title of the record](../resources/labels-and-urls.md#name-individual-records):

```rs title="src/admin/resources/orders.rs"
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .record_click(RecordClick::Preview)
```

### Selecting a record

If your team mostly picks rows for a [bulk action](../actions/bulk-actions.md), a click anywhere on a row may select it. Pass `RecordClick::Select`:

```rs title="src/admin/resources/orders.rs" preview="Two orders, the first one selected, with a Delete button in the header."
table
    .columns((
        TextColumn::new(Order::number),
        TextColumn::new(Order::total).money("USD"),
    ))
    .record_click(RecordClick::Select)
```

The table needs a bulk action for this. Without one, you may make the table `selectable` and [read the selection from a row's action](../actions/bulk-actions.md#reading-the-selection-from-a-row).

### Expanding a row

Some details are only useful for one record at a time. You may put them under the row using `expand`, which takes an [infolist](../infolists/index.md):

```rs title="src/admin/resources/orders.rs" preview="A button before each order’s number that shows its delivery note."
use halogen::entries::{Infolist, TextEntry};
use halogen::table::{RecordClick, Table, TextColumn};

use crate::models::*;

pub fn table(table: Table<Order>) -> Table<Order> {
    table
        .columns((
            TextColumn::new(Order::number),
            TextColumn::new(Order::total).money("USD"),
        ))
        .expand(
            Infolist::new()
                .components([TextEntry::new(Order::notes).label("Delivery note")]),
        )
        .expand_single()
        .record_click(RecordClick::Expand)
}
```

A button at the start of each row opens the details, and Halogen only loads them then. In this example, a click on the row opens them too.

To close one row when the user opens another, use `expand_single`.

### In widgets and relation managers

A [table widget](../widgets/dashboards.md#table-widgets) uses the address that you set here. Without one, its rows open the record's own page, even if a click previews or selects a record on the list.

A [relation manager](../resources/managing-relationships.md) has a table of its own, so set the address on that table. Without one, clicking a row opens the form of its **Edit** button, or else of its **View** button. If the user has neither, a click does nothing.

## Showing records as cards

On a phone, each record becomes a card with its values one above the other. You may [choose which values appear](columns.md#cards) on that card.

If your team needs to compare values across records, you may keep the rows on a phone using `without_stacked_on_mobile`. The table then scrolls sideways:

```rs title="src/admin/resources/products.rs"
table
    .columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::price).money("USD"),
        TextColumn::new(Product::stock),
    ))
    .without_stacked_on_mobile()
```

### Laying out a card

To show cards on every screen, pass your columns to `columns_layout`. A split puts its parts side by side:

```rs title="src/admin/resources/products.rs" preview="Two product cards, each with the name at the start and the price at the end."
table.columns_layout([Split::new((
    TextColumn::new(Product::name)
        .weight(FontWeight::SemiBold)
        .grow(),
    TextColumn::new(Product::price).money("USD"),
))
.from(ContainerSize::Xs)])
```

The `from` method sets how wide a card must be for this. Below that width, the price moves under the name. The name fills the space that the price leaves because its column uses [`grow`](columns.md#fitting-the-available-space).

To put parts one above the other, use a stack. You may align its parts using `alignment`:

```rs title="src/admin/resources/products.rs" preview="Product cards with the SKU under the name and the stock under the price."
table.columns_layout([Split::new((
    Stack::new((
        TextColumn::new(Product::name).weight(FontWeight::SemiBold),
        TextColumn::new(Product::sku).label("SKU"),
    )),
    Stack::new((
        TextColumn::new(Product::price).money("USD"),
        TextColumn::new(Product::stock).suffix(" units"),
    ))
    .alignment(Alignment::End),
))])
```

A table of cards has no headings to click. If a column is sortable, the user chooses the order under **Display**.

### Hiding details in a panel

For details that few people need, you may add a `CollapsiblePanel` at the foot of the card. To keep it closed until the user presses **Show details**, use `collapsed`:

```rs title="src/admin/resources/products.rs" preview="A product card with its panel open on the SKU and the stock, over a card with a Show details button."
table.columns_layout((
    TextColumn::new(Product::name).weight(FontWeight::SemiBold),
    CollapsiblePanel::new((
        TextColumn::new(Product::sku).label("SKU"),
        TextColumn::new(Product::stock).suffix(" units"),
    ))
    .collapsed(),
))
```

To start with the panel open, use `collapsible` instead. Without either method, the panel is always open and has no button.

### Placing cards side by side

By default, each card takes a whole line. You may fit more on a line using `content_grid`:

```rs title="src/admin/resources/products.rs" preview="Two product cards beside each other."
table
    .columns_layout((
        TextColumn::new(Product::name).weight(FontWeight::SemiBold),
        TextColumn::new(Product::price).money("USD"),
    ))
    .content_grid(2)
```

Halogen shows up to this many cards on a line, as long as each has at least `14rem`. To choose the count for each width yourself, pass a responsive value to the same method:

```rs title="src/admin/resources/products.rs" preview="Three product cards beside each other."
table
    .columns_layout((
        TextColumn::new(Product::name).weight(FontWeight::SemiBold),
        TextColumn::new(Product::price).money("USD"),
    ))
    .content_grid(
        Responsive::new(1)
            .from(ContainerSize::Md, 2)
            .from(ContainerSize::Xl, 3),
    )
```

The widths are those of the list, not the window. The list shows one card on a line until it reaches the first width.

## Making a table read-only

You may let some users read a table without changing it. Pass a policy ability to `read_only_for`. In this example, only admins may change the catalog:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::auth::policy;

use crate::models::{Product, ProductPolicy, User};

pub struct CatalogPolicy;

#[policy]
impl CatalogPolicy {
    /// The staff read the catalog; only admins change it.
    pub fn reads_only(user: &User) -> bool {
        !user.is_admin()
    }
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name).searchable()])
            .read_only_for(CatalogPolicy::reads_only)
    }
}
```

For these users, the table has no actions, no checkboxes and no [reordering](reordering.md). [Editable columns](editable-columns.md) still show their values, but nobody can change them. Halogen checks the ability on every request and answers a refused change with a `403`.

:::warning
The ability covers the table, not the record's own pages. If the edit page offers an action, the user may still run it there. Halogen asks only your ability here, not the function that [answers before the policies](../users/authorization.md#answering-before-the-policies).
:::

## Wording an empty table

Before the first product, the resource's list reads "No products yet". Users who may add one see a **New product** button there. In any other table, such as one on a record's page, the words are "No products".

A table without records shows no search, filters or **Display**. They come with the first record. If the list has [tabs](tabs-and-saved-views.md), saved views or a filter for deleted records, those stay, so users can look there.

You may explain what belongs in the list using `empty_state_heading`, `empty_state_description` and `empty_state_icon`:

```rs title="src/admin/resources/products.rs" preview="An empty product list with a package icon, No products in the catalog and Products show here once an admin adds them."
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name)])
            .empty_state_heading("No products in the catalog")
            .empty_state_description("Products show here once an admin adds them.")
            .empty_state_icon(Icon::PackageOpen)
    }
}
```

When a search or a filter finds nothing, Halogen keeps the tools, and shows a different message and a button to clear them. A list that opens with [default filters](filters.md#setting-default-values) keeps its tools too, and reads "No products" until someone searches or changes a filter.

### Offering an action

You may offer an action that fills the list using `empty_state_action`. The action must be one of the list page's header actions:

```rs title="src/admin/resources/products.rs" preview="An empty product list with a Sync supplier catalog button at the top of the page and another under No products yet."
use halogen::action::{Actions, ResourceAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Product, ProductPolicy, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name).required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns([TextColumn::new(Product::name)])
            .empty_state_action::<SyncSupplierCatalog>()
    }

    fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
        actions.add_resource_action::<SyncSupplierCatalog>()
    }
}

/// Pulls the supplier's catalog into the shop's products, as drafts.
#[derive(Action)]
pub struct SyncSupplierCatalog;

impl ResourceAction<ProductResource> for SyncSupplierCatalog {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Sync supplier catalog")
            .icon(Icon::RefreshCw)
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(ProductPolicy::create(user))
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let synced = supplier::sync_catalog().await?;
        Ok(ActionResult::success(format!(
            "{synced} products synced as drafts."
        )))
    }
}
```

To offer more than one, call the method again for each action.

### Using your own component

You may also draw the empty state with a [component of your own](../customization/custom-components.md).

First, describe the values that the component receives:

```rs title="src/admin/components/catalog_empty.rs"
use halogen::HookComponent;
use serde::Serialize;

/// What `CatalogEmpty` receives as `props`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEmptyProps {
    /// Where the guide to setting up the catalog lives.
    pub guide_url: String,
}

pub struct CatalogEmpty;

impl HookComponent for CatalogEmpty {
    const COMPONENT: &'static str = "CatalogEmpty";
    type Props = CatalogEmptyProps;
}
```

Then pass the component and the values to `empty_state`:

```rs
table.empty_state::<CatalogEmpty>(CatalogEmptyProps {
    guide_url: "https://help.example.com/catalog".into(),
})
```

Register the component in your [asset module](../customization/custom-components.md) under the name `CatalogEmpty`.

## Available methods

You may use these methods on a table. The last rows list the parts of a card.

| Option | Method | Does |
|---|---|---|
| Table text | `heading`, `description` | Add a heading and a line of text above the table. |
| Row style | `striped`, `column_borders` | Shade every other row or draw lines between columns. |
| Row height | `density` | Start with compact or comfortable rows. |
| Row color | `record_color_with` | Tint a row by its record. |
| Actions | `record_actions_position` | Put the row's actions before or after the columns. |
| Shared heading | `column_group`, `ColumnGroup` | Put a heading over several columns. |
| Heading style | `alignment`, `wrap_header` | Align a group's heading or let it wrap. |
| Row link | `record_url_with`, `without_record_url` | Choose where a row leads. |
| Row click | `record_click` | Open, preview, select or expand the record. |
| Selection | `selectable` | Show checkboxes for row actions that read the selection. |
| Expansion | `expand`, `expand_single` | Show details under a row. |
| Phones | `without_stacked_on_mobile` | Keep rows on a phone. |
| Cards | `columns_layout`, `content_grid` | Show records as cards and set how many fit on a line. |
| Access | `read_only_for` | Remove changes for the users an ability allows. |
| Empty table | `empty_state_heading`, `empty_state_description`, `empty_state_icon` | Explain what belongs here. |
| First step | `empty_state_action` | Offer a header action in an empty list. |
| Own component | `empty_state` | Draw the empty state yourself. |
| Side by side | `Split`, `from` | Put parts beside each other from a card width. |
| Stack | `Stack`, `alignment` | Put parts one above the other. |
| Panel | `CollapsiblePanel`, `collapsible`, `collapsed` | Put details on their own surface. |
