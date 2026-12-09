---
title: Column basics
description: Configure shared column labels, visibility, alignment, widths, responsive roles and cell links.
type: reference
related:
  - tables/text-column
  - tables/layout
  - tables/search
  - tables/sort
  - resources/authorization
prerequisites:
  - tables
filament: Column
roadmap: [P26]
---

Column options control headers, visibility and placement across the table's column types.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Customers under a search box and a View button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Alignment, ContainerSize, Table, TextColumn};
use laravel::auth::policy;

use crate::models::{Customer, CustomerPolicy, Order, User};

pub struct ReportPolicy;

#[policy]
impl ReportPolicy {
    /// What customers spend is the admins' business.
    pub fn view_revenue(user: &User) -> bool {
        user.is_admin()
    }
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::phone).toggleable_hidden_by_default(),
            TextColumn::new(Customer::country)
                .sortable()
                .visible_from(ContainerSize::Md),
            TextColumn::count(Customer::orders)
                .label("Orders")
                .alignment(Alignment::End)
                .sortable(),
            TextColumn::sum(Customer::orders, Order::total)
                .label("Spent")
                .money("USD")
                .header_tooltip("Every order's total, shipping included")
                .visible_when(ReportPolicy::view_revenue),
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date()
                .sortable()
                .toggleable(),
        ))
    }
}
# fn main() {}
```

The customers list keeps phone numbers optional in the layout and restricts spending figures to admins. Without `label`, a header uses the column name in sentence case, such as **Created at**.

**Binds to:** the table's model columns, or a constructor's related, aggregate or computed value. Each column type restricts operations according to that value.

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | `impl Into<Label>` | Sets the header |
| [`sortable`](#sortable) | | Lets users sort by the column |
| [`searchable`](#searchable) | | Adds the column to the table's search |
| [`toggleable`](#toggleable), [`toggleable_hidden_by_default`](#toggleable_hidden_by_default) | | Lets users hide or show the column |
| [`visible_when`](#visible_when) | a policy method without a record | Shows the column to the users it allows |
| [`hidden`](#hidden) | | Shows the column to nobody |
| [`visible_from`](#visible_from) | `ContainerSize` | Shows the column once the table is that wide |
| [`alignment`](#alignment) | `Alignment` | Places the content within each cell |
| [`vertical_alignment`](#vertical_alignment) | `VerticalAlignment` | Places the content within a tall row |
| [`width`](#width) | `impl Into<String>` | Fixes the column's CSS width |
| [`grow`](#grow) | | Gives the column the width the others leave |
| [`header_tooltip`](#header_tooltip) | `impl Into<String>` | Explains the column beside its header |
| [`wrap_header`](#wrap_header) | | Breaks a long header over several lines |
| [`sort_nulls`](#sort_nulls) | `Nulls` | Puts the records without a value first |
| [`card_title`](#card_title-card_description-card_badge-card_meta), [`card_description`](#card_title-card_description-card_badge-card_meta), [`card_badge`](#card_title-card_description-card_badge-card_meta), [`card_meta`](#card_title-card_description-card_badge-card_meta) | | Places the column on a record's card on a phone |
| [`url`](#url) | `Fn(&M) -> Option<String>` | Links each cell |
| [`url_to_related`](#url_to_related) | | Links a relationship's cell to the related record |

Column-specific options are documented on [`TextColumn`](text-column.md), [`IconColumn`](icon-column.md), [`ImageColumn`](image-column.md), [`ColorColumn`](color-column.md) and the [editable columns](editable-cells.md).

## The header

### `label`

Sets the header with literal text or a catalog key. [Translate a panel](../panels/languages.md) describes catalog labels.

```rust,standalone_crate {preview="An Orders column holding the two customers' order counts, 7 and 1."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.label)

### `header_tooltip`

Adds a help button beside the header. Hover, keyboard focus or a press reveals the explanation; its accessible name uses that explanation.

```rust,standalone_crate {preview="A Total column of order totals in dollars, $378.00, $129.00 and $64.50, with a help icon beside its header."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::total)
    .money("USD")
    .header_tooltip("Shipping included")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.header_tooltip)

### `wrap_header`

Allows a long header to occupy multiple lines without forcing the column wider.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders placed this year").wrap_header()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap_header)

## Finding records

### `sortable`

Enables user sorting where the column type supports it. Relationship sorting requires `#[belongs_to]`; computed values use `sortable_by`. [Sort a table](sort.md) covers defaults and multi-level orders.

