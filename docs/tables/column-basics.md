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

Column options control the headers, visibility and placement shared by the table's column types.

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

This customer list makes phone numbers optional and restricts spending figures to admins. Without `label`, headers use the column name in sentence case, such as **Created at**.

**Binds to:** the table's model columns, or the related, aggregate or computed value supplied by a constructor. Each column type limits operations according to that value.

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
| [`url_using`](#url_using) | `Fn(&M) -> Option<String>` | Links each cell |
| [`url_to_related`](#url_to_related) | | Links a relationship's cell to the related record |

Type-specific methods belong to [`TextColumn`](text-column.md), [`IconColumn`](icon-column.md), [`ImageColumn`](image-column.md), [`ColorColumn`](color-column.md) and the [editable columns](editable-cells.md).

## The header

### `label`

Choose literal header text or a catalog key. [Translate a panel](../panels/languages.md) explains catalog labels.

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

Add a help button beside the header. Hover, keyboard focus or a press reveals the explanation, which also supplies its accessible name.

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

Let a header break across lines. Give the count column a narrow width beside the customer name so the label has room for only a few words per line.

```rust,standalone_crate {preview="Customer names beside counts 7 and 1 under an Orders placed this year header wrapped across lines."}
# use app::*;
use halogen::table::{Table, TextColumn};
use crate::models::*;

fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns((
        TextColumn::new(Customer::name),
        TextColumn::count(Customer::orders)
            .label("Orders placed this year")
            .width("1%")
            .wrap_header(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap_header)

## Finding records

### `sortable`

Enable header sorting on column types that support it. Relationship sorting requires `#[belongs_to]`; computed values use `sortable_by`. [Sort a table](sort.md) covers defaults and multi-level ordering.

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

Include text in global search. The method requires `String` or `Option<String>`; other types fail with an error such as "a search can't look in a column of type `i32`". [Search a table](search.md) covers other declarations.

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

Let users show or hide a column through **Columns**, inside **View**. A toggleable column enables that control, and the browser remembers each user's choices.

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

Make a column toggleable but initially hidden. Users reveal it through the column manager.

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

Check a policy ability without a record on every request. Denial withholds the column's schema and values, including its closures, searches, sorts and filters. A separate visible column bound to the same attribute can still expose that attribute.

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

Withhold this declaration for every user, including its schema, values and query operations. Another visible declaration of the same attribute can still expose the value.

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

Show the column at or above a table-container width. `ContainerSize::Md` is 28 rem; sizes run from `Xs` at 20 rem to `Xl7` at 80 rem. This is a layout rule rather than server authorization. [Lay out a table on every screen](layout.md) covers responsive cards.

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

Place header and cell contents at `Start`, `Center` or `End`. Numeric formatting sets end alignment by default.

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

Place content at the `Start`, `Center` or `End` of a tall row. The default is `Center`.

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

Set a CSS width, such as `"8rem"` or `"1%"`. Widths chosen through the column manager take precedence.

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

Give the column the space left by other columns. Within a [`Split`](layout.md#lay-records-out-as-cards), growing parts share space left by parts sized to their content.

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

Choose null placement separately from sort direction. `Nulls::First` puts missing values first; the default places them last on each supported database.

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

Assign a column to the title, description, badge or meta area of a mobile card. Declaring any role switches to explicit placement. [Lay out a table on every screen](layout.md#choose-what-a-card-shows) describes fallback titles and visibility.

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

Rows open the edit page by default, or the View page for a user who has view access alone. A cell can link to another destination.

### `url_using`

Return an optional cell URL from the record. Supported destinations are relative URLs and the `http`, `https`, `mailto` and `tel` schemes. `None` leaves the value unlinked. A cell link takes precedence over its row link.

```rust,ignore
TextColumn::new(Customer::email)
    .url_using(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_using)

### `url_to_related`

Link a relationship value to the related record's authorized edit or View page. Missing or inaccessible records leave the value unlinked.

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_to_related)

## Testing

Use `assert_table_column_exists(Customer::phone)` to inspect columns received by the requesting user. The assertion fails for withheld columns. [Test tables](../testing/tables.md) explains the response helpers.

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
