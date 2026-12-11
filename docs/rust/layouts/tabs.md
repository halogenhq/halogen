---
title: "Tabs"
description: Group fields or entries behind tabs with URL selection, badges, visibility and validation-error feedback.
type: reference
related:
  - layouts/wizard
  - layouts/section-and-fieldset
  - layouts/compose
  - tables/tabs
prerequisites:
  - forms
filament: Tabs
---

`Tabs` displays one group's fields or entries at a time and identifies invalid groups after a failed save.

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

**Binds to:** the containing form or infolist model. **Compiles only on:** each tab's child components matching that context.

Tab labels use the contract naming rule for keys in `?tab=`. A failed save reveals a tab with invalid fields and its label announces the error count. Switching tabs doesn't write data.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Tabs](#tab) | `tab` | `Tab` | Append a tab. |
| [Vertical navigation](#vertical) | `vertical` | Flag | Place labels beside content. |
| [Initial selection](#active_tab) | `active_tab` | One-based `usize` | Choose the fallback tab. |
| [Container](#without_container) | `without_container` | Flag | Omit the surrounding box. |
| [Remembered selection](#persist_tab) | `persist_tab` | Flag | Remember the open tab. |
| [Inline labels](#inline_label) | `inline_label` | Flag | Inherit side labels. |
| [Tab label](#tabnew) | `Tab::new` | Text | Name a tab and its key. |
| [Tab content](#tabschema) | `Tab::schema` | Components | Append child content. |
| [Tab columns](#tabcolumns) | `Tab::columns` | Columns | Choose a child grid. |
| [Tab icon](#tabicon) | `Tab::icon` | `Icon` | Identify the tab. |
| [Badge](#tabbadge) | `Tab::badge` | Text | Show a badge. |
| [Badge color](#tabbadge_color) | `Tab::badge_color` | `Color` | Color the badge. |
| [Relationship count](#tabbadge_count) | `Tab::badge_count` | Typed relation | Count selected items. |
| [Placement](#placement) | `column_span / column_span_full / column_start / column_order` | Responsive values | Place the tab group. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Restrict tabs and fields. |

Child fields retain [Field basics](../forms/field-basics.md). Visibility follows [section rules](section-and-fieldset.md#visibility).

## Navigation and appearance


### Tabs [#tab]

Append a `Tab` in display order. Empty or policy-hidden tabs disappear.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.tab).

### Vertical navigation [#vertical]

Place labels beside content from the medium viewport breakpoint; narrow views keep a scrolling horizontal strip.

```rust,standalone_crate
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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.vertical).

### Initial selection [#active_tab]

Select a one-based position when the URL has no selection. A missing or inaccessible position falls back to the first visible tab.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.active_tab).

### Container [#without_container]

Remove the enclosing box when a section or card already frames the tabs.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.without_container).

### Remembered selection [#persist_tab]

Remember the browser’s last selection when the URL names none. An explicit query selection takes precedence.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.persist_tab).

### Inline labels [#inline_label]

Inherit labels beside their controls from 24rem of field space.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.inline_label).

## Individual tabs


### Tab label [#tabnew]

`Tab::new` takes the visible label. Its key uses the contract’s language-neutral name splitting and kebab-case joining.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.new).

### Tab content [#tabschema]

Append children with `schema`. Child values remain part of the same form even when another tab is selected.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.schema).

### Tab columns [#tabcolumns]

Set a child grid with one-column default spans. Without explicit columns, the tab inherits the form’s grid.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.columns).

### Tab icon [#tabicon]

Place an icon before the label. The text label remains the tab’s accessible name.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.icon).

### Badge [#tabbadge]

Add supporting text after the label.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge).

### Badge color [#tabbadge_color]

Choose a semantic color for the otherwise gray badge.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_color).

### Relationship count [#tabbadge_count]

Pass a typed relation to count its current form items as the user edits them.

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

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.badge_count).

## Restrictions


### Placement [#placement]

The group accepts fixed or responsive span, start and visual order. Use `column_span_full()` to fill a row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tabs.html#method.column_span).

### Visibility [#visibility]

Restrict a tab or the whole group with operation, expression and ability setters. Denied fields and their values are omitted; forged saves cannot write them.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use crate::models::{Order, User};
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Tabs::new()
    .tab(Tab::new("Order").schema((TextInput::new(Order::number).required(),)))
    .tab(
        Tab::new("Totals")
            .visible_for(|user: &User| user.is_admin())
            .schema((TextInput::new(Order::total).prefix("$").required(),)),
    )
# ,)) }
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Tab.html#method.visible_for).

## Testing

Server tests assert field errors and denied writes; browser tests check which tab opens and receives focus:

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

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
