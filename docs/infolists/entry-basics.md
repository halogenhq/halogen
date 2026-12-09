---
title: Entry basics
description: Shared entry options for labels, placement, links, visibility and actions, with layouts and read-only entries in forms.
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

Shared options control labels, placement, links and visibility for [`TextEntry`](text-entry.md), [`IconEntry`](icon-entry.md), [`ImageEntry`](image-entry.md), [`ColorEntry`](color-entry.md), [`CodeEntry`](code-entry.md), [`KeyValueEntry`](key-value-entry.md) and [`RepeatableEntry`](repeatable-entry.md).

## Usage

A product's View page in Shop labels, places and links its entries with the shared options, and keeps what the shop pays for a product to the admins:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The function is the resource's `infolist`, as in [Infolists](index.md#an-infolist-in-a-resource).

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | words or a catalog key | The label above the value |
| [`hidden_label`](#hidden_label) | | Keeps the label for screen readers alone |
| [`inline_label`](#inline_label) | | Puts the label beside the value |
| [`placeholder`](#placeholder) | `impl Into<String>` | What shows when there is no value |
| [`helper_text`](#helper_text) | `impl Into<String>` | A hint under the value |
| [`tooltip`](#tooltip) | `impl Into<String>` | Text on hover or focus of the value |
| [`alignment`](#alignment) | `Alignment` | Where the value sits in the entry |
| [`column_span`](#column_span) | a number or `Responsive` | How many grid columns the entry spans |
| [`column_span_full`](#column_span_full) | | Spans every grid column |
| [`column_start`](#column_start), [`column_order`](#column_order) | a number or `Responsive` | Where the entry sits in its grid |
| [`url`](#url) | `Fn(&M) -> impl Into<Option<String>>` | Links the value |
| [`open_url_in_new_tab`](#open_url_in_new_tab) | | Opens the link in a new tab |
| [`hidden_on`](#hidden_on), [`visible_on`](#visible_on) | `Operation` | The pages that show the entry |
| [`visible_to`](#visible_to) | a policy method without a record | The users who receive the entry |
| [`visible`](#visible) | `Fn(&M) -> bool` | The records that show the entry |
| [`suffix_action`](#suffix_action) | an action type | A record action after the value |
| [`suffix_url_action`](#suffix_url_action) | `UrlAction<M>` | A link button after the value |

## Labels

### `label`

Sets the label. It defaults to the entry's name in sentence case, so `Product::created_at` reads **Created at**. A relationship entry is named after its relation and column, as `category__name`, so give it a label. The label takes plain words or a key of your application's [catalog](../panels/languages.md), which reads in the user's language.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Takes the label off the screen, where the value speaks for itself, as a product's name set as the page's headline. Screen readers still announce it.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.hidden_label)

### `inline_label`

Moves the label beside the value, into a label column of one width, so the values of every inline entry in the infolist line up. It suits short values that read as a list of facts, such as a price and a cost.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.inline_label)

## Empty values and hints

### `placeholder`

Shows muted text where the record holds no value, such as "Not set" for a cost nobody entered. Without one, an empty entry shows a dash. In a form, an entry shows its placeholder on the create page, which has no record yet.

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

Adds a hint under the value, in small muted text.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.helper_text)

### `tooltip`

Shows text when the user hovers over the value or focuses it. A value that links somewhere keeps its link, which becomes the tooltip's trigger.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.tooltip)

## Placement

### `alignment`

Places the value at the start, the center or the end of the entry: `Alignment::Start`, the default, `Alignment::Center` or `Alignment::End`. `Alignment` is `halogen::entries::Alignment`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.alignment)

### `column_span`

Sets how many columns of its grid the entry spans: a number at every container size, or a [`Responsive`](../forms/grid-and-flex.md) of numbers or `ColumnSpan`s that changes with the space the infolist has. An entry spans one column unless set.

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

Spans every column of the grid, at every size, for a value that needs the width, such as a description or a table of specifications.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_span_full)

### `column_start`

Starts the entry at a column of its grid, a number or a `Responsive` of them, leaving the columns before it empty on that row.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_start)

### `column_order`

Moves the entry in its grid's order: below zero before the components without one, above zero after them. A `Responsive` gives each container size its own order, as `Responsive::new(-1).at(ContainerSize::Xl2, 0)` puts the entry first on a narrow page and in its place on a wide one.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.column_order)

## Links

### `url`

Links the value to the URL that the closure gives the record, or to nothing when it gives `None`. A URL of the panel, as `/admin/categories/audio/edit`, opens with an Inertia visit, and any other as a plain link. A URL whose scheme isn't `http`, `https`, `mailto` or `tel`, such as `javascript:`, links nowhere: the server checks it before the page receives it.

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

Opens the entry's link in a new tab, which keeps the panel's page open.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.open_url_in_new_tab)

## Pages

### `hidden_on`

Leaves the entry off the create, edit or View page, `Operation::Create`, `Operation::Edit` or `Operation::View`, which then receives no value of it. It matters for the entries of a form, which shows on several pages; an infolist shows on the View page alone. Each call adds a page.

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

Shows the entry on the named page alone, or with more calls on those pages alone, and leaves it off the others as `hidden_on` does.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_on)

## Who sees an entry

`visible_to` and `visible` decide who receives an entry, and the server applies both before the page leaves it. A withheld entry is absent from the schema, and Halogen omits its entry state. The route key and record-title attribute travel independently, so neither should name a sensitive column. Both work on the View page and in the modal of an action that shows an infolist.

### `visible_to`

Shows the entry only to the users whom a policy method without a record allows. Shop's `ProductPolicy` has one for what the shop pays for a product, so the staff open the same product page as the admins, without the cost:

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

It applies in an infolist. A form shows its entries to everyone who opens it, so a form that holds an entry with `visible_to` fails the panel's boot:

```text
the `cost` entry's `visible_to`, `visible` and suffix action apply on the View page: put it in the resource's `infolist()`, or hide it from a form with a layout's `visible_to`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible_to)

### `visible`

Shows the entry only on the records for which the closure returns `true`. Only a shipped order shows when it shipped:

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

Like `visible_to`, it applies in an infolist, and a form that holds an entry with it fails the panel's boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.visible)

## Actions beside a value

### `suffix_action`

Places one of the resource's record actions after the value, as **Mark as shipped** beside an order's status. The action shows as the record offers it to the user: hidden or disabled as its `authorize`, `visible` and `disabled` say. It runs as it does from the page's header, with its confirmation, its modal and its toast.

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

The action must be one of the resource's `record_actions` or `view_header_actions`, as `MarkAsShipped` is among Shop's order actions. Otherwise the View page answers `500` with:

```text
the `status` entry's suffix action `mark-as-shipped` isn't one of the resource's record actions: add it to `record_actions` or `view_header_actions`
```

It applies in an infolist, and a form that holds an entry with it fails the panel's boot. The [layout actions](#sectionheader_actions) place record actions beside a section’s heading.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_action)

### `suffix_url_action`

Places a [URL action](../actions/url-actions.md) after the value, a button that opens a link. It shows on the records whose URL it may open, under the same scheme rules as [`url`](#url), and on no other. The [Usage](#usage) sample previews a product on the store this way.

An action without a URL panics when the panel boots:

```text
the `slug` entry's suffix action `preview` has no URL: give it one with `url`
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.TextEntry.html#method.suffix_url_action)

## Layouts

An infolist holds the layouts a form holds, `Section`, `Fieldset`, `Group`, `Grid`, `Flex` and `Tabs`, with the options that [Section, Fieldset and Group](../forms/section-and-fieldset.md) and [Grid, Flex and container sizes](../forms/grid-and-flex.md) describe. A layout can withhold its entries together. The following options control an infolist’s layout and loading.

### `Infolist::columns`

Sets how many columns the infolist lays its components out in, two unless set. For `columns(3)`, it shows one column below 28rem, two from 28rem and three from 42rem of container width. A [`Responsive`](../forms/grid-and-flex.md) sets the columns at each container size.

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

Loads a section's entries once the section scrolls into view, rather than with the record, so what's slow to work out never holds up the page. The page receives them as the optional prop `lazyEntries.<key>`, whose key is the heading's slug, as `lazyEntries.search-engines`. A lazy section inside another one loads its own entries in turn.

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

An action’s modal shows its content at once, so its infolist holds no lazy section. A `RepeatableEntry` also loads its items with the record. Either rejects a lazy section at boot.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy)

### `Section::visible_to`

Withholds a layout from users whom the ability denies.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_to)

### `Section::visible`

Withholds a layout on records the closure rejects. Both visibility options leave the layout, its entries and their values out of the page. The admins’ purchasing details sit in a section of their own:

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

`visible(|order: &Order| order.status.is_open())` keeps a layout for the records the closure accepts.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible)

### `Section::header_actions`

Places the resource’s typed record actions beside the section’s heading. Each action receives its per-record state, as an entry’s suffix action does.

[docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions)

## Entries in forms

A form can hold entries among its fields, to set read-only facts beside them: a `TextEntry` of a column, a `TextEntry::state`, an `IconEntry`, a `ColorEntry`, a `CodeEntry`, a `KeyValueEntry`, and a [custom entry](../extending/custom-components.md). The form never validates or saves them, and each needs a name that no field of the form has, since its value would replace the field's. The create page has no record, so `hidden_on(Operation::Create)` leaves an entry off it:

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

A relationship entry, a `RepeatableEntry` and an `ImageEntry` show what the View page loads with the record, so only an infolist holds them, and a form that holds one doesn't compile. `visible_to`, `visible` and the suffix actions are an infolist's alone too, and a form that holds an entry with any of them fails the panel's boot.

## Testing

`assert_infolist_entry_exists` and `assert_infolist_entry_state` read a page's entries by name: the column's name, as `cost`, a relationship's, as `category__name`, or a `TextEntry::state`'s. Use `assert_infolist_entry_state` for a value in `record`. `assert_infolist_entry_hidden` checks entries hidden by operation or a surrounding layout. Check `missing("record.cost")` when visibility rules withhold the cost:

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

A lazy section’s entries load apart from the page. After `reload_only(&["lazyEntries.search-engines"])`, use `equals("lazyEntries.search-engines.values.keywords", expected)` to check a value. `assert_infolist_entry_state` reads `record` and rejects entries in lazy sections. [Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Concept: [Infolists](index.md)
- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Section, Fieldset and Group](../forms/section-and-fieldset.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
