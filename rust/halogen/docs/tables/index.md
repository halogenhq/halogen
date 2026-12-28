# Tables

Build a table your team can search, sort and filter on a resource's list page.

## Introduction

A table shows the records on a resource's list page, one in each row. You choose which values your team can compare and which actions they can take.

Which headphones are available, and what do they cost? To answer both questions, the shop lists each product's name, category, price and status:

```rs title="src/admin/resources/products.rs" preview="Products under a search box and Filters and Display buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."
use halogen::form::{Form, TextInput};
use halogen::table::{SelectFilter, Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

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
            .columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::status)
                    .badge()
                    .enum_labels()
                    .enum_colors(),
            ))
            .filters([SelectFilter::new(Product::status).enum_options()])
    }
}
```

The SKU appears under the name, so your team can tell similar products apart. They can choose **Active** in the status filter and click **Price** to see the cheapest products first.

## Choosing the columns

The resource's `table` method receives a `Table` for your model. Pass your columns to `columns` in the order you want them to appear. You may mix up to 32 columns in a tuple. For a single column, or several of one type, pass an array, such as `[TextColumn::new(Product::name)]`.

Each column names the model column it reads. For example, the compiler checks that `Product::price` holds a number before you can call `money`.

Choose a column by what your team needs to see:

- A [text column](text-column.md) shows text, a price in dollars or a status as a badge.
- A [relationship column](relationship-columns.md) shows the category's name or counts a customer's orders. It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.
- There are also columns for [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md).
- An [editable column](editable-columns.md) lets your team change a value in place, for example while they count stock in the warehouse.

### Adding columns to an existing table

You may use `Table::new` to build a table that several pages share. The `columns` method adds columns after the ones the table already has. For example, the warehouse team needs the catalog with one more column for stock:

```rs preview="A catalog with Name and Price followed by Stock, showing 25 headphones and 64 earbuds."
fn catalog() -> Table<Product> {
    Table::new().columns((
        TextColumn::new(Product::name),
        TextColumn::new(Product::price).money("USD"),
    ))
}

pub fn stock_table() -> Table<Product> {
    catalog().columns([TextColumn::new(Product::stock).numeric(0)])
}
```

A table that starts with `Table::new` can't hold relationship columns. Add those in the resource's `table` method.

## Finding records

Your team can only search, filter and sort in the ways you allow. You may add a [search box](searching.md) for a name, or a [filter](filters.md) for a condition your team uses often. The `filters` method in the first example adds a choice of product statuses.

A user only sees the records that the [resource's scope](../resources/index.md) gives them. To keep a value from some users, use a [policy](columns.md#restricting-access-to-a-column). Hiding a column in the browser only saves space.

## Where to go next

- If your team checks the same queue every day, give it a [tab](tabs-and-saved-views.md). Each person can also save a view.
- [Group orders by customer](grouping.md) and total their values.
- Show orders on a [board](board.md) by their status, or sales on a [calendar](calendar.md).
- [Arrange products as cards](layout.md) or let your team [reorder records](reordering.md) by hand.
- [Show categories under their parents](tree.md), and move them from one to another.
- [Build a table from an API](custom-data.md). If the whole collection is small, the browser can search and sort it by itself.

## Available methods

These methods define the table in the examples above. See [columns](columns.md) for the options on each column.

| Option | Method | Does |
|---|---|---|
| Table | `Table::new` | Start a table for a model. |
| Columns | `columns` | Add columns in the order they should appear. |
| Filters | `filters` | Offer ways to narrow the list. |
