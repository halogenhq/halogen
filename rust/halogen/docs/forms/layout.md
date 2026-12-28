# Layout

Arrange fields in columns, put a sidebar beside them and add notes between them.

## Introduction

By default, each field of a form takes a full row. To put fields side by side, place them in a `Grid`:

```rs title="src/admin/resources/customers.rs" preview="Name across the full row, with Email and Phone side by side below it."
use halogen::form::{Form, Grid, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((
        TextInput::new(Customer::name).required(),
        Grid::new().schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        )),
    ))
}
```

A grid is a layout. It changes where fields appear, and never what is saved. You add its fields with `schema`, and you may place one layout inside another.

This page covers grids, rows and the notes you may add between fields. For fields under a heading, in tabs or in steps, see [sections, tabs and wizards](sections.md). An [infolist](../infolists/entries.md) uses the same layouts.

## Choosing the number of columns

By default, a grid has two columns. You may choose another number using `columns`. The form has this method too, but its fields still take the full row until you give them a [column span](fields.md#arranging-fields-in-columns):

```rs title="src/admin/resources/orders.rs" preview="Number and Total side by side, Shipping country below them, and a Notes textarea across the full row."
use halogen::form::{Form, TextInput, Textarea};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.columns(3).components((
        TextInput::new(Order::number)
            .prefix("#")
            .required()
            .column_span(1),
        TextInput::new(Order::total)
            .prefix("$")
            .required()
            .column_span(1),
        TextInput::new(Order::shipping_country)
            .required()
            .column_span(1),
        Textarea::new(Order::notes).rows(3).column_span_full(),
    ))
}
```

The number is a maximum. If the form is too narrow for three columns, it shows two, and one on a phone.

### Adapting to the available width

You may choose the number of columns for each width yourself. Start with the narrowest form, then add a `ContainerSize` from which the number changes. Pass the result to `columns`:

```rs title="src/admin/resources/customers.rs" preview="Name, Email, Phone and Country side by side in one row of four columns."
use halogen::form::{ContainerSize, Form, Grid, Responsive, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Grid::new()
        .columns(
            Responsive::new(1)
                .from(ContainerSize::Sm, 2)
                .from(ContainerSize::Xl, 4),
        )
        .schema((
            TextInput::new(Customer::name).required(),
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
            TextInput::new(Customer::country).required(),
        ))])
}
```

This form has one column at first, two from 24rem and four from 36rem. The width is that of the space around the grid, not of the window, so a form in a narrow modal has fewer columns than on a full page.

These are the sizes:

| Size | Width | Size | Width |
|---|---|---|---|
| `xs` | 20rem | `3xl` | 48rem |
| `sm` | 24rem | `4xl` | 56rem |
| `md` | 28rem | `5xl` | 64rem |
| `lg` | 32rem | `6xl` | 72rem |
| `xl` | 36rem | `7xl` | 80rem |
| `2xl` | 42rem | | |

In code, write the number last, as in `ContainerSize::Sm` and `ContainerSize::Xl3`.

### Placing a layout in a grid

A layout may take several columns of the grid around it, as a field does. The `column_span`, `column_start` and `column_order` methods work as they do [on a field](fields.md#arranging-fields-in-columns). For a span that changes with the width, pass a `Responsive` value to `column_span`.

## Putting a sidebar beside the form

A `Flex` puts its children in one row. In this example, a small section with the status sits beside the details:

```rs title="src/admin/resources/products.rs" preview="A Details section with the name and price beside a Status section with Featured on."
use halogen::form::{ContainerSize, Flex, Form, Section, TextInput, Toggle};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Flex::new().from(ContainerSize::Md).schema((
        Section::new("Details").schema((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::price).prefix("$").required(),
        )),
        Section::new("Status")
            .without_grow()
            .schema([Toggle::new(Product::featured)]),
    ))])
}
```

The `from` method sets the width from which the children share a row. Below it, they are stacked. If you leave it out, they stay side by side on every screen.

By default, the children share the row equally. The `without_grow` method keeps a section or a group at 20rem, and the others take the rest. On a full page, `3xl` is a good width for a form with a sidebar.

## Grouping fields

A `Group` keeps fields together without drawing anything around them. You may use it to stack several sections on one side of a `Flex`, or to give several fields [one condition](conditional-fields.md#showing-several-fields-together).

A group has one column, and you may give it more using `columns`. Its fields may also belong to a [related record](sections.md#edit-one-related-record), such as the customer of an order.

## Joining inputs under one label

Some values read as one, such as a region and its country. A `FusedGroup` joins their inputs into one box with a single label:

```rs title="src/admin/resources/customers.rs" preview="California and United States joined in one box under the label Region and country."
use halogen::form::{Form, FusedGroup, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([FusedGroup::new("Region and country").columns(3).schema((
        TextInput::new(Customer::region),
        TextInput::new(Customer::country).required().column_span(2),
    ))])
}
```

Each input takes an equal part of the box. To make one wider, set the number of parts using `columns`, then give the input a `column_span`.

Each field keeps its own rules, and any errors appear together below the box. Screen readers still read each field's own label. If the box is too narrow, the inputs are stacked.

## Placing labels beside the inputs

By default, a label sits above its input. The `inline_label` method moves every label of a layout beside its input:

```rs title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels to the left of their inputs."
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact").inline_label().schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

You may call it on a grid, a group, a section, a fieldset or tabs. On a narrow screen, the labels move back above. To move one label only, call it [on the field](fields.md#placing-the-label-beside-the-input).

## Choosing the width of the form

By default, a form is up to 48rem wide. It takes the whole page in two cases: when its sections sit side by side, and when a section has its heading beside its fields. A section that holds only repeaters, builders or editors takes the whole page too.

If your form only has a few short fields, you may make it narrower using `max_width`:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, TextInput, Width};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.max_width(Width::FourExtraLarge).components((
        TextInput::new(Customer::name).required(),
        TextInput::new(Customer::email).email().required(),
    ))
}
```

To always fill the page, pass `Width::Full`.

## Listing the sections of a long form

If a form has many [sections](sections.md), you may show links to them above the form using `table_of_contents`:

```rs title="src/admin/resources/products.rs" preview="Links to Details and Inventory above the two sections of a product form."
use halogen::form::{Form, Section, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.table_of_contents().components((
        Section::new("Details").schema([TextInput::new(Product::name).required()]),
        Section::new("Inventory")
            .schema([TextInput::new(Product::sku).label("SKU").required()]),
    ))
}
```

The links stay at the top as someone scrolls, and the current section is highlighted. If the sections sit side by side in a `Flex`, the links are hidden.

## Showing or hiding a layout

You may hide a layout on a page using `hidden_on`, and show it only to some users using `visible_for`. In this example, the cost and the sale price aren't on the create page. On the edit page, only users who may see the cost see them:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, Group, Operation, TextInput};

use crate::models::{Product, ProductPolicy};

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required(),
        Group::new()
            .hidden_on(Operation::Create)
            .visible_for(ProductPolicy::view_cost)
            .schema((
                TextInput::new(Product::cost).prefix("$"),
                TextInput::new(Product::sale_price).prefix("$"),
            )),
    ))
}
```

Hidden fields are neither validated nor saved, even if a request sends a value for them. If a column needs a value, keep its field on the create page.

To show a layout depending on the values in the form, give it a [condition](conditional-fields.md#showing-several-fields-together) using `visible_when` or `hidden_when`.

An [infolist](../infolists/entries.md) takes the same conditions, and there they read the record. You may also decide in your own code, using `visible_with`. A form can't use this method.

## Showing a callout

You may need to tell your team something before they save. A callout shows a note between the fields, and its `status` sets the color and the icon:

```rs title="src/admin/resources/orders.rs" preview="An amber callout headed Check the shipping address, with a line about confirming the ZIP code."
use halogen::Status;
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Callout::new("Check the shipping address")
        .description("Confirm the ZIP code before buying a label.")
        .status(Status::Warning)])
}
```

The `description` is optional. Without a status, a callout is gray and has no icon. Screen readers announce the status too.

To show a callout only when it matters, give it a [condition](conditional-fields.md#comparing-numbers-and-dates).

You may also place a callout, or any other content on this page, between the entries of an infolist, but without form actions.

### Changing the icon and color

If no status fits, you may choose an icon and a color of your own using `icon` and `color`:

```rs title="src/admin/resources/orders.rs" preview="A green Gift order callout with a gift icon."
use halogen::form::*;
use halogen::{Color, Icon};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Callout::new("Gift order")
        .icon(Icon::Gift)
        .color(Color::Success)])
}
```

If you also set a status, your icon and color replace the ones it gives.

### Adding an action to a callout

A callout may hold the [form actions](form-actions.md) that help with its message. Place them below the text using `footer_actions`. This one copies the number from the field below:

```rs title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button below its heading, above the Number input."
use halogen::action::ClientAction;
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Callout::new("Gift order").footer_actions(
            FormActions::new()
                .add_client(ClientAction::copy("Copy number", Order::number)),
        ),
        TextInput::new(Order::number).required(),
    ))
}
```

To place them at the end of the heading's row instead, use `control_actions`:

```rs title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button at the end of its heading row, above the Number input."
use halogen::action::ClientAction;
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Callout::new("Gift order").control_actions(
            FormActions::new()
                .add_client(ClientAction::copy("Copy number", Order::number)),
        ),
        TextInput::new(Order::number).required(),
    ))
}
```

## Explaining an empty list

If a list starts empty, you may say what belongs in it using an `EmptyState`. In this example, a condition hides it once the customer has an address:

```rs title="src/admin/resources/customers.rs" preview="An empty Addresses repeater above a No address yet panel with a map pin."
use halogen::Icon;
use halogen::form::*;
use laravel::db::Json;

