# Fields

Label a field, help your team fill it in and decide when the form accepts its value.

## Introduction

A field lets your team edit one value. For example, the shop uses a [text input](text-input.md) for the code on a product's shelf label:

```rs title="src/admin/resources/products.rs" preview="A required SKU input holding AUD-1001."
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::sku).label("SKU").required()])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

This page covers the methods that fields share, such as labels, help and defaults. A field only has the methods that make sense for it.

## Changing the label

By default, Halogen makes the label from the column's name, so `shipping_country` becomes "Shipping country". You may choose another label using `label`:

```rs title="src/admin/resources/orders.rs" preview="An input labelled Order number holding 10263."
TextInput::new(Order::number).label("Order number"),
```

If the heading of a section already names the field, you may hide the label using `hidden_label`. Screen readers still announce it, so keep a label that makes sense on its own:

```rs title="src/admin/resources/products.rs" preview="A Product name section with Aria Wireless Headphones in the input and no repeated label."
Section::new("Product name")
    .schema([TextInput::new(Product::name).hidden_label()]),
```

### Placing the label beside the input

By default, the label sits above the input. Use `inline_label` to put it beside the input. On a narrow form, the label moves back above:

```rs title="src/admin/resources/customers.rs" preview="A Phone label beside an input holding +1 415 555 0142."
TextInput::new(Customer::phone).tel().inline_label(),
```

## Helping your team fill in a field

You may show an example in an empty field using `placeholder`:

```rs title="src/admin/resources/customers.rs" preview="An empty Phone input suggesting +1 555 0100."
use halogen::form::*;

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct ContactInput {
    phone: Option<String>,
}

pub fn form(form: Form<ContactInput>) -> Form<ContactInput> {
    form.components([TextInput::new(ContactInput::phone)
        .tel()
        .placeholder("+1 555 0100")])
}
```

A placeholder disappears as soon as someone types. For instructions that should stay in view, use `helper_text`:

```rs title="src/admin/resources/products.rs" preview="A Stock input showing 25 with Reordered below 10 units underneath."
TextInput::new(Product::stock).helper_text("Reordered below 10 units."),
```

### Adding a hint

To show a short note at the other end of the label's row, use `hint`:

```rs title="src/admin/resources/orders.rs" preview="A Shipping country input with the hint Where the parcel goes."
TextInput::new(Order::shipping_country).hint("Where the parcel goes"),
```

You may add an icon to the hint using `hint_icon`:

```rs title="src/admin/resources/orders.rs" preview="A lock beside the hint Set by the store above order number 10263."
TextInput::new(Order::number)
    .hint("Set by the store")
    .hint_icon(Icon::Lock),
```

To draw attention to the hint, give it a color using `hint_color`:

```rs title="src/admin/resources/products.rs" preview="A Price input with the amber hint Includes tax."
TextInput::new(Product::price)
    .hint("Includes tax")
    .hint_color(Color::Warning),
```

If the icon is enough, you may leave out the text and explain the icon in a tooltip using `hint_icon_tooltip`:

```rs title="src/admin/resources/orders.rs" preview="A lock opposite the Number label. Hover over it to read how the store numbers orders."
TextInput::new(Order::number)
    .hint_icon(Icon::Lock)
    .hint_icon_tooltip("The store numbers orders as customers place them."),
```

To put a button beside the hint, see [form actions](form-actions.md).

### Formatting help and hints

Help and hints may use Markdown. Pass `Text::markdown` to `helper_text` or `hint` in place of plain text.

You may also put an icon right after the label. Pass `Slot::icon` to the `after_label` method:

```rs title="src/admin/resources/products.rs" preview="A store icon after SKU, a Warehouse hint and a reminder with shelf label in bold."
TextInput::new(Product::sku)
    .label("SKU")
    .after_label(Slot::icon(Icon::Store))
    .hint(Text::plain("Warehouse"))
    .helper_text(Text::markdown("Use the code on the **shelf label**.")),
```

For text in the same place, use `Slot::text`. You may put an icon before the text using `prefix_icon`, and color both using `color`:

```rs title="src/admin/resources/products.rs" preview="A gray globe and Public after the Name label."
TextInput::new(Product::name).after_label(
    Slot::text("Public")
        .prefix_icon(Icon::Globe)
        .color(Color::Gray),
),
```

### Counting characters

You may count the characters as someone types. Pass `Slot::character_count` to the `below_content` method. If the field has a maximum length, the count shows it too:

```rs title="src/admin/resources/products.rs" preview="A product code of AUD-1001 with 8 / 32 below it."
TextInput::new(Product::sku)
    .max_length(32)
    .below_content(Slot::character_count()),
