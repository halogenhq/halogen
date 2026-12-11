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

Shared column options determine the headers, placement and access rules of values in a list.

## Usage

Configure a customer list whose phone column is optional and whose spending figures require an admin ability.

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
                .visible_for(ReportPolicy::view_revenue),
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

**Binds to:** All table column constructors; their value types determine which query and formatting methods compile.

**Compiles only on:** the concrete column’s model and value bounds. Shared layout settings do not widen them.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | `impl Into<Label>` | Sets the header. |
| [Sorting](#sortable) | `sortable` | — | Lets users sort by the column. |
| [Search](#searchable) | `searchable` | — | Adds the column to the table's search. |
| [User visibility](#toggleable) | `toggleable` | — | Lets users hide or show the column. |
| [Initially hidden columns](#toggleable_hidden_by_default) | `toggleable_hidden_by_default` | — | Lets users hide or show the column. |
| [Policy access](#visible_for) | `visible_for` | a policy method without a record | Shows the column to the users it allows. |
| [Withheld columns](#hidden) | `hidden` | — | Shows the column to nobody. |
| [Minimum container width](#visible_from) | `visible_from` | `ContainerSize` | Shows the column once the table is that wide. |
| [Horizontal alignment](#alignment) | `alignment` | `Alignment` | Places the content within each cell. |
| [Vertical alignment](#vertical_alignment) | `vertical_alignment` | `VerticalAlignment` | Places the content within a tall row. |
| [Column width](#width) | `width` | `impl Into<String>` | Fixes the column's CSS width. |
| [Remaining width](#grow) | `grow` | — | Gives the column the width the others leave. |
| [Header help](#header_tooltip) | `header_tooltip` | `impl Into<String>` | Explains the column beside its header. |
| [Wrapped headers](#wrap_header) | `wrap_header` | — | Breaks a long header over several lines. |
| [Empty sort values](#sort_nulls) | `sort_nulls` | `Nulls` | Puts the records without a value first. |
| [Card title](#card_title-card_description-card_badge-card_meta) | `card_title` | — | Places the column on a record's card on a phone. |
| [Card description](#card_title-card_description-card_badge-card_meta) | `card_description` | — | Places the column on a record's card on a phone. |
| [Card badge](#card_title-card_description-card_badge-card_meta) | `card_badge` | — | Places the column on a record's card on a phone. |
| [Card meta](#card_title-card_description-card_badge-card_meta) | `card_meta` | — | Places the column on a record's card on a phone. |
| [Value links](#url_with) | `url_with` | `Fn(&M) -> Option<String>` | Links each cell. |
| [Related record links](#url_to_related) | `url_to_related` | — | Links a relationship's cell to the related record. |

These options are shared by the family’s builders.

## The header

### Label

Give the control a literal label or an application catalog key. Without one, the stored column name becomes sentence case. Use an explicit label for generated relationship names.

```rust,standalone_crate {preview="An Orders column holding the two customers' order counts, 7 and 1."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).label("Orders")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.label)

### Header help [#header_tooltip]

Set `header_tooltip` to put a help trigger beside the header. Hover, focus or activation reveals the explanation.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.header_tooltip)

### Wrapped headers [#wrap_header]

Call `wrap_header()` to let the heading occupy several lines. It is useful with an intentionally narrow numeric column.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.wrap_header)

## Finding records

### Sorting [#sortable]

Calling `sortable()` exposes the stored value in the header and **Sort by** menu. The server accepts only declared sorts. See [Sort a table](sort.md) for defaults, multiple levels and stable page ordering.

```rust,standalone_crate {preview="A Placed at column of order dates and times under a sortable header, with a View button above the list."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::placed_at).date_time().sortable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sortable)

### Search [#searchable]

Calling `searchable()` includes a text value in table search. Column-level text search requires `String` or `Option<String>`. Lists do not become searchable JSON contents. [Search a table](search.md) covers matching and indexed modes.

```rust,standalone_crate {preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search Email box."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::email).searchable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.searchable)

## Visibility

### User visibility [#toggleable]

Call `toggleable()` to add the column to **Columns** inside **View**. The browser remembers the user’s choice; server authorization still determines whether it can be offered.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::created_at).date().toggleable()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable)

### Initially hidden columns [#toggleable_hidden_by_default]

Call `toggleable_hidden_by_default()` to offer a column in the manager while leaving it hidden on the initial layout. Users can reveal it.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).toggleable_hidden_by_default()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.toggleable_hidden_by_default)

### Policy access [#visible_for]

Pass a record-free policy ability to `visible_for`. It runs on each request. Denial removes this column’s schema, values, closures and query operations. Another visible column bound to the same attribute can still expose that attribute.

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
    .visible_for(ReportPolicy::view_revenue)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_for)

### Withheld columns [#hidden]

Call `hidden()` to withhold this declaration for every user. Its schema, values and query operations are omitted. Another visible declaration can still expose the same stored attribute.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::phone).hidden()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.hidden)

### Minimum container width [#visible_from]

Use `visible_from(ContainerSize::Md)` to hide a column below the chosen table-container width. `Md` is 28rem. This is a presentation rule and does not withhold data from the browser.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::country).visible_from(ContainerSize::Md)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_from)

## Look

### Horizontal alignment [#alignment]

Choose `Alignment::Start`, `Center` or `End` for headers and cells. Numeric formatting uses end alignment unless you choose another alignment.

```rust,standalone_crate {preview="An Orders count column with the counts 7 and 1 set at the end of their cells."}
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::count(Customer::orders).alignment(Alignment::End)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.alignment)

### Vertical alignment [#vertical_alignment]

Choose `VerticalAlignment::Start`, `Center` or `End` for content in a tall row. The default is `Center`.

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

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.vertical_alignment)

### Column width [#width]

Supply a CSS width such as `8rem` or `1%`. A width chosen in the column manager takes precedence.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).width("8rem")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.width)

### Remaining width [#grow]

Call `grow()` to allocate space left by content-sized siblings. In a split layout, growing parts share that remaining width.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::notes).line_clamp(2).grow()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.grow)

### Empty sort values [#sort_nulls]

Use `sort_nulls(Nulls::First)` to place missing values first. The default is last in either direction across the supported databases.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::shipped_at).date_time().sortable().sort_nulls(Nulls::First)
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.sort_nulls)

### Mobile card roles [#card_title-card_description-card_badge-card_meta]

Assign title, description, badge and metadata roles for the phone card. Any explicit role selects explicit placement. Hiding a column in the column manager hides it on cards too. See [Lay out a table on every screen](layout.md).

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Order>) -> Table<Order> { table.columns((
TextColumn::new(Order::number).card_title()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.card_title)

## Links

### Value links [#url_with]

Return an optional URL from a typed record closure to link each cell. The server applies its URL scheme checks. The destination is separate from the row’s default record URL.

```rust,ignore
TextColumn::new(Customer::email)
    .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_with)

### Related record links [#url_to_related]

Call `url_to_related()` on a relationship column to link its displayed value to the related resource’s authorized page. With no permitted destination, the value remains plain text.

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[API reference](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_to_related)

## Testing

Use a resource-typed assertion such as `assert_table_column_exists` to check declarations. For policy access, assert the column and stored attribute are absent for the denied user. [Test tables](../testing/tables.md) covers typed list assertions.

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

- How-to: [Lay out a table on every screen](layout.md)
- Explanation: [Tables, queries and filters](index.md)
- Testing: [Test tables](../testing/tables.md)
