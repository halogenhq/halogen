# Entries

Label an entry, link it, decide who sees it and arrange it beside the others.

## Introduction

An entry shows one value of a record under a label. Here, two [text entries](text-entry.md) show a product's name and price:

```rs title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones beside a price of $249.00."
use halogen::entries::{Infolist, TextEntry};

use crate::models::Product;

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name),
        TextEntry::new(Product::price).money("USD"),
    ))
}
```

The methods on this page work on every kind of entry, such as an [icon](icon-entry.md), an [image](image-entry.md) or a [repeatable entry](repeatable-entry.md).

If no built-in entry fits your value, you may draw it with a [component of your own](../customization/custom-components.md).

## Changing the label

By default, Halogen makes the label from the column's name. For example, `created_at` becomes "Created at". You may write your own using `label`:

```rs title="src/admin/resources/products.rs" preview="An entry labelled SKU showing AUD-1001."
TextEntry::new(Product::sku).label("SKU"),
```

You may also pass a key from your [language files](../panels/languages.md) to translate the label.

If the value speaks for itself, you may hide the label using `hidden_label`. A screen reader still announces it:

```rs title="src/admin/resources/products.rs" preview="Aria Wireless Headphones with no label above it."
TextEntry::new(Product::name).hidden_label(),
```

### Placing the label beside the value

By default, the label sits above the value. You may put both on one line using `inline_label`:

```rs title="src/admin/resources/products.rs" preview="Price and Stock side by side, with $249.00 and 25 on the same line as their labels."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::price).money("USD").inline_label(),
        TextEntry::new(Product::stock).numeric(0).inline_label(),
    ))
}
```

Inline labels all have the same width, so the values line up. On a narrow page, the label moves back above.

## Explaining a value

By default, an empty value shows a dash. If the gap means something, you may say so using `placeholder`. Here, the order is still waiting to ship:

```rs title="src/admin/resources/orders.rs" preview="Shipped at showing Not shipped yet in muted text."
use halogen::entries::{Infolist, TextEntry};

use crate::models::Order;

pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([TextEntry::new(Order::shipped_at)
        .date_time()
        .placeholder("Not shipped yet")])
}
```

To add a line of help below the value, use `helper_text`:

```rs title="src/admin/resources/products.rs" preview="A stock of 25 with Reordered below 10 units underneath."
TextEntry::new(Product::stock)
    .numeric(0)
    .helper_text("Reordered below 10 units."),
```

If only some people need the explanation, use `tooltip`. The text appears when someone hovers over the value or focuses it:

```rs title="src/admin/resources/products.rs"
TextEntry::new(Product::stock)
    .numeric(0)
    .tooltip("Units on the warehouse's shelf"),
```

## Linking a value

You may turn a value into a link using `url_with`. Your function receives the record and returns the address:

```rs title="src/admin/resources/customers.rs" preview="An email address, ethan.carter@example.com, shown as a link."
TextEntry::new(Customer::email)
    .url_with(|customer: &Customer| format!("mailto:{}", customer.email)),
```

If a record has nowhere to link to, return `None`.

The address may be a path in your application or start with `https`, `http`, `mailto` or `tel`. With any other scheme, the value appears without a link. A path inside the panel opens without reloading the page.

To open the link in another tab, add `open_url_in_new_tab`:

```rs title="src/admin/resources/products.rs"
TextEntry::new(Product::slug)
    .label("Store page")
    .url_with(|product: &Product| {
        format!("https://shop.example.com/products/{}", product.slug)
    })
    .open_url_in_new_tab(),
```

## Adding a button beside a value

You may offer a [record action](../actions/index.md) next to the value it changes. Pass the action's type to `suffix_action`. Here, your team can ship an order right beside its status:

```rs title="src/admin/resources/orders.rs" preview="A View page for order 10316 with a truck button beside its amber Pending badge."
use halogen::action::Actions;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::actions::MarkAsShipped;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>()
    }

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([TextEntry::new(Order::status)
            .badge()
            .enum_labels()
            .enum_colors()
            .suffix_action::<MarkAsShipped>()])
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

An action with an icon appears as an icon button, and one without appears as a link. It follows the same rules as an action at the top of the page. For example, if the action hides itself on this record, the button disappears.

:::warning
Add the action to the resource's `record_actions` or `view_header_actions` as well. If you leave it out, the View page fails with a 500 error that names the action.
:::

If the button should open a page, create it with `UrlAction::new` and pass it to `suffix_url_action`:

```rs title="src/admin/resources/products.rs" preview="A View page with a button that opens another page beside the name Aria Wireless Headphones."
use halogen::Icon;
use halogen::action::UrlAction;
use halogen::entries::{Infolist, TextEntry};

