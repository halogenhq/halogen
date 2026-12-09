---
title: Tabs
description: Organize form fields into tabs with URL selection, remembered state, badges and validation error counts.
type: reference
related:
  - forms/wizard
  - forms/section-and-fieldset
  - forms/layout
  - tables/tabs
prerequisites:
  - forms
filament: Tabs
---

`Tabs` groups fields under labelled tabs and displays the selected group’s content.

## Usage

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form in three tabs, Details, Pricing and Specifications, open on Details with its name, slug, category and description."}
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

The URL stores the selected label's slug, such as `?tab=pricing`, so links and reloads preserve it. Saving validates and writes fields across all tabs. After failed validation, affected labels display and announce error counts. For example, Pricing can remain open while Details displays "Details, 1 error".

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

`Tabs::tab` appends a tab configured with these methods:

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

`vertical` places labels beside their content from the window’s 48 rem breakpoint. Below it, labels use a horizontally scrolling strip. Arrow keys follow the orientation.

```rust,standalone_crate {preview="Details and Pricing tab labels beside the Name input holding Aria Wireless Headphones."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new()
        .vertical()
        .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
        .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
}
# fn main() {}
```

[`vertical` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.vertical)

### `active_tab`

`active_tab` selects a one-based initial position when the URL names none. A missing or hidden position falls back to the first visible tab.

```rust,standalone_crate {preview="Details and Pricing tabs open on Pricing, with Price 249.00."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new()
        .active_tab(2)
        .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
        .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
}
# fn main() {}
```

[`active_tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.active_tab)

### `persist_tab`

`Tabs::persist_tab` remembers the selected tab between visits. An explicit URL selection takes precedence.

[`persist_tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.persist_tab)

### `without_container`

`without_container` removes the surrounding box so a tab group can sit within another card:

```rust,standalone_crate {preview="Details and Pricing tabs without a surrounding box, open on the Name input holding Aria Wireless Headphones."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new()
        .without_container()
        .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
        .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
}
# fn main() {}
```

[`without_container` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.without_container)

### `inline_label`

`inline_label` moves labels beside controls once their field container reaches 24 rem, following [`Section::inline_label`](section-and-fieldset.md#inline_label).

```rust,standalone_crate {preview="Details and Pricing tabs with the Name label beside Aria Wireless Headphones."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new()
        .inline_label()
        .tab(Tab::new("Details").schema((TextInput::new(Product::name),)))
        .tab(Tab::new("Pricing").schema((TextInput::new(Product::price),))),))
}
# fn main() {}
```

[`Tabs` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html)

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.inline_label)

## Tab



### `Tab::new`

`Tab::new` takes a label whose slug becomes the tab's query-string key.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.new)

### `Tab::schema`

`Tab::schema` adds components after any already declared on the tab.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.schema)

### `Tab::icon`

`Tab::icon` displays an icon ahead of its label.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.icon)

### `Tab::columns`

`Tab::columns` establishes a child grid with one-column default spans. Without its own grid, the tab inherits the form columns and its children span full rows.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.columns)

### `Tab::badge`

`Tab::badge` places fixed text after the tab label:

```rust,standalone_crate {preview="A Details tab with a Public badge above the product Name input."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new().tab(
        Tab::new("Details")
            .badge("Public")
            .schema((TextInput::new(Product::name),)),
    ),))
}
# fn main() {}
```

[`badge` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge)

### `Tab::badge_color`

`Tab::badge_color` changes a badge from gray to a semantic color:

```rust,standalone_crate {preview="A Details tab with a green Public badge above the product Name input."}
# use app::*;
use crate::models::Product;
use halogen::Color;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Tabs::new().tab(
        Tab::new("Details")
            .badge("Public")
            .badge_color(Color::Success)
            .schema((TextInput::new(Product::name),)),
    ),))
}
# fn main() {}
```

[`badge_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_color)

### `Tab::badge_count`

`Tab::badge_count` tracks the number of items in a relationship field as the form changes. Declare that field inside the tab:

```rust,standalone_crate {preview="An Items tab with a badge of 2 above the order’s two item forms."}
# use app::*;
use crate::models::Order;
use crate::models::{OrderItem, Product};
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Tabs::new().tab(
        Tab::new("Items")
            .badge_count(Order::items)
            .schema((Repeater::has_many(Order::items).schema(
                |item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name),
                        TextInput::new(OrderItem::quantity),
                        TextInput::new(OrderItem::unit_price).prefix("$"),
                    ))
                },
            ),)),
    ),))
}
# fn main() {}
```

[`badge_count` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_count)

### Visibility

Tabs accept operation, condition and policy restrictions, and disappear when none of their children are visible. A policy ability can exclude both a tab and its field values:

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

Denied fields do not participate in server validation or writes.

[`Tab` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html)

## Testing

Test a tabbed form's submission as one form and assert errors by field with the [form testing helpers](../testing/forms.md). Use browser tests to check tab selection and visible error counts.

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
