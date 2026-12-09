---
title: Entry basics
description: Configure shared entry labels, grid placement, links, visibility and actions, and place read-only entries in forms.
type: reference
related:
  - infolists
  - infolists/text-entry
  - resources/view-page
  - forms/section-and-fieldset
  - testing/resources
prerequisites:
  - infolists
filament: Entry
roadmap: [P33]
---

Entry options control the labels, placement, links, visibility and actions shared by every entry type.

## Usage

Use shared options in a product's `infolist` to arrange its details and restrict purchasing information:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Aria Wireless Headphones over a two-column grid: Store page aria-wireless-headphones, inline Price $249.00, inline Cost $118.50 with a helper line, and Stock 25 aligned right."}
# use app::*;
use halogen::action::UrlAction;
use halogen::entries::{Alignment, Infolist, TextEntry};
use halogen::Icon;

use crate::models::{Product, ProductPolicy};

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(2).components((
        TextEntry::new(Product::name).hidden_label().column_span_full(),
        TextEntry::new(Product::slug)
            .label("Store page")
            .url(|product: &Product| {
                format!("https://shop.example.com/products/{}", product.slug)
            })
            .open_url_in_new_tab()
            .suffix_url_action(
                UrlAction::new("Preview")
                    .icon(Icon::ExternalLink)
                    .url(|product: &Product| {
                        format!(
                            "https://shop.example.com/products/{}?preview=1",
                            product.slug,
                        )
                    })
                    .open_url_in_new_tab(),
            ),
        TextEntry::new(Product::price).money("USD").inline_label(),
        TextEntry::new(Product::cost)
            .money("USD")
            .inline_label()
            .placeholder("Not set")
            .helper_text("What the supplier charges for one.")
            .visible_to(ProductPolicy::view_cost),
        TextEntry::new(Product::stock)
            .numeric(0)
            .alignment(Alignment::End)
            .tooltip("Units on the warehouse's shelf"),
    ))
}
# fn main() {}
```

The same options apply to [`TextEntry`](text-entry.md), [`IconEntry`](icon-entry.md), [`ImageEntry`](image-entry.md), [`ColorEntry`](color-entry.md), [`CodeEntry`](code-entry.md), [`KeyValueEntry`](key-value-entry.md) and [`RepeatableEntry`](repeatable-entry.md).

[Infolists](index.md#an-infolist-in-a-resource) shows how the resource declares this function. Each entry type's reference lists its accepted column types and compile-time constraints.

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | text or catalog key | Sets the entry label |
| [`hidden_label`](#hidden_label) | — | Keeps the label for screen readers |
| [`inline_label`](#inline_label) | — | Places the label beside the value |
| [`placeholder`](#placeholder) | `impl Into<String>` | Supplies empty-state text |
| [`helper_text`](#helper_text) | `impl Into<String>` | Adds text beneath the value |
| [`tooltip`](#tooltip) | `impl Into<String>` | Adds hover and focus text |
| [`alignment`](#alignment) | `Alignment` | Aligns the value |
| [`column_span`](#column_span) | number or `Responsive` | Sets grid span |
| [`column_span_full`](#column_span_full) | — | Spans the full grid |
| [`column_start`](#column_start), [`column_order`](#column_order) | number or `Responsive` | Sets grid position or order |
| [`url`](#url) | `Fn(&M) -> impl Into<Option<String>>` | Links the value |
| [`open_url_in_new_tab`](#open_url_in_new_tab) | — | Opens the entry link in another tab |
| [`hidden_on`](#hidden_on), [`visible_on`](#visible_on) | `Operation` | Controls visibility by page operation |
| [`visible_to`](#visible_to) | policy ability without a record | Controls visibility by user |
| [`visible`](#visible) | `Fn(&M) -> bool` | Controls visibility by record |
| [`suffix_action`](#suffix_action) | action type parameter | Adds a record action |
| [`suffix_url_action`](#suffix_url_action) | `UrlAction<M>` | Adds a URL action |

## Labels

### `label`

Set text or an application [catalog](../panels/languages.md) key for the label. The default uses the column name in sentence case: `created_at` becomes **Created at**. Give relationship entries a readable label rather than their generated name, such as `category__name`. In a product's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An entry labelled SKU showing the headphones’ stock-keeping unit, AUD-1001."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::sku).label("SKU")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.label)

### `hidden_label`

Hide the visible label while keeping it available to screen readers. Use this when the value carries enough context on its own, such as a product name.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_label)

### `inline_label`

Place the label beside the value in a fixed-width label column. Inline entries line up their values across the infolist.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.inline_label)

## Empty values and hints

### `placeholder`

Set muted text for an empty value. The default is a dash. Entries in a Create form have no record and display their placeholder. In an order's `infolist`, describe an absent shipment time:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at).date_time().placeholder("Not shipped yet")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.placeholder)

### `helper_text`

Place a muted hint beneath the value.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.helper_text)

### `tooltip`

Show text when the user hovers over or focuses the value. For a linked entry, the link triggers the tooltip.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.tooltip)

## Placement

### `alignment`

Choose `Alignment::Start`, `Center` or `End` from `halogen::entries`. The default is `Start`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.alignment)

### `column_span`

Set the number of grid columns occupied by the entry. Entries span one column by default. Use [`Responsive`](../forms/grid-and-flex.md) with numbers or `ColumnSpan` values to vary the span by container size. In a product's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use halogen::form::{ColumnSpan, ContainerSize, Responsive};
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::description)
    .html()
    .column_span(
        Responsive::new(ColumnSpan::Full)
            .at(ContainerSize::Xl3, ColumnSpan::Columns(1)),
    )
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span)

### `column_span_full`

Span every column at every container size. This gives long descriptions or structured values the grid’s full width.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span_full)

### `column_start`

Start the entry at a specified grid column. Pass a number or `Responsive` values to leave space before it at selected sizes.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_start)

### `column_order`

Set a grid order, using a number or `Responsive` values. Negative values precede unordered components; positive values follow them. For example, `Responsive::new(-1).at(ContainerSize::Xl2, 0)` moves an entry first in narrow containers.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_order)

## Links

### `url`

Return a URL from the record, or `None` for an unlinked value. Panel URLs use Inertia visits; other URLs use ordinary links. The server rejects schemes outside `http`, `https`, `mailto` and `tel`. In a customer's `infolist`, link its email address:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> { infolist.components((
TextEntry::new(Customer::email)
    .url(|customer: &Customer| format!("mailto:{}", customer.email))
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.url)

### `open_url_in_new_tab`

Open the entry's URL in another browser tab.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.open_url_in_new_tab)

## Pages

### `hidden_on`

Hide the entry on `Operation::Create`, `Edit` or `View`. Each call adds an operation. The hidden operation receives no entry state. This is useful in forms shared by several pages; a resource infolist appears on View. In an order's form, omit creation time from Create:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use halogen::form::Operation;
# use crate::models::*;
# fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> { form.components((
TextEntry::new(Order::created_at).label("Created").since().hidden_on(Operation::Create)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_on)

### `visible_on`

Restrict the entry to the specified operation. Repeated calls add allowed operations and hide it from the others.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_on)

## Who sees an entry

The server evaluates entry visibility before building the response. A denied entry is absent from both the schema and entry state. These rules apply to the View page and action modal infolists. The route key and record-title attribute travel separately, so keep sensitive columns out of both.

### `visible_to`

Pass a policy ability that takes a user without a record. Shop's cost ability admits admins, letting staff read the product without receiving its cost:

```rust,standalone_crate {title="src/models/product.rs"}
# use app::*;
use laravel::auth::policy;