```

The `below_content` method takes text and icons as well. A character count can't go after the label.

## Requiring a value

The `required` method adds an asterisk to the label, and the server refuses an empty value:

```rs title="src/admin/resources/customers.rs" preview="An asterisk beside Name above Ethan Carter."
TextInput::new(Customer::name).required(),
```

To require the value on one page only, use `required_on`. Here your team enters the order number when creating an order, and `disabled_on` keeps it from changing on the edit page:

```rs title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 without a required mark on the edit page."
TextInput::new(Order::number)
    .required_on(Operation::Create)
    .disabled_on(Operation::Edit),
```

To require a value without showing the asterisk, use `without_required_mark`:

```rs title="src/admin/resources/categories.rs" preview="A required Name field holding Headphones with no asterisk."
TextInput::new(Category::name)
    .required()
    .without_required_mark(),
```

If the column can't be null, its select, radio, toggle buttons, icon or date is required without calling the method. If you give the field a [default](#setting-a-default), the asterisk isn't shown, because the form starts with a value.

### Checking a field before submission

By default, the server validates a field when the form is submitted. You may also check it as soon as someone changes it and moves on, using `live_validation`. This check saves nothing.

For example, you may tell your team right away that an email address is taken:

```rs title="src/admin/resources/customers.rs" preview="An error below Email says the address is taken, with Phone still empty."
TextInput::new(Customer::email)
    .email()
    .required()
    .unique()
    .live_validation(),
TextInput::new(Customer::phone)
    .tel()
    .without_live_validation(),
```

If the [whole panel](#setting-panel-defaults) checks fields early, you may make one field wait for the submission using `without_live_validation`. For the rules you may add and the wording of errors, see [validation](validation.md).

## Setting a default

You may start the create page with a value using `default`. In this example, each product starts as a draft:

```rs title="src/admin/resources/products.rs" preview="An open Status select with Draft chosen and Active and Archived available."
Select::new(Product::status)
    .enum_options()
    .default(ProductStatus::Draft),
```

If the value depends on the moment or on the user, pass a function to `default_with`. Here an order starts with the current date and time:

```rs title="src/admin/resources/orders.rs"
DateTimePicker::new(Order::placed_at)
    .default_with(async |_: &User| Ok(laravel::now().timestamp())),
```

The function runs on the server, so it may also ask the database. Here a new category goes after the others:

```rs title="src/admin/resources/categories.rs"
TextInput::new(Category::position).default_with(async |_: &User| {
    let listed = Category::query().count().await?;
    Ok(i32::try_from(listed)? + 1)
}),
```

The function runs each time a page loads the form, so keep its query fast. If it returns an error, the page shows that error.

The default also applies when a request creates a record without sending the field. It never changes a record that already exists.

## Showing a field on particular pages

You may hide a field on some pages using `hidden_on`. In this example, the create page doesn't ask when the order shipped:

```rs title="src/admin/resources/orders.rs"
DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create),
```

If it's shorter to list the pages that have the field, use `visible_on`. Call it once for each page. Here the order number appears when creating or viewing an order:

```rs title="src/admin/resources/orders.rs"
TextInput::new(Order::number)
    .required()
    .visible_on(Operation::Create)
    .visible_on(Operation::View),
```

A field that is hidden on a page is neither validated nor saved there. To send a value without showing an input, use a [hidden field](hidden.md).

### Depending on another field

You may hide a field while a [condition](conditional-fields.md) holds using `hidden_when`, and require it using `required_when`. Here the gift message appears, and is required, once someone chooses gift wrapping:

```rs title="src/admin/resources/orders.rs" preview="Gift wrap is on and the required Gift message reads Happy birthday, Maya!"
Toggle::new(Order::gift_wrap),
Textarea::new(Order::notes)
    .label("Gift message")
    .hidden_when(field(Order::gift_wrap).eq(false))
    .required_when(field(Order::gift_wrap).is_true()),
```

The `visible_when` method shows a field only while its condition holds. By default, a field that a condition hides isn't saved. If you want to save it anyway, use `dehydrated_when_hidden`:

```rs title="src/admin/resources/products.rs"
use halogen::form::*;

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Select::new(Product::status).enum_options(),
        Toggle::new(Product::featured)
            .visible_when(field(Product::status).eq("active"))
            .dehydrated_when_hidden(),
    ))
}
```

Here a change to Featured is saved even if someone then turns the product back into a draft. The method doesn't save a field that is hidden on the page, disabled or read-only.

## Preventing changes

If your team should see a value without changing it, use `disabled`:

```rs title="src/admin/resources/products.rs" preview="A disabled product code holding AUD-1001."
TextInput::new(Product::sku).disabled(),
```

To disable it on one page only, use `disabled_on`. Here your team chooses the customer when taking the order, and can't change it later:

```rs title="src/admin/resources/orders.rs" preview="A disabled Customer select showing Ethan Carter."
Select::relationship(Order::customer_id, Customer::name)
    .label("Customer")
    .required()
    .disabled_on(Operation::Edit),
