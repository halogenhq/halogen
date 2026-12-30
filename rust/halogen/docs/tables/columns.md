# Columns

Choose column headings, control who sees each value and arrange rows on narrow screens.

## Introduction

A column shows one value from each record in your [table](index.md). By default, Halogen looks for its heading in your catalog. If there isn't one, it turns the field name into a heading such as **Created at**.

You may write your own heading using the `label` method. Here, one column counts each customer's orders:

```rs preview="An Orders column holding the two customers’ order counts, 7 and 1."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::count(Customer::orders).label("Orders")])
    }
}
```

The options on this page work on several kinds of columns. Each kind also has its own, such as formatting a [price](text-column.md) or cropping a [photo](image-column.md).

## Explaining a heading

If your team needs to know what a total includes, you may explain it using `header_tooltip`. A help icon appears beside the heading, and the explanation opens when the user hovers over the icon, focuses it or presses it:

```rs preview="Order numbers beside a Total column with $378.00, $129.00 and $64.50 and a help icon beside its heading."
TextColumn::new(Order::total)
    .money("USD")
    .header_tooltip("Shipping included"),
```

A long heading can take up more room than the values below it. To let it continue on a second line, use `wrap_header`:

```rs preview="Customer names beside 7 and 1 under the heading Number of orders placed, split across lines."
fn table(table: Table<Customer>) -> Table<Customer> {
    table.columns((
        TextColumn::new(Customer::name),
        TextColumn::count(Customer::orders)
            .label("Number of orders placed")
            .width("1%")
            .wrap_header(),
    ))
}
```

## Sorting and searching

To let your team sort the table by clicking a heading, use `sortable`:

```rs preview="A Placed at column of order dates and times under a sortable header."
TextColumn::new(Order::placed_at).date_time().sortable(),
```

By default, records without a value come last in both directions. If you're packing orders, you may want those that haven't shipped to come first. Pass `Nulls::First` to `sort_nulls`:

```rs preview="A Shipped at column sorted with an empty date above November 15, 2026."
TextColumn::new(Order::shipped_at)
    .date_time()
    .sortable()
    .sort_nulls(Nulls::First),
```

If the table uses [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable), only make a column sortable if every record has a value for it.

To include a column in the table's search, use `searchable`:

```rs preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search by Email box."
TextColumn::new(Customer::email).searchable(),
```

