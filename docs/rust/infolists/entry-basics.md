---
title: Entry basics
description: Configure shared entry labels, grid placement, links, visibility and actions, and place read-only entries in forms.
type: reference
related:
  - infolists
  - infolists/text-entry
  - resources/view-page
  - layouts/section-and-fieldset
  - testing/resources
prerequisites:
  - infolists
filament: Entry
roadmap: [P33]
---

Entry options give read-only values their labels, hints, grid positions, links and access rules.

## Usage

Arrange a product’s details and restrict its purchasing information in the resource’s infolist:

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
            .column_span(1)
            .url_with(|product: &Product| {
                format!("https://shop.example.com/products/{}", product.slug)
            })
            .open_url_in_new_tab()
            .suffix_url_action(
                UrlAction::new("Preview")
                    .icon(Icon::ExternalLink)
                    .url_with(|product: &Product| {
                        format!(
                            "https://shop.example.com/products/{}?preview=1",
                            product.slug,
                        )
                    })
                    .open_url_in_new_tab(),
            ),
        TextEntry::new(Product::price).money("USD").inline_label().column_span(1),
        TextEntry::new(Product::cost)
            .money("USD")
            .inline_label()
            .placeholder("Not set")
            .helper_text("What the supplier charges for one.")
            .visible_for(ProductPolicy::view_cost)
            .column_span(1),
        TextEntry::new(Product::stock)
            .numeric(0)
            .column_span(1)
            .alignment(Alignment::End)
            .tooltip("Units on the warehouse's shelf"),
    ))
}
# fn main() {}
```

These options are shared by [`TextEntry`](text-entry.md), [`IconEntry`](icon-entry.md), [`ImageEntry`](image-entry.md), [`ColorEntry`](color-entry.md), [`CodeEntry`](code-entry.md), [`KeyValueEntry`](key-value-entry.md) and [`RepeatableEntry`](repeatable-entry.md).

[Infolists](index.md#an-infolist-in-a-resource) shows where to declare this function. Each entry reference lists the column types it accepts and its compile-time constraints.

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
| [`url_with`](#url_with) | `Fn(&M) -> impl Into<Option<String>>` | Links the value |
| [`open_url_in_new_tab`](#open_url_in_new_tab) | — | Opens the entry link in another tab |
| [`hidden_on`](#hidden_on), [`visible_on`](#visible_on) | `Operation` | Controls visibility by page operation |
| [`visible_for`](#visible_for) | policy ability without a record | Controls visibility by user |
| [`visible_with`](#visible_with) | `Fn(&M) -> bool` | Controls visibility by record |
| [`suffix_action`](#suffix_action) | action type parameter | Adds a record action |
| [`suffix_url_action`](#suffix_url_action) | `UrlAction<M>` | Adds a URL action |

## Labels

### `label`

Provide label text or an application [catalog](../panels/languages.md) key. Without it, the column name becomes sentence case: `created_at` reads **Created at**. Label relationship entries explicitly rather than exposing generated names such as `category__name`. For a product SKU:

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

Keep the label available to screen readers while removing it from view. This suits a value that identifies itself, such as the product name in the [usage sample](#usage).

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_label)

### `inline_label`

Put the label beside its value in a fixed-width label column. Inline entries align their values with one another.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.inline_label)

## Empty values and hints

### `placeholder`

Provide muted text for an empty value; a dash is the default. A Create form has no record, so its entries display their placeholders. For a shipment timestamp that has not been set:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((TextEntry::new(Order::shipped_at)
        .date_time()
        .placeholder("Not shipped yet"),))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.placeholder)

### `helper_text`

Display a muted explanation beneath the entry value.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.helper_text)

### `tooltip`

Display extra text when the value is hovered or focused. A linked value uses its link as the trigger.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.tooltip)

## Placement

### `alignment`

Align a value with `halogen::entries::Alignment::Start`, `Center` or `End`. The default is `Start`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.alignment)

### `column_span`

Set the number of grid columns occupied by an entry. Outer infolist entries span the full grid by default; entries inside a grid or repeatable item span one column. In a three-column grid, give the product name two columns and its price one:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Aria Wireless Headphones spans two columns beside Price $249.00 in a three-column grid."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name).column_span(2),
        TextEntry::new(Product::price).money("USD").column_span(1),
    ))
}
# fn main() {}
```

Pass [`Responsive`](../layouts/grid-and-flex.md) numbers or `ColumnSpan` values to vary the span by container size.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span)

### `column_span_full`

Give an entry every grid column at every container size. Long descriptions and structured values can use this width.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span_full)

### `column_start`

Choose the column where an entry begins. A number or `Responsive` values can leave space before it. This product name starts in the second column:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones starts in column two, with SKU AUD-1001 in column three."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name).column_span(1).column_start(2),
        TextEntry::new(Product::sku).label("SKU").column_span(1),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_start)

### `column_order`

Choose visual order with a number or `Responsive` values. Negative orders precede unordered components; positive orders follow them. The product name appears first even though the SKU is declared first:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones appears before SKU AUD-1001."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::sku).label("SKU").column_span(1),
        TextEntry::new(Product::name).column_span(1).column_order(-1),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_order)

## Links

### `url_with`

Return a URL for the record, or `None` to leave the value unlinked. Panel URLs use Inertia visits; other URLs use ordinary links. The server accepts only `http`, `https`, `mailto` and `tel` schemes. Link a customer’s email address:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> { infolist.components((
TextEntry::new(Customer::email)
    .url_with(|customer: &Customer| format!("mailto:{}", customer.email))
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.url_with)

### `open_url_in_new_tab`

Open the entry’s link in another browser tab.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.open_url_in_new_tab)

## Pages

### `hidden_on`

Exclude an entry on `Operation::Create`, `Edit` or `View`. Calls add operations, and excluded operations receive no entry state. This is useful for forms shared by multiple pages; resource infolists appear on View. Leave creation time out of an order’s Create form:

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

Show the entry only on the specified operation. Calls add allowed operations and exclude the others.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_on)