```

To disable it depending on the rest of the form, pass a [condition](conditional-fields.md) to `disabled_when`. Here the shipping method can't change once the order has shipped:

```rs title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."
use halogen::form::{Form, Select, field};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Select::new(Order::status).enum_options(),
        Select::new(Order::shipping_method)
            .enum_options()
            .disabled_when(field(Order::status).is_in(["shipped", "delivered"])),
    ))
}
```

For a value that your application calculates, such as a total, use `read_only`:

```rs title="src/admin/resources/orders.rs" preview="A read-only Total input with a dollar sign before 378.00."
TextInput::new(Order::total).prefix("$").read_only(),
```

The server ignores a value sent for any of these fields, so an edit keeps what the record holds.

A new record still needs a value for each column that can't be empty. Set it in the `mutate_before_create` [hook](../resources/lifecycle-hooks.md). Give the field a [default](#setting-a-default) too, or the panel doesn't start.

### Deciding who may see or change a field

You may show a field only to some users by passing an ability to `visible_for`. If the others may read the value but not change it, use `editable_for`:

```rs title="src/admin/resources/products.rs"
TextInput::new(Product::cost).visible_for(|user: &User| user.is_admin()),
TextInput::new(Product::price).editable_for(|user: &User| user.is_admin()),
```

Here only admins see the cost. Staff see the price but can't change it. To define an ability, see [authorization](../users/authorization.md).

## Focusing a field

You may place the cursor in a field when the page opens using `autofocus`. If several fields ask for it, the first one gets it:

```rs title="src/admin/resources/products.rs" preview="An empty required Name input ready for typing."
TextInput::new(Product::name).required().autofocus(),
```

## Arranging fields in columns

By default, a field takes a full row of the form, or one column inside a [grid](layout.md). You may choose how many columns it takes using `column_span`:

```rs title="src/admin/resources/orders.rs" preview="Number and Total share a row above Notes spanning two columns."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::total).prefix("$").column_span(1),
        Textarea::new(Order::notes).rows(3).column_span(2),
    ))
}
```

To fill the row whatever the number of columns, use `column_span_full`:

```rs title="src/admin/resources/orders.rs" preview="Number and Shipping country share a row above a full-width Notes textarea."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::shipping_country).column_span(1),
        Textarea::new(Order::notes).rows(3).column_span_full(),
    ))
}
```

You may also change the span with the width of the form. Pass a responsive value to `column_span`:

```rs preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."
Grid::new().columns(3).schema((
    TextInput::new(Product::name)
        .column_span(Responsive::new(1).from(ContainerSize::Xl2, 2)),
    TextInput::new(Product::sku),
)),
```

### Choosing a starting column and order

The `column_start` method places a field in a certain column, counting from one. Here the total starts in the second column, and the first one stays empty:

```rs title="src/admin/resources/orders.rs" preview="Number across a full row above Total in the second column, with the first column empty."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number),
        TextInput::new(Order::total)
            .prefix("$")
            .column_span(1)
            .column_start(2),
    ))
}
```

You may change the order on the screen using `column_order`. A field with a negative number comes before the others, and one with a positive number comes after them:

```rs title="src/admin/resources/orders.rs" preview="Total appears before Number, followed by Shipping country on the next row."
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::total)
            .prefix("$")
            .column_span(1)
            .column_order(-1),
        TextInput::new(Order::shipping_country).column_span(1),
    ))
}
```

See [layouts](layout.md) for grids, groups and container sizes.

## Setting panel defaults

You may set some defaults for every form of the panel. Pass `FormDefaults::new` to the panel's `form_defaults` method:

```rs title="src/admin/mod.rs"
.form_defaults(
    FormDefaults::new()
        .without_trim()
        .without_seconds()
        .live_validation(),
)
```

- By default, Halogen trims the spaces around text, except in a password. The `without_trim` method keeps them.
- By default, time pickers show seconds. The `without_seconds` method hides them.
- By default, the server validates a form when it's submitted. The `live_validation` method also checks each field as your team leaves it.

A field's own setting wins over the panel's.

## Collecting a value without saving it

Suppose you want to ask whether to email the customer an order confirmation. Your application needs the answer once, after it creates the order, so it doesn't need a column.

Derive `halogen::Input` on a struct for the extra values, and declare it on the resource with `input = OrderInput`. You may then place its fields beside those of the order, and read the answers in `after_create`:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{DateTimePicker, Form, Operation, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::mail::{self, Message};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Order, OrderPolicy, User};

/// What the order form asks besides the order's columns.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct OrderInput {
    /// Whether the customer gets an email that confirms the order.
    #[serde(default)]
    pub send_confirmation: bool,
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    input = OrderInput,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20),
            Select::relationship(Order::customer_id, Customer::name)
                .searchable()
                .required(),
            TextInput::new(Order::total)
                .prefix("$")
                .required()
                .min_value(0.0),
            TextInput::new(Order::shipping_country)
                .required()
                .max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            Toggle::new(OrderInput::send_confirmation)
                .label("Email the customer a confirmation")
                .default(true)
                .visible_on(Operation::Create),
        ))
    }

    /// Mails the customer their order's confirmation, unless the team turned it off.
    async fn after_create(
        order: &Order,
        input: &OrderInput,
        _user: &User,
    ) -> laravel::Result<()> {
        if !input.send_confirmation {
            return Ok(());
        }
        let Some(customer) = Customer::find(order.customer_id).await? else {
            return Ok(());
        };
        let message = Message::new()
            .subject(format!("Your order #{}", order.number))
            .text(format!("Hi {},\n\nThanks for your order.", customer.name));
        mail::to(&customer.email).queue(message).await
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).searchable()])
    }
}
```

