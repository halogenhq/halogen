---
title: Column basics
description: The options every table column takes, from its header and width to who sees it, whether users can sort, search or hide it, and where it links.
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

Every column of a table, whatever it draws, takes the options on this page: its header, its place and width, who sees it, and whether users can sort, search or hide it.

## Usage

The customers list heads each column, lets users hide the less used ones, and shows what each customer spent to admins alone:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

A column without a `label` is headed by its name in sentence case, so `Customer::created_at` reads **Created at**.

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

Each column type adds options of its own: see [`TextColumn`](text-column.md), [`IconColumn`](icon-column.md), [`ImageColumn`](image-column.md), [`ColorColumn`](color-column.md) and the [editable columns](editable-cells.md).

## The header

### `label`

Sets the header, as words or as a key of the application's catalog, which heads the column in the user's language (see [Translate a panel](../panels/languages.md)).

```rust,standalone_crate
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

Puts a help button beside the header, whose accessible name is the explanation. It shows while the pointer rests on the button or the keyboard focuses it, and a press shows or hides it, so it also works on a touch screen.

```rust,standalone_crate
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

Breaks a long header over several lines rather than widening the column, for a header longer than every value below it.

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

Lets users sort the list by the column, from its header or the **Sort by** select of the list's **View** menu. Each column type defines it, since some sort differently: a relationship column sorts only through a `#[belongs_to]` relation, and a computed column takes `sortable_by` instead. [Sort a table](sort.md) covers multi-level sorts and default orders.

```rust,standalone_crate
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

Adds the column to the table's search box. It compiles only on a text column, a `String` or an `Option<String>`, since the search matches text: on any other type it fails with "a search can't look in a column of type `i32`". [Search a table](search.md) covers the table's own searchable columns, a column's own search box and the search modes.

```rust,standalone_crate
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

Lets each user hide the column from the column manager of the list's **View** menu. The browser keeps each user's choice. The **Columns** button shows only on a table with at least one toggleable column.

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

Starts the column hidden, until a user chooses to show it in the column manager.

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

Shows the column only to the users whom a policy method without a record allows, asked again on each request. To anyone else the column doesn't exist: the server removes its values from the records before it sends them, its closures don't run, and the user can't search, sort or filter by it. The Usage sample shows the **Spent** column to admins alone.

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

[Control who sees and changes a field](../forms/field-authorization.md) does the same for a form's fields. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_when)

### `hidden`

Leaves the column out of the table for everyone: out of its schema, the records the page receives, and its search, sorts and filters.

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

Shows the column only once the table itself is that wide, and hides it in a narrower one. The width is the table's own frame, not the window, so a column shows alike on a list page, in a relation manager beside a form and in a table widget on half a dashboard. `ContainerSize` runs from `Xs`, 20 rem, to `Xl7`, 80 rem; `Md` is 28 rem.

```rust,standalone_crate
# use app::*;
# use halogen::table::*;
# use crate::models::*;
# fn table(table: Table<Customer>) -> Table<Customer> { table.columns((
TextColumn::new(Customer::country).visible_from(ContainerSize::Md)
# ,)) }
# fn main() {}
```

[Lay out a table on every screen](layout.md) covers phones, where every record is a card. [docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.visible_from)

## Look

### `alignment`

Places the header and the content within each cell: `Alignment::Start`, `Center` or `End`. A number formatted with `numeric` or `money` sits at the end without it.

```rust,standalone_crate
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

Places the content within a row that a taller cell stretches. Content sits in the middle unless `VerticalAlignment::Start` keeps it level with the tall cell's first line, or `End` puts it at the bottom.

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

Fixes the column's CSS width, as `"8rem"` or `"1%"`. A user can still set their own width in the column manager.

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

Gives the column the width that a table narrower than its page leaves over, rather than sharing it among every column, as an order's notes take the room beside its short figures. In a [`Split`](layout.md#lay-records-out-as-cards) it takes the width that the other parts leave.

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

Puts the records without a value first when the list sorts by the column, in both directions, with `Nulls::First`. They come last by default on every database, so a sort by **Shipped at** lists the shipped orders before those still waiting.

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

Place the column on the card that stands for each record on a phone: the heading, the line under it, the badge beside it, or the short facts at its foot. Once any column of a table takes a place, the card shows only the placed columns. [Lay out a table on every screen](layout.md#choose-what-a-card-shows) shows the defaults and the rules.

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

A row links to its record's edit page, or its View page for a user who may only view it, with no option. These two link one cell elsewhere.

### `url`

Links each cell to the URL that the closure gives its record, relative or with the `http`, `https`, `mailto` or `tel` scheme, or to nothing for `None`. A cell with its own link takes its clicks, so it never carries the row's link.

```rust,ignore
TextColumn::new(Customer::email)
    .url(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url)

### `url_to_related`

Links a relationship column's cell to the related record's page in the panel, edit or View as the user may, for a user whom the related resource's policy lets reach it. A cell without a related record, or whose record the user can't open, shows the value without a link.

```rust,ignore
TextColumn::relationship(Order::customer, Customer::name).url_to_related()
```

[docs.rs](https://docs.rs/halogen/latest/halogen/table/struct.TextColumn.html#method.url_to_related)

## Testing

A test of a list asserts what a user sees of a column: `assert_can_render_table_columns` for the columns it shows and `assert_can_not_render_table_columns` for those that `visible_when` hides from them. [Test tables](../testing/tables.md) has the helpers and samples.

## See also

- Reference: [`TextColumn`](text-column.md)
- Guide: [Lay out a table on every screen](layout.md)
- Guide: [Sort a table](sort.md)
- Concept: [Authorization](../core-concepts/authorization.md)