```rust,standalone_crate {preview="A Placed at column of order dates and times under a sortable header, with a View button above the list."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().sortable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### `searchable`

Includes text values in the global search. This method requires `String` or `Option<String>`; another type fails with "a search can't look in a column of type `i32`". [Search a table](search.md) covers other search declarations.

```rust,standalone_crate {preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search Email box."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::email).searchable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

## Visibility

### `toggleable`

Allows users to hide and show the column through **Columns** in **View**. That button appears when at least one column is toggleable, and the browser remembers each user's choices.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::created_at).date().toggleable()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable)

### `toggleable_hidden_by_default`

Makes the column toggleable and initially hidden. Users can reveal it through the column manager.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).toggleable_hidden_by_default()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable_hidden_by_default)

### `visible_when`

Checks a record-free policy ability on each request. A denial withholds the column's schema and values and prevents its closures, searches, sorts and filters from running. If another visible column exposes the same model attribute, that attribute remains available through the visible declaration.

[Control who sees and changes a field](../forms/field-authorization.md) covers form authorization.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# pub struct ReportPolicy;
# #[laravel::auth::policy]
# impl ReportPolicy {
#     pub fn view_revenue(user: &User) -> bool {
#         user.is_admin()
#     }
# }
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::sum(Customer::orders, Order::total)
    .money("USD")
    .visible_when(ReportPolicy::view_revenue)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_when)

### `hidden`

Withholds this column for every user. Its declaration does not expose schema, values or query operations. Another visible declaration of the same model attribute can still expose it.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).hidden()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.hidden)

### `visible_from`

Displays the column from the specified table-container width. `ContainerSize::Md` is 28 rem; sizes range from `Xs` at 20 rem to `Xl7` at 80 rem. This affects layout rather than server authorization. [Lay out a table on every screen](layout.md) explains responsive cards.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::country).visible_from(ContainerSize::Md)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_from)

## Look

### `alignment`

Aligns the header and cell contents at `Start`, `Center` or `End`. Numeric formatting supplies end alignment by default.

```rust,standalone_crate {preview="An Orders count column with the counts 7 and 1 set at the end of their cells."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).alignment(Alignment::End)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.alignment)

### `vertical_alignment`

Places content at the `Start`, `Center` or `End` of a tall row. The default is `Center`.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at)
    .date_time()
    .vertical_alignment(VerticalAlignment::Start)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.vertical_alignment)

### `width`

Sets a CSS width such as `"8rem"` or `"1%"`. A user's column-manager width can override it.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).width("8rem")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.width)

### `grow`

Allocates remaining width to this column. Growing parts of a [`Split`](layout.md#lay-records-out-as-cards) share the space left by fixed-content parts.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).line_clamp(2).grow()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.grow)

### `sort_nulls`

Chooses null placement independently of sort direction. `Nulls::First` places missing values first; the default places them last on every database.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().sortable().sort_nulls(Nulls::First)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_nulls)

### `card_title`, `card_description`, `card_badge`, `card_meta`

Assigns the title, description, badge or meta role on a mobile card. Any explicit role switches the card to explicit column placement. See [Lay out a table on every screen](layout.md#choose-what-a-card-shows) for the fallback title and visibility rules.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).card_title()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.card_title)

## Links

By default, a record row opens its edit page or, for a user with view access alone, its View page. Cell links can lead elsewhere.

### `url`

Computes an optional cell URL from the record. Relative URLs and `http`, `https`, `mailto` and `tel` schemes are supported; `None` leaves the cell unlinked. A cell link takes precedence over the row link.

```rust,ignore
TextColumn::new(Customer::email)
    .url(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url)

### `url_to_related`

Links a relationship value to the related record's authorized edit or View page. Missing or inaccessible related records display the value without a link.

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_to_related)

## Testing

Use `assert_table_column_exists(Customer::phone)` to inspect the columns the requesting user receives. Withheld columns fail this assertion. [Test tables](../testing/tables.md) provides the response helpers.

```rust,no_run,test_harness {title="tests/tables.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_list_exposes_its_declared_values(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.halogen()
        .index::<CustomerResource>()
        .acting_as(&user)
        .await
        .assert_halogen()
        .resource::<CustomerResource>()
        .assert_table_column_exists(Customer::country);
    Ok(())
}
```

## See also

- Reference: [`TextColumn`](text-column.md)
- Guide: [Lay out a table on every screen](layout.md)
- Guide: [Sort a table](sort.md)
- Concept: [Authorization](../core-concepts/authorization.md)
