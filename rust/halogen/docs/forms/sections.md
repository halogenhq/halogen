# Sections, Tabs & Wizards

Group fields under a heading, split them into tabs or ask for them step by step.

## Introduction

A section groups fields that belong together under a heading. For example, you may keep a customer's contact details apart from the rest of the form:

```rs title="src/admin/resources/customers.rs" preview="A Contact section with a mail icon and a description above the Email and Phone inputs."
use halogen::Icon;
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact")
        .description("Where the shop reaches the customer about an order.")
        .icon(Icon::Mail)
        .columns(2)
        .schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        ))])
}
```

The `description`, `icon` and `columns` are optional. Without columns, each field takes a full row.

If a form has too many sections to scroll through, you may split it into [tabs](#tabs). If your team should answer in a certain order, use a [wizard](#wizard). Sections, tabs and steps only arrange fields. They don't change how the record is saved.

## Changing how a section looks

### Placing the heading beside the fields

On a wide page, you may place the heading to the left of the fields using `aside`:

```rs title="src/admin/resources/customers.rs"
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact")
        .description("Where the shop reaches the customer about an order.")
        .aside()
        .schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        ))])
}
```

The fields sit in a card of up to 48rem, and the heading stands beside it on the page. If the section itself is narrower than 48rem, the heading moves above the card.

In such a section, a [toggle](toggle.md) that takes the full width becomes a row of the card, with its switch at the end.

### Saving space

The `compact` method leaves less space around the fields:

```rs title="src/admin/resources/customers.rs" preview="A Contact section with little space around the Email and Phone inputs."
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact").compact().schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

### Making a section less prominent

If a section matters less than the others, give it a quieter background using `secondary`:

```rs title="src/admin/resources/customers.rs" preview="A Contact section on a gray background."
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact").secondary().schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

You may place a section inside another one. The inner section is drawn without a border.

## Folding a section

You may let your team fold a section they don't need using `collapsible`. To keep it folded the next time they open the page, add `persist_collapsed`:

```rs title="src/admin/resources/customers.rs" preview="An open Contact section with an arrow to fold it."
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact")
        .collapsible()
        .persist_collapsed()
        .schema((
            TextInput::new(Customer::email).email().required(),
            TextInput::new(Customer::phone).tel(),
        ))])
}
```

The browser remembers the choice, so it doesn't follow the user to another device.

To start with the section folded, use `collapsed`:

```rs title="src/admin/resources/customers.rs" preview="A folded Contact section showing only its heading."
use halogen::form::{Form, Section, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Section::new("Contact").collapsed().schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

If you call `collapsed` or `persist_collapsed`, you don't need `collapsible` as well. The fields of a folded section are still saved. If one of them has an error, the section opens.

In an [infolist](../infolists/entries.md), a section may also wait to load its values until it scrolls into view, using `lazy`. A form can't use this method.

## Adding buttons to a section

### Beside the heading

You may place [form actions](form-actions.md) at the end of the heading using `header_actions`:

```rs title="src/admin/resources/orders.rs" preview="An Order section with a Copy number button beside its heading."
use halogen::action::ClientAction;
use halogen::form::{Form, FormActions, Section, TextInput};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Section::new("Order")
        .header_actions(
            FormActions::new()
                .add_client(ClientAction::copy("Copy number", Order::number)),
        )
        .schema([TextInput::new(Order::number).prefix("#").required()])])
}
```

### Saving one section

The `footer_actions` method places actions below the fields. Add `SaveSectionAction` there to save the section by itself:

```rs title="src/admin/resources/orders.rs"
use halogen::action::SaveSectionAction;
use halogen::form::{Form, Section, Select};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Section::new("Status")
        .footer_actions([SaveSectionAction])
        .schema([Select::new(Order::status).enum_options()])])
}
```

The button only appears on the edit page. Changes elsewhere in the form stay there, unsaved. To see the button and what happens on the server, read [saving one section](../resources/editing-records.md#saving-one-section).

## Framing fields without a heading

For a small group, a `Fieldset` draws a frame with a label on it. By default, its fields are in two columns. You may choose another number using `columns`:

```rs title="src/admin/resources/customers.rs" preview="The Email and Phone inputs side by side in a frame labeled Contact."
use halogen::form::{Fieldset, Form, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Fieldset::new("Contact").schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

To keep the label without the frame, use `without_border`:

```rs title="src/admin/resources/customers.rs" preview="The label Contact above the Email and Phone inputs, with no frame."
use halogen::form::{Fieldset, Form, TextInput};

use crate::models::Customer;

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Fieldset::new("Contact").without_border().schema((
        TextInput::new(Customer::email).email().required(),
        TextInput::new(Customer::phone).tel(),
    ))])
}
```

Screen readers read the label when someone enters the group. If you need neither a label nor a frame, use a [group](layout.md#grouping-fields).

## Editing one related record

A form may also edit a record that belongs to this one. In this example, the order's form holds the fields of its customer:

```rs title="src/admin/resources/orders.rs" preview="An order number above the name, email and phone of its customer."
use halogen::form::*;

use crate::models::{Customer, Order};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        TextInput::new(Order::number)
            .prefix("#")
            .required()
            .unique(),
        Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
            customer.columns(2).components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
            ))
        }),
    ))
}
```

Use `Group::belongs_to` when the order holds the customer's key, and `Group::has_one` when the related record holds the key. A `Fieldset` has both constructors too, and its label is the name of the relationship. You may change that name using `label`.

Halogen saves both records in one transaction. If one of them fails, neither is written. The events of the customer model run, but the [hooks](../resources/lifecycle-hooks.md) of the customer's resource don't.

If the order has no customer yet, saving the form creates one. Halogen never deletes the related record. To edit several related records, use a [repeater](repeater.md#editing-related-records).

### Who may edit the related record

The related model needs a resource in the same panel, and the policy of that resource applies:

- If someone may not update customers, they see these fields but can't change them.
- If they may not view customers, the fields are hidden. They are also hidden if the order has no customer and the user may not create one.
- If the customer is in the [trash](../resources/deleting-records.md), the fields are hidden until someone restores them.

An error on a related field has the name of the relationship in front, as in `customer.email`. If another user gives the order a different customer while the form is open, Halogen reports a conflict and writes nothing.

### What a related record can't hold

The panel doesn't start if the fields of a related record include:

- another related record
- a field with `distinct`
- a [form action](form-actions.md)
- a select that creates or edits records, or picks them from a table
- a `MorphToSelect`
- a wizard step with `after_validation`

You also can't disable the related record's fields together with one condition. Disable each field instead.

## Tabs

Tabs show one group of fields at a time. Add each one using `tab`. Give `Tab::new` a label, and pass the fields to `schema`:

```rs title="src/admin/resources/products.rs" preview="Details and Pricing tabs with icons, open on the name and keywords of a product."
use halogen::Icon;
use halogen::form::{Form, Tab, Tabs, TextInput, Textarea};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new()
        .tab(Tab::new("Details").icon(Icon::Info).schema((
            TextInput::new(Product::name).required(),
            Textarea::new(Product::keywords),
        )))
        .tab(Tab::new("Pricing").icon(Icon::Tag).columns(2).schema((
            TextInput::new(Product::price).prefix("$").required(),
            TextInput::new(Product::cost).prefix("$"),
        )))])
}
```

Saving the form saves every tab. If a value is invalid, the form opens the tab that holds it and focuses the field. The label of each tab shows its number of errors.

The page's address holds the open tab, so you may share a link to it. The name in the address is the tab's English label, in small letters with dashes between the words. For example, "Search engines" becomes `?tab=search-engines`.

### Opening on another tab

By default, a form opens on its first tab. You may choose another one using `active_tab`, counting from one:

```rs title="src/admin/resources/products.rs" preview="Details and Pricing tabs open on Pricing."
use halogen::form::*;

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new()
        .active_tab(2)
        .tab(Tab::new("Details").schema([TextInput::new(Product::name)]))
        .tab(
            Tab::new("Pricing").schema([TextInput::new(Product::price).prefix("$")]),
        )])
}
```

To open the tab that each user last used, call `persist_tab`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, Tab, Tabs, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new()
        .persist_tab()
        .tab(Tab::new("Details").schema([TextInput::new(Product::name)]))
        .tab(
            Tab::new("Pricing").schema([TextInput::new(Product::price).prefix("$")]),
        )])
}
```

The browser remembers one tab for the whole resource, not one for each record. A tab named in the address comes first, then the remembered one, then the one you chose.

### Showing a badge on a tab

You may add a short text to a tab using `badge`. The badge is gray unless you set `badge_color`:

```rs title="src/admin/resources/products.rs" preview="A Details tab with a green Public badge."
use halogen::Color;
use halogen::form::*;

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new().tab(
        Tab::new("Details")
            .badge("Public")
            .badge_color(Color::Success)
            .schema([TextInput::new(Product::name)]),
    )])
}
```

If the tab holds a list of related records, you may show how many there are using `badge_count`:

```rs title="src/admin/resources/orders.rs" preview="An Items tab with a badge of 2 above two order items."
use halogen::form::*;