## Who sees an entry

Visibility runs on the server before the response is built. A denied entry and its state are absent from View pages and action modal infolists. Route keys and record titles travel independently, so choose nonsensitive columns for both.

### `visible_for`

Pass a policy ability that accepts a user without a record. Shop admits admins to the cost entry while letting staff read the product without receiving its cost:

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
TextEntry::new(Product::cost).money("USD").visible_for(ProductPolicy::view_cost)
# ,)) }
# fn main() {}
```

Forms reject entry `visible_for`, `visible_with` and suffix actions at boot. Use those options in an infolist, or control a form entry with layout visibility. The error is:

```text
the `cost` entry's `visible_for`, `visible_with` and suffix action apply on the View page: put it in the resource's `infolist()`, or hide it from a form with a layout's `visible_for`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_for)

### `visible_with`

Use a typed record predicate to control whether the entry appears. Display shipment time only for orders with that value:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
TextEntry::new(Order::shipped_at)
    .date_time()
    .visible_with(|order: &Order| order.shipped_at.is_some())
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_with)

## Actions beside a value

### `suffix_action`

Place a typed record action after a value. Its authorization, visibility and disabled state come from the resource’s action definition. It uses the same confirmation, input modal and toast as other triggers. Offer shipping beside an order’s status:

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

Register the action in `record_actions` or `view_header_actions`. Otherwise View returns `500` with:

```text
the `status` entry's suffix action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

[Section header actions](#sectionheader_actions) place actions beside a heading instead.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_action)

### `suffix_url_action`

Place a [URL action](../actions/url-actions.md) after the value. It appears when the record supplies an allowed URL and follows the scheme checks for [`url_with`](#url_with). The [usage sample](#usage) links to a product preview.

An action without a URL panics while building the entry:

```text
the `slug` entry's suffix action `preview` has no URL: give it one with `url_with`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_url_action)

## Layouts

Organize entries with `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs`. [Section, Fieldset and Group](../layouts/section-and-fieldset.md) and [Grid, Flex and container sizes](../layouts/grid-and-flex.md) describe their shared options. Infolists also configure their outer grid, lazy loading, layout visibility and record actions.

### `Infolist::columns`

Set the outer grid’s column count; the default is two. Numeric columns need at least 14rem each: three fit from 42rem, two from 28rem, and one below that. Use `Responsive` for explicit container breakpoints:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Name Aria Wireless Headphones, SKU AUD-1001 and Stock 25 occupy a three-column grid."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name).column_span(1),
        TextEntry::new(Product::sku).label("SKU").column_span(1),
        TextEntry::new(Product::stock).numeric(0).column_span(1),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.Infolist.html#method.columns)

### `Section::lazy`

Load entry state when its section scrolls into view. The heading supplies the section key: **Search engines** requests `lazyEntries.search-engines`. Nested lazy sections load independently:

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

Action modal infolists and repeatable entries load all their contents together. A lazy section in either fails at boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy)

### `Section::visible_for`

Admit an infolist layout through a policy ability. Denial removes the layout, its entries and their values from the response.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_for)

### `Section::visible`

Admit an infolist layout through a typed record predicate, such as `visible(|order: &Order| order.status.is_open())`. Use a policy ability when access depends on the user. This purchasing section groups cost and margin under one ability:

```rust,ignore {title="src/admin/resources/products.rs"}
use halogen::entries::TextEntry;
use halogen::form::Section;

use crate::models::{Product, ProductPolicy};

Section::new("Purchasing")
    .visible_for(ProductPolicy::view_cost)
    .schema((
        TextEntry::new(Product::cost).money("USD"),
        TextEntry::computed("margin", |product: &Product| {
            product.cost.as_ref().map(|cost| product.price.clone() - cost.clone())
        })
        .money("USD"),
    ))
```

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible)

### `Section::header_actions`

Place typed record actions beside the section heading. These actions receive the same per-record state as entry suffix actions.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

## Entries in forms

Display facts beside editable fields with stored or computed `TextEntry` values, `IconEntry`, `ColorEntry`, `CodeEntry`, `KeyValueEntry` or [custom entries](../extending/custom-components.md). Entries are neither validated nor saved. Give each a name distinct from editable fields so display state cannot replace input state.

Keep an order’s creation time beside its editable number and omit the entry on Create:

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

Relationship entries, `RepeatableEntry` and `ImageEntry` need View-page loading and cannot be form components. Entry abilities, record predicates and suffix actions also require infolists, as described under [Who sees an entry](#who-sees-an-entry).

## Testing

Find an entry by its column name, generated relationship name or explicit computed name with `assert_infolist_entry_exists`. Compare its value in `record` with `assert_infolist_entry_state`. `assert_infolist_entry_hidden` checks operation and layout hiding. For access rules that remove state, verify that the record attribute is absent:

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

Lazy entries live outside `record`. Fetch their optional prop with `reload_only(&["lazyEntries.search-engines"])`, then use `equals` on a path such as `lazyEntries.search-engines.values.keywords`. The state helper rejects lazy entries. [Test resource pages and writes](../testing/resources.md) covers the request helpers.

## See also

- Concept: [Infolists](index.md)
- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Section, Fieldset and Group](../layouts/section-and-fieldset.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