use crate::models::Address;

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
pub struct CustomerAddressInput {
    addresses: Option<Json<Vec<Address>>>,
}

pub fn form(form: Form<CustomerAddressInput>) -> Form<CustomerAddressInput> {
    form.components((
        Repeater::new(CustomerAddressInput::addresses).schema(
            |address: Form<Address>| {
                address.components((
                    TextInput::new(Address::label).required(),
                    TextInput::new(Address::street).required(),
                    TextInput::new(Address::city).required(),
                    TextInput::new(Address::country).required(),
                ))
            },
        ),
        EmptyState::new("No address yet")
            .description("Add the address the customer ships to.")
            .icon(Icon::MapPin)
            .visible_when(field(CustomerAddressInput::addresses).blank()),
    ))
}
```

The `description` and `icon` are optional.

## Adding text

For a short note between two fields, use `prime::Text`. It's muted unless you set a `color`:

```rs title="src/admin/resources/orders.rs" preview="A line of blue text saying where refunds go."
use halogen::Color;
use halogen::form::*;

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([prime::Text::new(
        "Refunds go back to the card the customer paid with.",
    )
    .color(Color::Info)])
}
```

For several points, use `prime::UnorderedList`:

```rs title="src/admin/resources/orders.rs" preview="A bulleted list of two packing steps."
prime::UnorderedList::new([
    "Check every item against the packing slip.",
    "Seal the parcel and print the label.",
]),
```

If the note is about one field, prefer its [helper text](fields.md#helping-your-team-fill-in-a-field).

## Adding an icon or an image

You may place an icon using `prime::Icon`. If it means something, say what with a `label`. The label appears when someone points at the icon, and screen readers read it:

```rs title="src/admin/resources/orders.rs" preview="An amber lock icon."
use halogen::form::{Form, prime};
use halogen::{Color, Icon};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([prime::Icon::new(Icon::Lock)
        .label("Only an admin deletes an order")
        .color(Color::Warning)])
}
```

Without a label, screen readers skip the icon.

For an image, pass its URL and a text that describes it to `prime::Image::new`. If the image only decorates the page, use `prime::Image::decorative` instead:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, prime};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        prime::Image::new("/images/size-chart.png", "The sizes in centimeters")
            .width(480),
        prime::Image::decorative("/images/divider.svg")
            .width(480)
            .height(24),
    ))
}
```

