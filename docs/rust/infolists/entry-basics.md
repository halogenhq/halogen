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
---

Shared entry options control the labels, placement and access of read-only values.

## Usage

Arrange product details and keep purchasing information behind the cost-viewing policy.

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

**Binds to:** Stored, computed and related entry values. Each concrete entry enforces its own column bounds; these shared presentation options do not make an entry writable.

**Compiles only on:** the concrete entry’s model and value bounds. The entries’ references give their supported value types.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#label) | `label` | text or catalog key | Sets the entry label. |
| [Hidden label](#hidden_label) | `hidden_label` | — | Keeps the label for screen readers. |
| [Inline label](#inline_label) | `inline_label` | — | Places the label beside the value. |
| [Empty value text](#placeholder) | `placeholder` | `impl Into<String>` | Supplies empty-state text. |
| [Help text](#helper_text) | `helper_text` | `impl Into<String>` | Adds text beneath the value. |
| [Hover and focus text](#tooltip) | `tooltip` | `impl Into<String>` | Adds hover and focus text. |
| [Horizontal alignment](#alignment) | `alignment` | `Alignment` | Aligns the value. |
| [Grid span](#column_span) | `column_span` | number or `Responsive` | Sets grid span. |
| [Full grid span](#column_span_full) | `column_span_full` | — | Spans the full grid. |
| [Grid start](#column_start) | `column_start` | number or `Responsive` | Sets grid position or order. |
| [Visual order](#column_order) | `column_order` | number or `Responsive` | Sets grid position or order. |
| [Value links](#url_with) | `url_with` | `Fn(&M) -> impl Into<Option<String>>` | Links the value. |
| [Separate browser tab](#open_url_in_new_tab) | `open_url_in_new_tab` | — | Opens the entry link in another tab. |
| [Excluded operations](#hidden_on) | `hidden_on` | `Operation` | Controls visibility by page operation. |
| [Allowed operations](#visible_on) | `visible_on` | `Operation` | Controls visibility by page operation. |
| [Policy access](#visible_for) | `visible_for` | policy ability without a record | Controls visibility by user. |
| [Record visibility](#visible_with) | `visible_with` | `Fn(&M) -> bool` | Controls visibility by record. |
| [Record action](#suffix_action) | `suffix_action` | action type parameter | Adds a record action. |
| [URL action](#suffix_url_action) | `suffix_url_action` | `UrlAction<M>` | Adds a URL action. |

These options are shared by the family’s builders.

## Labels

### Label

Give the control a literal label or an application catalog key. Without one, the stored column name becomes sentence case. Use an explicit label for generated relationship names.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An entry labelled SKU showing the headphones’ stock-keeping unit, AUD-1001."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
TextEntry::new(Product::sku).label("SKU")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.label)

### Hidden label [#hidden_label]

Call `hidden_label()` to remove the visible label while retaining its accessible name. Use it when the value already identifies itself visually.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_label)

### Inline label [#inline_label]

Call `inline_label()` to align the label beside its value. Other inline entries share the label-column alignment.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.inline_label)

## Empty values and hints

### Empty value text [#placeholder]

Set `placeholder` to explain a missing value. It appears muted; it does not populate the record or make an empty value available to search.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.placeholder)

### Help text [#helper_text]

Set `helper_text` to place a persistent muted explanation below the value. Use it for information readers need without hover.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.helper_text)

### Hover and focus text [#tooltip]

Set `tooltip` for supporting text on hover or focus. A fixed tooltip takes precedence over temporal tooltip options on entries. Use persistent help text when every reader needs the explanation.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.tooltip)

## Placement

### Horizontal alignment [#alignment]

Choose `Alignment::Start`, `Center` or `End` for an entry’s value. Entries default to start alignment.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.alignment)

### Grid span [#column_span]

Set the grid span with a number or `Responsive` values. Outer entries fill their grid by default; entries inside grids and repeatable items occupy one column unless configured.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span)

### Full grid span [#column_span_full]

Call `column_span_full()` to occupy every column of the current grid at each container size.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span_full)

### Grid start [#column_start]

Set the starting grid column with a number or responsive values. This can reserve space before an entry.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_start)

### Visual order [#column_order]

Set visual order with a number or responsive values. Negative values precede unordered components; positive values follow them. Keep reading order coherent for keyboard and assistive technology.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_order)

## Links

### Value links [#url_with]

Return a URL or `None` from a typed record closure. Panel links use Inertia navigation; other destinations use ordinary links. Allowed schemes are `http`, `https`, `mailto` and `tel`. A rejected or absent URL leaves the value unlinked.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.url_with)

### Separate browser tab [#open_url_in_new_tab]

Call `open_url_in_new_tab()` beside an entry URL to open that link in another browser tab.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.open_url_in_new_tab)

## Pages

### Excluded operations [#hidden_on]

Call `hidden_on(Operation::Create)`, `Edit` or `View` to exclude entry state on that operation. Repeated calls add exclusions.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_on)

### Allowed operations [#visible_on]

Call `visible_on` with an operation to restrict the entry to that operation. Repeated calls add allowed operations.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_on)

## Who sees an entry

Entry access is evaluated before serialization. A hidden entry contributes no entry state. Route keys and record titles are independent, so avoid sensitive attributes for those resource settings.

### Policy access [#visible_for]

Pass a record-free policy ability to `visible_for`. The server removes denied entries and their values before returning View or action modal content. Record titles and route keys travel independently, so keep those columns nonsensitive. Form entries reject entry abilities, record predicates and suffix actions at boot.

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

```text
the `cost` entry's `visible_for`, `visible_with` and suffix action apply on the View page: put it in the resource's `infolist()`, or hide it from a form with a layout's `visible_for`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_for)

### Record visibility [#visible_with]

Pass `visible_with(|order: &Order| ..)` to decide entry visibility from the record. The server omits a denied entry and its value. Form entries reject this option at boot.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_with)

## Actions beside a value

### Record action [#suffix_action]

Attach a typed record action after the value. Register it in `record_actions` or `view_header_actions`; otherwise the View response fails with the diagnostic below. Its ordinary authorization, confirmation and input apply.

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

```text
the `status` entry's suffix action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_action)

### URL action [#suffix_url_action]

Attach a `UrlAction<M>` after the value. It needs a URL and uses the same scheme checks as an entry link. An action with no URL panics while building the entry.

```text
the `slug` entry's suffix action `preview` has no URL: give it one with `url_with`
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_url_action)

## Layouts

Organize entries with Section, Fieldset, Group, Grid, Flex and Tabs. An infolist configures read-only state rather than editable input. [Section, Fieldset and Group](../layouts/section-and-fieldset.md) describes its containers.

### Outer grid [#infolistcolumns]

Set the outer grid’s column count; its default is two. Numeric counts use a 14rem minimum per column. Use `Responsive` when you need explicit container breakpoints.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.Infolist.html#method.columns)

### Lazy sections [#sectionlazy]

Call `lazy()` on an infolist section to request its entry state when it enters view. The heading supplies a stable key, such as `lazyEntries.search-engines`. Nested lazy sections load independently. Action modal infolists and repeatable entries reject lazy sections at boot.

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

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy)

### Layout policy access [#sectionvisible_for]

Gate a Section, Fieldset, Group, Grid, Flex, Tabs or tab with a record-free policy ability. For a user whom the policy denies, the View page leaves out the layout and the values of every entry inside it, and `assert_infolist_entry_hidden` passes for those entries.

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_for)

### Layout record visibility [#sectionvisible_with]

Pass `visible_with(|product: &Product| ..)` to an infolist's layout to decide from the record whether it shows. A layout that the record hides leaves the page with its entries' values, as one that `visible_for` hides does. Gate access that depends on the user with a policy ability, and combine the two when both apply.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Section;

use crate::models::{Product, ProductPolicy};

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((Section::new("Purchasing")
        .visible_for(ProductPolicy::view_cost)
        .visible_with(|product: &Product| product.cost.is_some())
        .schema((
            TextEntry::new(Product::cost).money("USD"),
            TextEntry::computed("margin", |product: &Product| {
                product.cost.as_ref().map(|cost| product.price.clone() - cost.clone())
            })
            .money("USD"),
        )),))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_with)

### Section actions [#sectionheader_actions]

Pass `InfolistActions::new().add::<A>()` to a section's `header_actions` to put a record action's button beside the heading, and `add_url` for a `UrlAction<M>`, which needs a URL. Register a typed action in `record_actions` or `view_header_actions`: the button runs that declaration, with its authorization, confirmation and input, and shows as the record offers it, disabled or hidden by the action's state on the record. A section that the page hides takes its actions with it, and an action that isn't one of the resource's fails the View response with the diagnostic below.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::entries::{Infolist, InfolistActions, TextEntry};
use halogen::form::Section;

use crate::admin::actions::MarkAsShipped;
use crate::models::Order;

fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components((Section::new("Shipping")
        .header_actions(InfolistActions::new().add::<MarkAsShipped>())
        .schema((
            TextEntry::new(Order::shipped_at)
                .date_time()
                .placeholder("Not shipped yet"),
            TextEntry::new(Order::shipping_country).label("Ships to"),
        )),))
}
# fn main() {}
```

```text
the `Shipping` section's header action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

[API reference](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

## Entries in forms

Place stored or computed TextEntry values, IconEntry, ColorEntry, CodeEntry, KeyValueEntry or custom entries beside editable fields. They are neither validated nor saved. Their names must differ from editable inputs. Relationship entries, RepeatableEntry and ImageEntry require View loading and cannot be form components. Form entries also reject entry-level abilities, record predicates and suffix actions.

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

## Testing

Use `assert_infolist_entry_exists` and `assert_infolist_entry_state` for eager values. Check policy-withheld attributes are absent, and that `assert_infolist_entry_hidden` passes for their entries. Lazy values live under `lazyEntries`, so request their optional prop with `reload_only` and compare that path with `equals`; the state helper rejects lazy entries. [Test resource pages and writes](../testing/resources.md) covers View helpers.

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
        .assert_infolist_entry_hidden("cost")
        .missing("record.cost");
    Ok(())
}
```

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
