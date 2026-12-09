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

`Tabs` displays one group of form components at a time beneath selectable tab labels.

![A product's form in three tabs, Details, Pricing and Specifications, with Pricing open and a red "1" on the Details tab after a failed save](/previews/forms/tabs.png)

## Usage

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

The selected label's slug is stored in `?tab=`, so `?tab=pricing` survives links and reloads. All tabs remain part of the form: saving validates and writes their fields regardless of the open tab. Failed validation displays an error count on each affected label and announces it, such as "Details, 1 error".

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

Appends a tab. Each tab supports these options:

| `Tab` method | Takes | Does |
|---|---|---|
| [`new`](#tabnew) | `impl Into<String>` | Creates the tab under its label |
| [`schema`](#tabschema) | components | Sets its components |
| [`icon`](#tabicon) | `Icon` | Shows an icon before the label |
| [`columns`](#tabcolumns) | `impl Into<Columns>` | Lays its components out in columns of its own |
| [`badge`](#tabbadge), [`badge_color`](#tabbadge_color) | text, `Color` | A badge after the label |
| [`badge_count`](#tabbadge_count) | a relation | Counts the items its relationship field holds |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides the tab |

[`tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.tab)

### `vertical`

Places the tab list beside its content at the window's 48 rem `md` breakpoint. Below it, tabs form a horizontally scrolling strip. Arrow-key navigation follows the list's orientation.

[`vertical` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.vertical)

### `active_tab`

Chooses the initial position, counted from one, when the URL specifies none. An unavailable or hidden position falls back to the first visible tab.

[`active_tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.active_tab)

### `persist_tab`

Remembers the user's selection for the next visit. A URL selection takes priority over the remembered tab.

[`persist_tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.persist_tab)

### `without_container`

Removes the surrounding box when a section or card already contains the tabs.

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

[`without_container` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.without_container)

### `inline_label`

Applies side-by-side labels from a 24 rem field-container width, following [`Section::inline_label`](section-and-fieldset.md#inline_label).

The group uses [grid placement](grid-and-flex.md#column_span) and [section visibility](section-and-fieldset.md#visibility) options.

[`Tabs` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html)

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.inline_label)

## Tab

### `Tab::new`

Creates a labelled tab. Its label slug identifies it in the query string.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.new)

### `Tab::schema`

Appends the tab's components.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.schema)

### `Tab::icon`

Adds an icon before its label.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.icon)

### `Tab::columns`

Declares a child grid whose fields occupy one column by default. Without it, the tab inherits the form's columns and children span the full row.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.columns)

### `Tab::badge`

Adds text after the label.

[`badge` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge)

### `Tab::badge_color`

Sets the badge color, which defaults to gray.

[`badge_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_color)

### `Tab::badge_count`

Displays the live item count of a relationship field. For example, `badge_count(Order::items)` follows an order's [`Repeater::has_many`](repeater.md#repeaterhas_many) items as the user changes them.

[`badge_count` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_count)

### Visibility

A tab accepts page, condition and policy visibility restrictions. Tabs disappear when all children are hidden. Use a policy ability to omit the tab and its field values for denied users:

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

The server excludes denied fields from validation and writes.

[`Tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html)

## Testing

Submit a tabbed form as one form and assert errors by field. [Test forms](../testing/forms.md) covers these assertions; use browser tests for tab selection and error counts.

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
