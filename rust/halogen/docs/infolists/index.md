# Infolists

Choose what your team reads on a record's View page, in a confirmation or beside the fields of a form.

## Introduction

An infolist shows one record for your team to read. Every value has a label, and nobody can edit it. Each of these values is called an entry.

By default, a resource's [View page](../resources/viewing-records.md) shows the form with its fields locked. If reading a record calls for other values or another layout, you may give the page an infolist.

For example, someone checks a product before the shop publishes it. They need its photos, status, category, price and stock on one page:

```rs title="src/admin/resources/products.rs" preview="Two overlapping photos of headphones above a green Active badge, the category Headphones, a price of $249.00 and 25 units in stock."
use halogen::entries::{ImageEntry, Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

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

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            ImageEntry::new(Product::images)
                .alt("Photo of the product")
                .disk("public")
                .stacked()
                .column_span_full(),
            TextEntry::new(Product::status)
                .badge()
                .enum_labels()
                .enum_colors(),
            TextEntry::relationship(Product::category, Category::name)
                .label("Category"),
            TextEntry::new(Product::price).money("USD"),
            TextEntry::new(Product::stock).numeric(0).suffix(" units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

The infolist changes the View page only. The form and the table hold just the product's name here, because that's all the team edits and searches for.

## Defining an infolist

Your resource's `infolist` method receives an `Infolist` for the model. Pass the entries to `components` in the order you want them to appear. One tuple takes up to 32 entries, and a section or a grid counts as one. For a single entry, pass an array, such as `[TextEntry::new(Product::name)]`.

Each entry names the column it reads, and the compiler checks that it can show the column. For example, it accepts `money` on a price and rejects it on a name.

You may arrange the entries in [sections and tabs](../forms/sections.md) or in [grids and groups](../forms/layout.md), as in a form. To change the number of columns, see [entries](entries.md#arranging-entries-in-columns).

## How an entry differs from a field

The browser sends a field's value back when your team saves the form. It never sends back the value of an entry. This means you may show a calculated margin without accepting one from the user.

An entry can also read other records, such as the customer of an order. If the panel has a resource for them, Halogen checks its `view_any` ability and applies its query scope. A user who can't list the customers receives none of them.

:::warning
If you don't register a resource for the related model, there is nothing to check. Halogen then loads the relationship as it is.
:::

## Where you may use an infolist

- **The View page.** The infolist fills the page, as in the example above.
- **A confirmation.** Pass an infolist to the `content` method of a [record action](../actions/modals.md#showing-the-record). The modal shows it above the action's own fields. It can only read the record itself, so leave out relationships and sections that load later.
- **A table row.** Pass an infolist to the table's `expand` method, and each row [opens to show it](../tables/layout.md#expanding-a-row).
- **A form.** You may place a [single entry between the fields](entries.md#using-an-entry-in-a-form), such as the date an order was placed.

In a table or an action, start the infolist yourself with `Infolist::new()` and add the entries to it. To check an infolist in a test, call `to_schema`, which returns what the browser receives.

## Choosing an entry

Every entry has the same [methods for labels, links and access](entries.md). Choose the entry by the value you want to show:

- For text, dates, amounts and lists, use a [text entry](text-entry.md). It can also show a related or calculated value.
- For a status or a yes or no answer, use an [icon entry](icon-entry.md).
- For photos, use an [image entry](image-entry.md).
- For PDFs, recordings and other files, use a [file entry](file-entry.md).
- For a color or a number with a target, use a [color or progress entry](color-and-progress-entries.md).
- For numbers over time, such as orders per month, use a [sparkline entry](sparkline-entry.md).
- For JSON or a table of specifications, use a [code or key-value entry](code-and-key-value-entries.md).
- For a customer's orders or addresses, use a [repeatable entry](repeatable-entry.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Infolist | `infolist` on the resource | Give the View page its own layout. |
| Entries | `Infolist::new`, `components` | Start an infolist and add the entries in order. |
| Columns | `columns` | Set how many columns the entries share. |
