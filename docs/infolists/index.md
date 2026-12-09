---
title: Infolists
description: Read-only entries that show a record on its View page, in an action's modal and among a form's fields, laid out as forms are.
type: concept
related:
  - infolists/entry-basics
  - infolists/text-entry
  - resources/view-page
  - forms/section-and-fieldset
  - testing/resources
prerequisites:
  - resources
filament: Infolist
---

An infolist shows a record and lets nobody change it. It is a list of entries, each showing one value of the record under a label: a product's name, its price as money, its status as a badge, its photos, its specifications as a table. A resource's `infolist` lays out the record's View page, an action's modal shows one above its fields, and a form can hold a few entries among its fields.

![A product's View page in Shop: the name as a headline, the photos side by side, a status badge, the price and the stock, the color swatches and the specifications table](/previews/infolists/index.png)

## An infolist in a resource

Shop's team reads a product on its View page, `/admin/products/aria-headphones`, rather than in its form:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ImageEntry, Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasColor, HasOptions};

use crate::models::{Category, Product, ProductPolicy, ProductStatus};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    view = true,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((TextInput::new(Product::name).required(),))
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
                .labels(ProductStatus::options())
                .colors(ProductStatus::colors()),
            TextEntry::relationship(Product::category, Category::name).label("Category"),
            TextEntry::new(Product::price).money("USD"),
            TextEntry::new(Product::stock).numeric(0).suffix(" units"),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

`view = true` lets the policy's `view` method open the page, so the staff, who may not edit the catalog, still read it. [Add a View page](../resources/view-page.md) covers the page itself, its header and its policy.

## Entries are typed

An entry names a model column, `Product::price`, never the string `"price"`, and its options exist only where the column's type suits them: `money("USD")` on a number, `date_time()` on a timestamp, `html()` on text, `boolean()` on a `bool`. Anything else is a compile error that names the type. Entries share their formatting and their option names with [table columns](../tables/text-column.md), so a value reads the same on the list and on the record's page.

## The page receives what the entries show

The server works out every entry's value before the page leaves it, and the page's record holds those values and nothing else: no form field, no column that no entry shows. An entry that [`visible_to`](entry-basics.md#visible_to) withholds from a user is missing from both the schema and the record, so the browser never receives it. A relationship entry loads its relation through the related resource's query scope and policy, in one query per relation. [Entry basics](entry-basics.md) lists what every entry takes.

## Layouts

An infolist lays its entries out on a grid of two columns, which `infolist.columns(3)` changes, and takes the layouts that a form takes: `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs` (see [Section, Fieldset and Group](../forms/section-and-fieldset.md)). A section can wait to load its entries until it scrolls into view, with [`Section::lazy`](entry-basics.md#sectionlazy).

## Where entries show

- **The View page.** With an `infolist`, the page shows its entries. Without one, it shows the form read-only, each field as the value an entry would show.
- **An action's modal.** `content(Infolist::new().components(..))` on an action's definition shows the record's entries above the modal's fields, as a comment to approve. See [Ask for input in a modal](../actions/modals.md).
- **A form.** A `TextEntry`, `IconEntry`, `ColorEntry`, `CodeEntry` or `KeyValueEntry` can sit among the fields, which the form never validates or saves (see [Entries in forms](entry-basics.md#entries-in-forms)).

## Why it works this way

Filament's infolists render on the server inside a Livewire component that holds the whole model. Halogen keeps Filament's names, `TextEntry`, `RepeatableEntry`, `placeholder`, `inline_label`, but sends the renderer a schema and the entries' values as Inertia props. What the page doesn't show never leaves the server, a policy decides each entry before the props are built, and the compiler checks every option against the column's type.

## Guides

- [Add a View page](../resources/view-page.md)
- [Ask for input in a modal](../actions/modals.md)
- [Write a custom field, column or entry](../extending/custom-components.md)
- [Test resource pages and writes](../testing/resources.md)

## Reference

- [Entry basics](entry-basics.md): the options of every entry, layouts and entries in forms
- [`TextEntry`](text-entry.md): text, numbers, dates, badges, lists, HTML, and relations
- [`IconEntry`](icon-entry.md): a value as an icon, a `bool` as a check or a cross
- [`ImageEntry`](image-entry.md): images from a URL or a disk
- [`ColorEntry`](color-entry.md): CSS colors as swatches
- [`CodeEntry`](code-entry.md): code and JSON, highlighted
- [`KeyValueEntry`](key-value-entry.md): a JSON map as a table
- [`RepeatableEntry`](repeatable-entry.md): entries repeated for each related record or list item