By default, an image fills its column. The `width` and `height` methods set its size in pixels. If you only set the width, the height follows. If you only set the height, the image still fills its column and may look stretched, so set both.

## Available methods

These methods arrange fields. The form, a grid, a group and a fused group have most of them:

| Option | Method | Does |
|---|---|---|
| Fields | `components`, `schema` | Add fields to the form or to a layout. |
| Grid | `Grid::new` | Place fields in columns. |
| Row | `Flex::new`, `from` | Place children side by side, from a width. |
| Group | `Group::new` | Keep fields together without a border. |
| Joined inputs | `FusedGroup::new` | Join inputs under one label. |
| Columns | `columns`, `Responsive::new` | Set the number of columns, or one for each width. |
| Fixed width | `without_grow` | Keep a section or group narrow in a row. |
| Labels | `inline_label` | Place labels beside the inputs. |
| Form width | `max_width` | Set the width of the form. |
| Links | `table_of_contents` | List the sections above the form. |
| Position | `column_span`, `column_span_full`, `column_start`, `column_order` | Place a layout in the grid around it. |
| Pages | `hidden_on` | Hide a layout on a page. |
| Condition | `visible_when`, `hidden_when` | Show or hide a layout from the form's values, or an infolist's record. |
| Access | `visible_for` | Show a layout to those with an ability. |
| Record | `visible_with` | Decide from the record, in an infolist. |

These add something to read between the fields:

| Option | Method | Does |
|---|---|---|
| Callout | `Callout::new`, `description` | Show a note. |
| Callout's look | `status`, `icon`, `color` | Set its color and icon. |
| Callout's actions | `footer_actions`, `control_actions` | Add actions below or beside the heading. |
| Empty list | `EmptyState::new`, `description`, `icon` | Explain what is missing. |
| Text | `prime::Text::new`, `color` | Show a line of text. |
| List | `prime::UnorderedList::new` | Show several points. |
| Icon | `prime::Icon::new`, `label`, `color` | Show an icon and what it means. |
| Image | `prime::Image::new`, `decorative` | Show an image. |
| Image size | `width`, `height` | Set its size in pixels. |