use crate::models::Order;
use crate::models::{OrderItem, Product};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Tabs::new().tab(
        Tab::new("Items")
            .badge_count(Order::items)
            .schema([Repeater::has_many(Order::items).schema(
                |item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name)
                            .label("Product")
                            .required(),
                        TextInput::new(OrderItem::quantity).required(),
                        TextInput::new(OrderItem::unit_price).prefix("$").required(),
                    ))
                },
            )]),
    )])
}
```

The number changes as someone adds or removes an item. While a tab has errors, their number replaces the badge.

### Placing the tabs beside the fields

If you have many tabs, you may list them to the left of the fields using `vertical`:

```rs title="src/admin/resources/products.rs"
use halogen::form::*;

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new()
        .vertical()
        .tab(Tab::new("Details").schema([TextInput::new(Product::name)]))
        .tab(
            Tab::new("Pricing").schema([TextInput::new(Product::price).prefix("$")]),
        )])
}
```

On a small screen, they return to a row above the fields.

### Removing the box around the tabs

Tabs sit in a box of their own. You may remove it using `without_container`:

```rs title="src/admin/resources/products.rs" preview="Details and Pricing tabs directly on the page, without a box."
use halogen::form::*;

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([Tabs::new()
        .without_container()
        .tab(Tab::new("Details").schema([TextInput::new(Product::name)]))
        .tab(
            Tab::new("Pricing").schema([TextInput::new(Product::price).prefix("$")]),
        )])
}
```

### Showing a tab to some users only

A tab has the same [visibility methods](layout.md#showing-or-hiding-a-layout) as any layout. In this example, only admins see the total of an order:

```rs title="src/admin/resources/orders.rs"
use halogen::form::*;
use laravel::numeric::Decimal;