use crate::models::Product;

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([TextEntry::new(Product::name).suffix_url_action(
        UrlAction::new("Preview")
            .icon(Icon::ExternalLink)
            .url_with(|product: &Product| {
                format!(
                    "https://shop.example.com/products/{}?preview=1",
                    product.slug
                )
            })
            .open_url_in_new_tab(),
    )])
}
```

### Adding a button to a section

If an action concerns several entries, you may put it beside the heading of their [section](../forms/sections.md) using `header_actions`:

```rs title="src/admin/resources/orders.rs" preview="A Shipping section with a Mark as shipped button beside its heading, above Not shipped yet beside Ships to France."
use halogen::action::Actions;
use halogen::entries::{Infolist, InfolistActions, TextEntry};
use halogen::form::{Form, Section, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::actions::MarkAsShipped;
use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add::<MarkAsShipped>()
    }

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([Section::new("Shipping")
            .header_actions(InfolistActions::new().add::<MarkAsShipped>())
            .schema((
                TextEntry::new(Order::shipped_at)
                    .date_time()
                    .placeholder("Not shipped yet"),
                TextEntry::new(Order::shipping_country).label("Ships to"),
            ))])
    }

    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

Start the list of buttons with `InfolistActions::new`. Its `add` method takes one of the resource's record actions. To open a page from the heading, use `add_url`:

```rs title="src/admin/resources/orders.rs" preview="A Customer section with an Open customer button beside its heading, above Ships to France."
Section::new("Customer")
    .header_actions(InfolistActions::new().add_url(
        UrlAction::new("Open customer").url_with(|order: &Order| {
            format!("/admin/customers/{}/edit", order.customer_id)
        }),
    ))
    .schema([TextEntry::new(Order::shipping_country).label("Ships to")]),
```

## Arranging entries in columns

By default, an infolist has up to four columns, as many as keep `14rem` each: one on a phone, two from `28rem`, three from `42rem` and four from `56rem`. A short value, such as a text, an icon, an image or a progress bar, takes one column.

These take the full row, because they may be long:

- [rich text, a list or clamped text](text-entry.md)
- [code and key-value pairs](code-and-key-value-entries.md)
- [repeated records](repeatable-entry.md)
- a [section](../forms/sections.md)

You may set the number of columns using `columns`. Here, three short values share a row:

```rs title="src/admin/resources/products.rs" preview="Name, SKU and Stock side by side in three columns."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name),
        TextEntry::new(Product::sku).label("SKU"),
        TextEntry::new(Product::stock).numeric(0),
    ))
}
```

To let an entry take several columns, use `column_span`. In this example, the name takes two and leaves one for the price:

```rs title="src/admin/resources/products.rs" preview="Aria Wireless Headphones across two columns with its price in the third."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name).column_span(2),
        TextEntry::new(Product::price).money("USD").column_span(1),
    ))
}
```

Inside a [grid, a group or a fieldset](../forms/layout.md), every entry takes one column by default. You may give it the whole row using `column_span_full`:

```rs title="src/admin/resources/orders.rs" preview="Number and Total side by side above Notes across the full width."
pub fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
    infolist.components([Grid::new().schema((
        TextEntry::new(Order::number),
        TextEntry::new(Order::total).money("USD"),
        TextEntry::new(Order::notes).column_span_full(),
    ))])
}
```

### Changing the layout with the width

You may choose different numbers for narrow and wide containers. Pass a responsive value to `columns` and `column_span`. Here, the entries stack until the container is 32rem wide:

```rs title="src/admin/resources/products.rs" preview="The name across two columns beside the price, and one above the other in a narrow container."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist
        .columns(Responsive::new(1).from(ContainerSize::Lg, 3))
        .components((
            TextEntry::new(Product::name)
                .column_span(Responsive::new(1).from(ContainerSize::Lg, 2)),
            TextEntry::new(Product::price).money("USD").column_span(1),
        ))
}
```

### Choosing a starting column and order

You may leave a gap before an entry using `column_start`, which counts the columns from one. This example leaves the first column empty:

```rs title="src/admin/resources/products.rs" preview="Name in the second column and SKU in the third, with a gap before them."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.columns(3).components((
        TextEntry::new(Product::name).column_span(1).column_start(2),
        TextEntry::new(Product::sku).label("SKU").column_span(1),
    ))
}
```

To move an entry on screen without moving its code, use `column_order`. Negative numbers come before the entries without an order, and positive numbers come after them:

```rs title="src/admin/resources/products.rs" preview="Name appears before SKU, which the code lists first."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::sku).label("SKU").column_span(1),
        TextEntry::new(Product::name)
            .column_span(1)
            .column_order(-1),
    ))
}
```

Both methods take a responsive value too.

### Aligning a value

By default, a value starts at the same edge as its label. You may move it to the center or the end of its column using `alignment`:

```rs title="src/admin/resources/orders.rs" preview="A total of $378.00 at the right edge below its label at the left."
TextEntry::new(Order::total)
    .money("USD")
    .alignment(Alignment::End),
```

## Deciding who sees a value

Some values are only for part of your team. For example, only admins may know what the shop pays its supplier. You may write that rule as an [ability](../users/authorization.md) on the product's policy:

```rs title="src/models/product.rs"
use laravel::auth::policy;

use crate::models::User;

pub struct ProductPolicy;

#[policy]
impl ProductPolicy {
    pub fn view_cost(user: &User) -> bool {
        user.is_admin()
    }
}
```

Then pass the ability to `visible_for`. It must be an ability that takes only the user, without a record:

