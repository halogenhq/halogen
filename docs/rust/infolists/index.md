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

An infolist shows record facts through typed read-only entries. Use it for a resource’s View page, for details above an action modal’s fields, or for supported display entries beside editable inputs.

```mermaid
flowchart LR
    Record --> Entries[Read-only entries]
    Entries --> Infolist
    Infolist --> View[View page]
    Infolist --> Modal[Action modal]
    Entries --> Form[Form beside editable fields]
```

## An infolist in a resource

Enable View and declare the entries in the resource’s `infolist` method. The policy’s `view` ability controls access to this product page.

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

## Values and layouts

Entries take typed columns. Money formatting requires numbers, date formatting requires temporal values, and rich text requires text. Unsupported combinations fail to compile. Infolists share Section, Fieldset, Group, Grid, Flex and Tabs with forms; their outer grid defaults to two columns.

The initial record contains route and title values together with the non-lazy entry state. Other model attributes remain on the server. Entry and layout policy abilities remove denied values before serialization. Lazy sections request their values separately when they enter view.

## Delivery choices

On View, an infolist replaces the read-only form display. An action can declare `content(Infolist::new().components(..))` above its input fields. Supported entries in forms display facts without validation or saving. Relationship entries and image entries need View loading; the entry references explain their restrictions.

## Why it works this way

Halogen uses Filament’s entry vocabulary while making the declared value type determine the available options. Separating entry state from editable input keeps facts out of write payloads. Sending only declared state also lets the server withhold data before the renderer receives it.

## Guides

- [Add a View page](../resources/view-page.md)
- [Ask for input in a modal](../actions/modals.md)

## Reference

- [Entry basics](entry-basics.md): labels, placement, access and form entries.
- [TextEntry](text-entry.md): text, badges, dates, numbers and lists.
- [IconEntry](icon-entry.md): mapped and boolean icons.
- [ImageEntry](image-entry.md): described images and disk URLs.
- [ColorEntry](color-entry.md): swatches with color text.
- [CodeEntry](code-entry.md): code and JSON.
- [KeyValueEntry](key-value-entry.md): maps with labelled columns.
- [RepeatableEntry](repeatable-entry.md): schemas over related or JSON items.

## See also

- Explanation: [What the compiler and the boot check catch](../concepts/type-safety.md)
- Reference: [Section, Fieldset and Group](../layouts/section-and-fieldset.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