You may also give a column [its own search box](searching.md#giving-a-column-its-own-search-box).

## Letting users choose their columns

If some people need a column and others don't, you may make it `toggleable`. Your team can then hide it under **Display**:

```rs preview="The open Columns menu with Created at selected."
TextColumn::new(Customer::created_at).date().toggleable(),
```

To leave a column hidden until someone chooses it, use `toggleable_hidden_by_default`:

```rs preview="The open Columns menu with Name visible and Phone unchecked."
TextColumn::new(Customer::phone).toggleable_hidden_by_default(),
```

The browser remembers each user's choices for the resource.

:::warning
A column hidden by default still reaches the browser. If only some users may read it, check a policy ability instead.
:::

## Restricting access to a column

If only some users may see a column, pass a policy ability to `visible_for`. The ability receives the user without a record, since it decides about the whole column:

```rs
TextColumn::sum(Customer::orders, Order::total)
    .money("USD")
    .visible_for(ReportPolicy::view_revenue),
```

For example, only admins may see how much a customer has spent. Here is the policy and the customer table as a member of staff sees it:

```rs title="src/admin/resources/customers.rs" preview="Customers under a search box and a Display button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."
use halogen::form::{Form, TextInput};
use halogen::table::{ContainerSize, Table, TextColumn};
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
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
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
```

Halogen checks the ability on every request. For a user who doesn't pass, the server leaves out the column and its values. They can't search, sort or filter by it either.

To leave a column out for everyone, use the `hidden` method:

```rs
TextColumn::new(Customer::phone).hidden(),
```

## Fitting the available space

If a column is useful only when there's room, you may set a minimum size using `visible_from`. Halogen measures the table and not the window, so the same table can show fewer columns in a side panel:

```rs preview="A Name column with Country beside it."
TextColumn::new(Customer::country).visible_from(ContainerSize::Md),
```

When rows turn into [cards](#cards), a card may still show the column.

To set a column's width, pass a CSS value to `width`. In this example, the order number takes up `8rem`:

```rs preview="A narrow Number column beside a delivery note that wraps."
TextColumn::new(Order::number).width("8rem"),
```

To give a column the space the others leave, use `grow`. This also works inside a [split](layout.md#laying-out-a-card):

```rs preview="A Number column beside a Notes column that fills the rest of the row."
TextColumn::new(Order::notes).line_clamp(2).grow(),
```

### Aligning the values

Text starts at the start of its column. Counts, sums and averages of related records line up at the end, as do numbers that you [format](text-column.md#text-formatting). To move the values of a column, use `alignment`. The heading follows them:

```rs preview="Customer names beside a Country column, whose values line up at the end of their cells."
TextColumn::new(Customer::country).alignment(Alignment::End),
```

By default, values sit in the middle of a tall row. To line up a date with the first line of a note, use `vertical_alignment`:

```rs preview="A placement date aligned with the top of a delivery note that takes several lines."
TextColumn::new(Order::placed_at)
    .date_time()
    .vertical_alignment(VerticalAlignment::Start),
```

### Choosing what appears on a card

When the table is too narrow for rows, such as on a phone, Halogen shows a card for each record. By default, the card's heading is the record title or the first plain text column. The card also shows a badge, an image and up to two more values if the table has them.

You may choose the heading and the line below it using `card_title` and `card_description`. Use `card_badge` for the badge that starts the last line, and `card_meta` for each fact after it. If several columns have a badge, the first one with a value starts the line and the others follow it:

```rs preview="Order 10263 with its destination, status badge and total. On a narrow screen, they form a card."
TextColumn::new(Order::number).card_title(),
TextColumn::new(Order::shipping_country).card_description(),
TextColumn::new(Order::status).badge().card_badge(),
TextColumn::new(Order::total).money("USD").card_meta(),
```

If you narrow your browser window, the example turns into a card.

A card leaves out a fact that's empty, unless its column has a placeholder. Once you assign a place to any column, the card shows only the columns with a place and the one that links to the record. You may also [put a photo beside the title](image-column.md#card_image).

## Linking a cell

You may link a text or icon cell to a different address for each record using `url_with`. Here, clicking a customer's email address opens a message to them:

```rs preview="Two linked customer email addresses under the Email heading."
TextColumn::new(Customer::email).url_with(|customer: &Customer| {
    Some(format!("mailto:{}", customer.email))
}),
```

The function runs on the server for each row. If a row should keep its usual link, return `None`.

By default, the link opens in the same tab. To keep the table open, add `open_url_in_new_tab`.

### Linking to a related record

If the text comes from a [related record](relationship-columns.md), you may link to that record's page using `url_to_related`. This example opens the page in a new tab:

```rs preview="A Customer column with links to Ethan Carter and Poppy Turner."
TextColumn::relationship(Order::customer, Customer::name)
    .label("Customer")
    .url_to_related()
    .open_url_in_new_tab(),
```

The relationship must point to one record, and its model must have a resource in the panel. For a belongs-to relationship, the foreign key must hold the related record's primary key.

The link opens the page that [the row of the record's own list](layout.md#choosing-what-a-click-does) opens: the edit page, or the view page if the user may only view the record. If the scope or policy rules out both, the user sees the text alone. Halogen looks up the related records of a page together, so a long page doesn't mean a query for each row.

## Available methods

These are the options you may use on a column. Sorting, searching and links depend on the kind of column and where its value comes from.

| Option | Method | Does |
|---|---|---|
| Heading | `label` | Choose the text above the values. |
| Help | `header_tooltip` | Explain a heading with a help icon. |
| Long headings | `wrap_header` | Let a heading take several lines. |
| Sorting | `sortable`, `sort_nulls` | Allow sorting and place missing values first or last. |
| Search | `searchable` | Look for matches in this column. |
| User choice | `toggleable`, `toggleable_hidden_by_default` | Let each user show or hide the column. |
| Access | `visible_for`, `hidden` | Check an ability or omit the column for everyone. |
| Container | `visible_from` | Show the column when the table has room. |
| Width | `width`, `grow` | Set a width or fill the remaining space. |
| Alignment | `alignment`, `vertical_alignment` | Position the heading and the values. |
| Cards | `card_title`, `card_description`, `card_badge`, `card_meta` | Choose which values appear on a card and where. |
| Links | `url_with`, `open_url_in_new_tab` | Choose a cell's destination and tab. |
| Relationship | `url_to_related` | Link to the related record's page. |