use crate::models::{Order, User};

fn form(form: Form<Order>) -> Form<Order> {
    form.components([Tabs::new()
        .tab(Tab::new("Order").schema([TextInput::new(Order::number).required()]))
        .tab(
            Tab::new("Totals")
                .visible_for(|user: &User| user.is_admin())
                .schema([TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .default(Decimal::from(0))]),
        )])
}
```

The default is for the admin's create page. When someone else creates an order, Halogen saves neither the field nor its default. Set the total in a [hook](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) too, or the database refuses the order.

## Wizard

A wizard asks for the fields in steps, and nobody can move on until the current step is valid. Add each one using `step`, with a label for `Step::new` and the fields in `schema`:

```rs title="src/admin/resources/orders.rs" preview="Step 1 of 2, Customer, with a customer select, a country and a Next button."
use halogen::Icon;
use halogen::form::{Form, Select, Step, TextInput, Wizard};

use crate::models::{Customer, Order};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Wizard::new()
        .submit_label("Place order")
        .step(
            Step::new("Customer")
                .description("Who the order is for, and where it ships.")
                .icon(Icon::User)
                .schema((
                    Select::relationship(Order::customer_id, Customer::name)
                        .label("Customer")
                        .required(),
                    TextInput::new(Order::shipping_country).required(),
                )),
        )
        .step(Step::new("Review").icon(Icon::Receipt).columns(2).schema((
            TextInput::new(Order::number).prefix("#").required(),
            TextInput::new(Order::total).prefix("$").required(),
        )))])
}
```

The **Next** button checks the step on the server and saves nothing. If the step has no fields, or if the form is [locked](conditional-fields.md#locking-the-whole-form), the next step opens without a check.

The last step has the button that saves the form. You may change its text using `submit_label`. The whole form is checked once more at that point, and the wizard returns to a step that has an error.

A step may have a `description`, an `icon` and `columns`. On a wide page, the steps are listed above the fields. On a narrow one, the user sees "Step 1 of 2".

A few things differ from other forms:

- The page's address holds the open step, as in `?step=review`. The name comes from the label, as it does for a tab.
- A step hidden by a [condition](conditional-fields.md) is left out.
- The View page shows all the steps below each other.
- There is no keyboard shortcut to save, and no bar for unsaved changes.

### Letting users skip steps

Going through every step is slow when your team only wants to change one value of an existing order. The `skippable_on` method lets them open any step on the pages you name:

```rs title="src/admin/resources/orders.rs" preview="Step 2 of 2, Review, with the total of an order and a Back button."
use halogen::Icon;
use halogen::form::{Form, Operation, Select, Step, TextInput, Wizard};