use crate::models::User;

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_cost(user: &User) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::cost).money("USD").visible_to(ProductPolicy::view_cost)
# ,)) }
# fn main() {}
```

A form containing an entry with `visible_to`, `visible` or either suffix action fails at boot. Apply these entry options in an infolist, or use layout visibility for form entries. The error is:

```text
the `cost` entry's `visible_to`, `visible` and suffix action apply on the View page: put it in the resource's `infolist()`, or hide it from a form with a layout's `visible_to`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_to)

### `visible`

Pass a typed closure to decide whether the record shows the entry. In an order's `infolist`, show shipment time only when it exists:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at)
    .date_time()
    .visible(|order: &Order| order.shipped_at.is_some())
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible)

## Actions beside a value

### `suffix_action`

Place a typed record action after the value. Its authorization, visibility and disabled state follow the resource's action definition. It uses the same confirmation, input modal and toast as other triggers. In an order's `infolist`, offer shipping beside its status:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::{HasColor, HasOptions};

use crate::admin::actions::MarkAsShipped;
use crate::models::{Order, OrderStatus};

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((TextEntry::new(Order::status)
        .badge()
        .labels(OrderStatus::options())
        .colors(OrderStatus::colors())
        .suffix_action::<MarkAsShipped>(),))
}
# fn main() {}
```

Register the action in `record_actions` or `view_header_actions`. Otherwise the View response fails with `500` and:

```text
the `status` entry's suffix action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