```rs title="src/admin/resources/products.rs"
TextEntry::new(Product::cost)
    .money("USD")
    .visible_for(ProductPolicy::view_cost),
```

The server checks the ability before it sends the page. A user without it receives neither the entry nor its value.

### Checking the record

If the answer depends on the record, use `visible_with`. Here, the entry only appears once the order has shipped:

```rs title="src/admin/resources/orders.rs"
TextEntry::new(Order::shipped_at)
    .date_time()
    .visible_with(|order: &Order| order.shipped_at.is_some()),
```

The function runs on the server, so a hidden value never reaches the browser. The [HTTP API](../ai-and-api/http-api.md) leaves the value out of the record too.

:::warning
Tables and exports don't run this function. To keep a value from a user there as well, use `visible_for`.
:::

If the user may not list a related resource, Halogen doesn't load its records. Read such a relationship using `try_loaded` in your function.

### Hiding a whole section

You may use both methods on a section or another layout. If either check fails, the server leaves out everything inside. Here, the margin gives away the cost, so one section protects them both:

```rs title="src/admin/resources/products.rs" preview="A Purchasing section with a cost of $118.50 and a margin of $130.50."
use halogen::entries::{Infolist, TextEntry};
use halogen::form::Section;

use crate::models::{Product, ProductPolicy};

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([Section::new("Purchasing")
        .visible_for(ProductPolicy::view_cost)
        .visible_with(|product: &Product| product.cost.is_some())
        .schema((
            TextEntry::new(Product::cost).money("USD"),
            TextEntry::computed("margin", |product: &Product| {
                product
                    .cost
                    .as_ref()
                    .map(|cost| product.price.clone() - cost.clone())
            })
            .money("USD"),
        ))])
}
```

## Loading a section later

A long page may hold values that few people read. You may load them only when someone scrolls to their section, using `lazy`:

```rs title="src/admin/resources/products.rs" preview="The name Aria Wireless Headphones above a Search engines section with gray bars in place of its entries."
use halogen::entries::{CodeEntry, Infolist, TextEntry};
use halogen::form::{Language, Section};

use crate::models::Product;

pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        TextEntry::new(Product::name).column_span_full(),
        Section::new("Search engines").lazy().collapsible().schema((
            TextEntry::new(Product::keywords).separator(",").badge(),
            CodeEntry::new(Product::structured_data).language(Language::Json),
        )),
    ))
}
```

While the entries load, the section shows gray bars in their place. If a lazy section holds another one, each loads by itself.

## Using an entry in a form

You may put an entry between the fields of a [form](../forms/index.md). The form shows it, but doesn't validate or save it. Here, your team sees when the order was placed while they edit its number:

```rs title="src/admin/resources/orders.rs" preview="An edit page with an order number of 10263 above Placed, Nov 14, 2026, 9:30 AM."
use halogen::entries::TextEntry;
use halogen::form::{Form, Operation, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required(),
            TextEntry::new(Order::placed_at)
                .label("Placed")
                .date_time()
                .hidden_on(Operation::Create),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

The create page has no record to read, so an entry shows its placeholder there. That's why the example leaves the entry out of that page using `hidden_on`.

If it's shorter to say where the entry belongs, use `visible_on`:

```rs title="src/admin/resources/orders.rs"
TextEntry::new(Order::shipped_at)
    .date_time()
    .placeholder("Not shipped yet")
    .visible_on(Operation::Edit),
```

Call either method once for each page.

If you calculate the value, give the entry a name that no field of the form uses.

A form only takes an entry that shows the record's own value:

- a [text entry](text-entry.md) with a stored or calculated value
- an [icon entry](icon-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

The compiler rejects images, files, sparklines, repeatable entries, related records and loaded values in a form. An entry with a suffix action, `visible_for` or `visible_with` needs an infolist too. If a form holds one of those, the panel fails to start.

To hide an entry of a form from some users, call `visible_for` on the section around it.

## Available methods

| Option | Method | Does |
|---|---|---|
| Label | `label`, `hidden_label`, `inline_label` | Change, hide or move the label. |
| Empty value | `placeholder` | Say what a missing value means. |
| Help | `helper_text`, `tooltip` | Explain the value below it or on hover and focus. |
| Alignment | `alignment` | Place the value at the start, center or end. |
| Link | `url_with`, `open_url_in_new_tab` | Link the value and open another tab. |
| Button | `suffix_action`, `suffix_url_action` | Offer an action or a page after the value. |
| Section buttons | `header_actions`, `InfolistActions::new`, `InfolistActions::add`, `InfolistActions::add_url` | Put buttons beside a section's heading. |
| Columns | `columns` on the infolist | Set the number of columns. |
| Width | `column_span`, `column_span_full` | Take several columns or the full row. |
| Position | `column_start`, `column_order` | Set a starting column or the order on screen. |
| Access | `visible_for` | Require an ability to receive the value. |
| Record | `visible_with` | Check the record before sending the value. |
| Pages | `hidden_on`, `visible_on` | Leave the entry out of a form's page or keep it to one. |
| Loading | `lazy` on a section | Load the values when the section comes into view. |
