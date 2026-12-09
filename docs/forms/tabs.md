---
title: Tabs
description: A layout component that shows one tab of a form at a time, keeps the open tab in the URL and counts each tab's errors.
type: reference
related:
  - forms/wizard
  - forms/section-and-fieldset
  - forms/layout
  - tables/tabs
prerequisites:
  - forms
filament: Tabs
preview: A product's form in three tabs, Details, Pricing and Specifications, open on Details with its name, slug, category and description.
---

`Tabs` is a layout component that shows the components of one tab at a time, under a row of tab labels.

![A product's form in three tabs, Details, Pricing and Specifications, with Pricing open and a red "1" on the Details tab after a failed save](/previews/forms/tabs.png)

## Usage

A product's form splits into what the store page says, what it costs and what it is made of:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::{Form, KeyValue, RichEditor, Select, Tab, Tabs, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((Tabs::new()
            .tab(Tab::new("Details").icon(Icon::Info).schema((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::slug).required().unique(),
                Select::relationship(Product::category_id, Category::name).required(),
                RichEditor::new(Product::description),
            )))
            .tab(Tab::new("Pricing").icon(Icon::Tag).columns(3).schema((
                TextInput::new(Product::price).prefix("$").required().min_value(0.0),
                TextInput::new(Product::sku).required().max_length(32).unique(),
                TextInput::new(Product::stock).min_value(0).suffix("units"),
            )))
            .tab(Tab::new("Specifications").icon(Icon::Package).schema((
                KeyValue::new(Product::specifications).key_label("Specification"),
            ))),))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The page keeps the open tab in the `tab` query string, by the slug of its label, as `?tab=pricing`, so a link or a reload opens the same tab. Every tab's fields are part of the form whichever tab is open, and a save validates and writes them all. After a failed save, each tab shows its count of errors, which screen readers hear with its label, as "Details, 1 error".

## Options

| Method | Takes | Does |
|---|---|---|
| [`tab`](#tab) | `Tab` | Adds a tab |
| [`vertical`](#vertical) | | Lists the tabs beside their content |
| [`active_tab`](#active_tab) | `usize` | The tab that opens when the URL names none |
| [`persist_tab`](#persist_tab) | | Reopens the tab the user last opened |
| [`without_container`](#without_container) | | Leaves out the box around the tabs |
| [`inline_label`](#inline_label) | | Sets its fields' labels beside their inputs |
| `column_span`, `column_start`, `column_order` | `Responsive` | Its place in its parent's grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Tabs

### `tab`

Adds a `Tab`, in order. A tab takes these:

| `Tab` method | Takes | Does |
|---|---|---|
| [`new`](#tabnew) | `impl Into<String>` | Creates the tab under its label |
| [`schema`](#tabschema) | components | Sets its components |
| [`icon`](#tabicon) | `Icon` | Shows an icon before the label |
| [`columns`](#tabcolumns) | `impl Into<Columns>` | Lays its components out in columns of its own |
| [`badge`](#tabbadge), [`badge_color`](#tabbadge_color) | text, `Color` | A badge after the label |
| [`badge_count`](#tabbadge_count) | a relation | Counts the items its relationship field holds |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides the tab |

### `vertical`

Lists the tabs beside their content from the window's `md` breakpoint up, 48 rem, and in a strip above it that scrolls in a narrower window. The tab list then takes the arrow keys of its orientation.

### `active_tab`

Opens the tab at that position, counted from one, when the URL names none. The first tab opens otherwise, and also when no tab sits at that position or the user may not see it.

### `persist_tab`

Has the browser remember the tab the user opened, and reopen it on their next visit to a URL that names none.

### `without_container`

Leaves out the box around the tabs and their content, for tabs that already sit in a section or a card.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
Tabs::new()
    .vertical()
    .active_tab(2)
    .persist_tab()
    .tab(Tab::new("Details").schema((TextInput::new(Product::name).required(),)))
    .tab(Tab::new("Pricing").schema((TextInput::new(Product::price).required(),)))
# ,)) }
# fn main() {}
```

### `inline_label`

Sets each field's label beside its input once the field's container is `sm` wide, 24 rem, as a section's [`inline_label`](section-and-fieldset.md#inline_label) does.

[`Tabs` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html)

## Tab

### `Tab::new`

Creates a tab under a label. The label's slug is its key in the `tab` query string.

### `Tab::schema`

Sets the tab's components.

### `Tab::icon`

Shows an icon before the label.

### `Tab::columns`

Lays the tab's components out in columns of its own, each spanning one unless its `column_span` says otherwise. Without it, the tab keeps the form's columns, and each component spans all of them.

### `Tab::badge`

Shows text after the label, such as "New".

### `Tab::badge_color`

Colors the badge. It's gray unless set.

### `Tab::badge_count`

Shows after the label how many items the form's field of a relation holds, a multiple relationship select or a has-many repeater, and follows the count as the user changes them. `badge_count(Order::items)` counts the lines of an order's [`Repeater::has_many`](repeater.md#repeaterhas_many).

### Visibility

Each `Tab` shows and hides as a field does, with `hidden_on`, `visible_when`, `hidden_when` and `visible_to`, and a tab whose components are all hidden doesn't show. A tab for the admins keeps the cost of an order away from the staff:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Tabs::new()
    .tab(Tab::new("Order").schema((TextInput::new(Order::number).required(),)))
    .tab(
        Tab::new("Totals")
            .visible_to(|user: &User| user.is_admin())
            .schema((TextInput::new(Order::total).prefix("$").required(),)),
    )
# ,)) }
# fn main() {}
```

A user whom `visible_to` denies receives neither the tab nor its fields, which the server neither validates nor writes for them.

[`Tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html)

## Testing

A save's errors land on their fields wherever the tabs put them, so a test of a tabbed form reads as one of any form. See [Test forms](../testing/forms.md):

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_needs_a_name(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.halogen()
        .update::<ProductResource>(&product.slug, FormData::new().set(Product::name, ""))
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["name"]);
    Ok(())
}
```

## See also

- Reference: [`Wizard`](wizard.md), for steps filled in order
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- How-to: [Add tabs to a list](../tables/tabs.md), for tabs over a table's records
- How-to: [Lay out a form](layout.md)