use crate::models::{Customer, Order};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Wizard::new()
        .skippable_on(Operation::Edit)
        .start_on_step(2)
        .completed_icon(Icon::CircleCheck)
        .step(
            Step::new("Customer").schema([Select::relationship(
                Order::customer_id,
                Customer::name,
            )
            .label("Customer")
            .required()]),
        )
        .step(
            Step::new("Review")
                .schema([TextInput::new(Order::total).prefix("$").required()]),
        )])
}
```

To allow it on every page, use `skippable`. The steps they skip are still checked when the form is saved.

This example also opens on the second step, using `start_on_step`. Steps count from one, and a step named in the address comes first. To change the check mark of a finished step, use `completed_icon`.

### Running code after a step

You may run your own code once a step is valid, before the next one opens. In this example, choosing a customer fills in the country to ship to:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, FormState, Select, Step, TextInput, Wizard};

use crate::models::{Customer, Order, User};

async fn ship_to_customer(
    state: &mut FormState<Order>,
    _user: &User,
) -> laravel::Result<()> {
    if let Some(id) = state.get(Order::customer_id)
        && let Some(customer) = Customer::find(id).await?
    {
        state.set(Order::shipping_country, customer.country);
    }
    Ok(())
}

fn form(form: Form<Order>) -> Form<Order> {
    form.components([Wizard::new()
        .step(
            Step::new("Customer")
                .schema([Select::relationship(Order::customer_id, Customer::name)
                    .label("Customer")
                    .required()])
                .after_validation(ship_to_customer),
        )
        .step(
            Step::new("Shipping")
                .schema([TextInput::new(Order::shipping_country).required()]),
        )])
}
```

The function receives the values of the form and may change them. To stop on this step, return an `InvalidInput` that names the field with the wrong value.

:::warning
The function doesn't run for a step that someone skips. Put rules on the [fields](validation.md) instead.
:::

You may use it in the form of a resource or a relation manager, on a page that saves its form and in the modal of an action. Anywhere else, the panel doesn't start.

## Available methods

These methods are for sections, fieldsets and related records:

| Option | Method | Does |
|---|---|---|
| Section | `Section::new`, `schema` | Group fields under a heading. |
| Heading | `description`, `icon` | Explain the section. |
| Columns | `columns` | Place the fields side by side. |
| Position | `aside` | Place the heading beside the fields. |
| Look | `compact`, `secondary` | Save space, or use a quieter background. |
| Folding | `collapsible`, `collapsed`, `persist_collapsed` | Fold the section and remember it. |
| Buttons | `header_actions`, `footer_actions` | Add actions above or below the fields. |
| Save one section | `SaveSectionAction` | Save the section by itself. |
| Loading | `lazy` | Load an [infolist section](../infolists/entries.md) when it comes into view. |
| Fieldset | `Fieldset::new`, `without_border` | Put a frame or only a label around fields. |
| Related record | `belongs_to`, `has_one`, `label` | Edit the fields of one related record. |

These are for tabs:

| Option | Method | Does |
|---|---|---|
| Tabs | `Tabs::new`, `tab` | Split a form into tabs. |
| Tab | `Tab::new`, `schema`, `icon`, `columns` | Add a tab and its fields. |

| Opening | `active_tab`, `persist_tab` | Choose or remember the open tab. |
| Badge | `badge`, `badge_color`, `badge_count` | Show a text or a number on a tab. |
| Look | `vertical`, `without_container` | List the tabs on the left, or remove the box. |

These are for wizards:

| Option | Method | Does |
|---|---|---|
| Wizard | `Wizard::new`, `step` | Ask for fields in steps. |
| Step | `Step::new`, `schema`, `description`, `icon`, `columns` | Add a step and its fields. |
| Skipping | `skippable`, `skippable_on` | Let users open any step. |
| Opening | `start_on_step` | Choose the first step shown. |
| Labels | `submit_label`, `completed_icon` | Change the save button and the check mark. |
| Code | `after_validation` | Run code once a step is valid. |

Sections, fieldsets and tabs also have the methods of [any layout](layout.md#available-methods), such as `inline_label` and `visible_when`. A section also has `without_grow`.
