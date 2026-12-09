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

An infolist presents a record through read-only entries. Each entry shows a value under a label. A resource’s `infolist` lays out its View page. An action’s modal shows one above its fields, and a form can hold entries among its fields.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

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

An entry names a model column, `Product::price`, never the string `"price"`, and its options exist only where the column's type suits them: `money("USD")` on a number, `date_time()` on a timestamp, `html()` on text, `boolean()` on a `bool`. Anything else is a compile error that names the type. Entries share formatting and option names with [table columns](../tables/text-column.md).

## The page receives what the entries show

The server computes the entries’ values. The initial `record` holds the route key, the record-title attribute and the entries outside lazy sections. Other model columns stay on the server. [`visible_to`](entry-basics.md#visible_to) leaves an entry out of the schema and its computed state out of the response. Keep sensitive columns out of the record title and route key, which the page receives independently. A relationship entry loads its relation through the related resource's query scope and policy, in one query per relation. [Entry basics](entry-basics.md) lists what every entry takes.

## Layouts

An infolist lays its entries out on a grid of two columns, which `infolist.columns(3)` changes, and takes the layouts that a form takes: `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs` (see [Section, Fieldset and Group](../forms/section-and-fieldset.md)). A section can wait to load its entries until it scrolls into view, with [`Section::lazy`](entry-basics.md#sectionlazy).

## Where entries show

- **The View page.** With an `infolist`, the page shows its entries. Without one, it shows the form read-only. Most fields show their values as text; uploads, repeaters and other structured fields keep their read-only controls.
- **An action's modal.** `content(Infolist::new().components(..))` on an action's definition shows the record's entries above the modal's fields, as an order to ship. See [Ask for input in a modal](../actions/modals.md).
- **A form.** A `TextEntry`, `IconEntry`, `ColorEntry`, `CodeEntry` or `KeyValueEntry` can sit among the fields, which the form never validates or saves (see [Entries in forms](entry-basics.md#entries-in-forms)).

## Why it works this way

Halogen keeps Filament's entry names and sends the renderer a schema with the entries' values as Inertia props. The server applies visibility rules before building those props. The browser needs no copy of the whole model to display the record.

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
