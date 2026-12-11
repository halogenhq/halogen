---
title: Infolists
description: Display record details through typed read-only entries on View pages, in action modals and beside form fields.
type: explanation
related:
  - infolists/entry-basics
  - infolists/text-entry
  - resources/view-page
  - layouts/section-and-fieldset
  - testing/resources
prerequisites:
  - resources
filament: Infolist
---

An infolist displays a record through read-only entries. A resource uses it for its View page, an action uses it above modal fields, and a form can place individual entries beside editable fields.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

## An infolist in a resource

Declare `infolist` on the resource to choose the entries shown on a product's View page:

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

`view = true` enables the page under the policy's `view` ability. Shop staff can read products while catalog editing stays restricted. [Add a View page](../resources/view-page.md) covers the page and its policy.

## Entries are typed

Entries name model columns such as `Product::price`. Their value types determine the available formatting: money on numbers, date formats on dates and HTML on text. Invalid combinations fail to compile. Entries use the same formatting names as [table columns](../tables/text-column.md).

## The page receives what the entries show

The server computes entry state before sending it to the renderer. The initial `record` contains the route key, record-title attribute and non-lazy entry values. Other model attributes stay on the server. [`visible_for`](entry-basics.md#visible_for) removes a denied entry and its state; route keys and record titles travel independently, so choose nonsensitive columns for them.

## Layouts

Infolists share form layouts: `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs`. Their grid defaults to two columns. [Section, Fieldset and Group](../layouts/section-and-fieldset.md) explains the containers; [`Section::lazy`](entry-basics.md#sectionlazy) defers values until their section becomes visible.

## Where entries show

- **View pages:** the resource's infolist replaces its read-only form. Without an infolist, fields provide the read-only display.
- **Action modals:** `content(Infolist::new().components(..))` places record details above the fields. See [Ask for input in a modal](../actions/modals.md).
- **Forms:** supported entries display facts alongside editable fields without being validated or saved. [Entries in forms](entry-basics.md#entries-in-forms) lists the supported types and restrictions.

## Why it works this way

Halogen keeps Filament’s entry names while describing the display in a typed Rust schema. The server controls which values reach the browser through Inertia props. The renderer can display the record without receiving the whole model.

## Guides

- [Add a View page](../resources/view-page.md)
- [Ask for input in a modal](../actions/modals.md)
- [Write a custom field, column or entry](../extending/custom-components.md)
- [Test resource pages and writes](../testing/resources.md)

## Reference

- [Entry basics](entry-basics.md): shared options, layouts and form entries
- [`TextEntry`](text-entry.md): text, badges, numbers, dates, lists and rich text
- [`IconEntry`](icon-entry.md): icons and boolean indicators
- [`ImageEntry`](image-entry.md): images from URLs or disks
- [`ColorEntry`](color-entry.md): labeled CSS swatches
- [`CodeEntry`](code-entry.md): read-only code and JSON
- [`KeyValueEntry`](key-value-entry.md): text maps as tables
- [`RepeatableEntry`](repeatable-entry.md): entries for related records or JSON items