Use [section header actions](#sectionheader_actions) to place actions beside a heading.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_action)

### `suffix_url_action`

Place a [URL action](../actions/url-actions.md) button after the value. It appears when the record supplies an allowed URL, using the same scheme checks as [`url`](#url). The [usage example](#usage) links to a product preview.

An action without a URL panics while the entry is built:

```text
the `slug` entry's suffix action `preview` has no URL: give it one with `url`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_url_action)

## Layouts

Use `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs` to organize entries. [Section, Fieldset and Group](../forms/section-and-fieldset.md) and [Grid, Flex and container sizes](../forms/grid-and-flex.md) cover their shared options. The following methods control infolist grids, loading, layout visibility and actions.

### `Infolist::columns`

Set the outer grid’s columns. It defaults to two. A numeric value preserves at least 14rem per column: `columns(3)` gives one column below 28rem, two from 28rem and three from 42rem. Pass `Responsive` values to choose explicit container breakpoints.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
infolist.columns(3)
# }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.Infolist.html#method.columns)

### `Section::lazy`

Defer entry state until the section scrolls into view. The section heading supplies its key: **Search engines** loads the optional prop `lazyEntries.search-engines`. Nested lazy sections load separately. In a product's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{CodeEntry, Infolist, TextEntry};
use halogen::form::{Language, Section};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name).column_span_full(),
        Section::new("Search engines").lazy().collapsible().schema((
            TextEntry::new(Product::keywords).separator(",").badge(),
            CodeEntry::new(Product::structured_data).language(Language::Json),
        )),
    ))
}
# fn main() {}
```

Action modal infolists and repeatable-entry schemas load their contents together and reject lazy sections at boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy)

### `Section::visible_to`

Restrict an infolist layout to users admitted by a policy ability. Denial removes the layout, its entries and their values from the response.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_to)

### `Section::visible`

Restrict an infolist layout to records accepted by a typed closure, such as `visible(|order: &Order| order.status.is_open())`. For user-based restrictions, a purchasing section can group the cost and computed margin under one ability:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::entries::TextEntry;
use halogen::form::Section;

use crate::models::{Product, ProductPolicy};

Section::new("Purchasing")
    .visible_to(ProductPolicy::view_cost)
    .schema((
        TextEntry::new(Product::cost).money("USD"),
        TextEntry::state("margin", |product: &Product| {
            product.cost.as_ref().map(|cost| product.price.clone() - cost.clone())
        })
        .money("USD"),
    ))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible)

### `Section::header_actions`

Place typed record actions beside the section heading. Each receives the same per-record action state as an entry suffix action.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

## Entries in forms

Forms accept stored and computed `TextEntry` values, `IconEntry`, `ColorEntry`, `CodeEntry`, `KeyValueEntry` and [custom entries](../extending/custom-components.md). Entries do not participate in validation or saving. Give each entry a name distinct from editable fields, so its displayed state cannot replace a field’s value.

In an order's form, keep creation time beside the editable order number and hide it on Create:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::TextEntry;
use halogen::form::{Form, Operation, TextInput};

use crate::models::Order;

fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::number).prefix("#").required(),
        TextEntry::new(Order::created_at)
            .label("Created")
            .since()
            .date_time_tooltip()
            .hidden_on(Operation::Create),
    ))
}
# fn main() {}
```

Relationship entries, `RepeatableEntry` and `ImageEntry` require View-page loading and cannot be form components. Entry visibility abilities, record predicates and suffix actions also belong to infolists, as described under [Who sees an entry](#who-sees-an-entry).

## Testing

Use `assert_infolist_entry_exists` to check an entry by its column name, generated relationship name or explicit computed name. `assert_infolist_entry_state` compares its value in `record`. `assert_infolist_entry_hidden` checks operation and layout hiding. For visibility rules that remove state, assert that the record attribute is missing:

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_an_admin_receives_a_products_cost(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let product = create!(Product::factory() {
        name: "Aria Wireless Headphones",
        cost: Some("118.50".parse::<Decimal>()?),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_infolist_entry_state("name", "Aria Wireless Headphones")
        .assert_infolist_entry_state("cost", "118.50");

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .assert_infolist_entry_exists("price")
        .missing("record.cost");
    Ok(())
}
```

A lazy entry lives outside `record`. Reload its optional prop with `reload_only(&["lazyEntries.search-engines"])`, then check a path such as `lazyEntries.search-engines.values.keywords` with `equals`. The state helper rejects lazy entries. [Test resource pages and writes](../testing/resources.md) covers the request and response helpers.

## See also

- Concept: [Infolists](index.md)
- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Section, Fieldset and Group](../forms/section-and-fieldset.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