If a request leaves out the toggle, Halogen uses its default, so this example sends the email. To send it only when someone asks, start the toggle off.

To fill in an extra field on the edit page, set its value in `mutate_before_fill`. If the answer decides something before the record is written, read it in the `before_create` or `before_save` [hook](../resources/lifecycle-hooks.md).

An extra input also helps when someone must type an email address twice. The `confirmed` rule compares a field with the one that has the same name and `_confirmation` after it. Only the first is saved on the record:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, CustomerPolicy};

/// The address typed again, which nothing stores.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct CustomerInput {
    #[serde(default)]
    pub email_confirmation: String,
}

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    input = CustomerInput,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email)
                .email()
                .required()
                .unique()
                .confirmed(),
            TextInput::new(CustomerInput::email_confirmation)
                .label("Confirm email")
                .email()
                .required(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name).searchable()])
    }
}
```

## Available methods

For what the endings of the names mean, such as `_when` and `_with`, see [method names](../reference/method-names.md).

| Option | Method | Does |
|---|---|---|
| Label | `label`, `hidden_label`, `inline_label` | Change, hide or move the label. |
| Guidance | `placeholder`, `helper_text` | Show an example or lasting instructions. |
| Hint | `hint`, `hint_icon`, `hint_color`, `hint_icon_tooltip` | Add a note or icon beside the label. |
| Formatting | `Text::plain`, `Text::markdown` | Use plain text or Markdown. |
| Placement | `after_label`, `below_content` | Add content after the label or below the input. |
| Content | `Slot::text`, `Slot::icon`, `Slot::character_count` | Show text, an icon or a count. |
| Decoration | `prefix_icon`, `color` | Add an icon or color to the text. |
| Required | `required`, `required_on`, `required_when` | Require a value always, on a page or under a condition. |

| Asterisk | `without_required_mark` | Hide the mark and keep the rule. |
| Timing | `live_validation`, `without_live_validation` | Check a changed field on blur or wait for submission. |
| Initial value | `default`, `default_with` | Set the value on the create page. |
| Pages | `hidden_on`, `visible_on` | Exclude or include particular pages. |
| Conditions | `hidden_when`, `visible_when`, `dehydrated_when_hidden` | Control visibility and submission. |
| Disabled | `disabled`, `disabled_on`, `disabled_when` | Disable a field always, on a page or under a condition. |
| Read only | `read_only` | Display a value without accepting changes. |
| Access | `visible_for`, `editable_for` | Check an ability to see or edit the value. |
| Focus | `autofocus` | Focus the field when the page opens. |
| Width | `column_span`, `column_span_full` | Take several columns or the full row. |
| Position | `column_start`, `column_order` | Set a starting column or visual order. |
| Panel defaults | `form_defaults`, `FormDefaults::new` | Set defaults for all forms. |
| Panel options | `without_trim`, `without_seconds`, `live_validation` | Keep spaces, omit seconds or check fields early. |
| Extra input | `input` on the resource | Collect a value apart from the record. |
| Confirmation | `confirmed` | Check a second copy of a value. |
