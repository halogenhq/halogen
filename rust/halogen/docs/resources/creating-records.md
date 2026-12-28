# Creating Records

Choose the fields, buttons, confirmation and destination for someone adding a record.

## Introduction

When someone adds a customer from the list, Halogen opens the resource's form. The policy's `create` ability decides who may do this. Halogen checks it when the page opens and again when the form is submitted.

You may choose the fields using the `form` method. A team that takes calls may only need a name, an email address and a country:

```rs title="src/admin/resources/customers.rs" preview="A Create customer page with Name, Email and Country fields, an All customers link and a single Create button beside Cancel."
use halogen::action::{Actions, ResourceUrlAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{ResourcePage, Width};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name,
    without_sticky_form_actions
)]
impl halogen::ResourceHooks for CustomerResource {
    fn create_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add_resource_url(
            ResourceUrlAction::new("All customers")
                .url_with(|_| Self::url(ResourcePage::Index)),
        )
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.max_width(Width::Large).components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table
            .columns([TextColumn::new(Customer::name).searchable()])
            .without_create_another()
    }
}
```

If the email address is already in use, the form shows an error beside it. You may give fields a [default value](../forms/fields.md) or [fill them from a link](labels-and-urls.md#prefill).

## Arranging the form

By default, the form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). The buttons stay at the bottom of the window, in a bar that also tells the user whether they have unsaved changes.

The example above makes the form narrower using the `max_width` method. To put the buttons at the end of the form instead, use `without_sticky_form_actions` on the resource. Both settings also apply when [editing a record](editing-records.md).

### Adding a link above the form

The Create page has no header actions by default. You may add some using the `create_header_actions` method. In the example above, **All customers** lets the user check the list before they enter another customer.

The customer doesn't exist yet, so the link must work without a record. Create it using `ResourceUrlAction::new` and build its address with `url_with`. Pass it to `add_resource_url`.

You may also add an [action](../actions/index.md) that runs on the resource.

## Creating several records in a row

The **Create and add another** button saves the record, clears the form and keeps the user on Create. It does this even if you choose a different page to open after saving.

If your team usually adds one record at a time, you may remove this button using the `without_create_another` method on the table. It also works in a [simple resource](listing-records.md#simple-resources).

```rs title="src/admin/resources/categories.rs"
fn table(table: Table<Category>) -> Table<Category> {
    table
        .columns([TextColumn::new(Category::name).searchable()])
        .without_create_another()
}
```

## Adding your own buttons

You may add a button that creates the record with some fields set, such as **Publish** beside **Create**. Pass it to the `save_buttons` method of the form, as shown in [drafts and publishing](drafts-and-publishing.md).

## Choosing where to go after creation

By default, Halogen opens the record for editing. To go somewhere else, use the `create_page_redirect` method. It receives the customer you just created. This example returns to the list:

```rs title="src/admin/resources/customers.rs"
fn create_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
    ResourcePage::Index
}
```

To choose a page for every resource, use the `resource_create_page_redirect` method on the panel. This example opens View after creation and returns to the list after an edit:

```rs title="src/admin/mod.rs"
.resource_create_page_redirect(RedirectPage::View)
.resource_edit_page_redirect(RedirectPage::Index)
```

A resource's own choice wins over the panel's. If the user can't open the page you chose, Halogen tries Edit, then View, then the list.

## Changing the confirmation

After creating a record, Halogen shows a success notification. You may write your own [notification](../panels/notifications.md), such as one with the customer's name. Define this method in a separate `impl CustomerResource` block:

```rs title="src/admin/resources/customers.rs" preview="A success notification titled Customer created with Ethan Carter underneath."
pub fn welcome(name: &str) -> Notification {
    Notification::new("Customer created")
        .status(Status::Success)
        .body(name.to_owned())
}
```

Return it from `created_notification`, which receives the saved record. To show no notification at all, return `None`:

```rs title="src/admin/resources/customers.rs"
fn created_notification(customer: &Customer) -> Option<Notification> {
    Some(Self::welcome(&customer.name))
}
```

To change the values before they are saved, use a [lifecycle hook](lifecycle-hooks.md).

## Available methods

These methods control the Create page and what happens after it.

| Option | Method | Does |
|---|---|---|
| Permission | `create` | Decide who may add a record. |
| Fields | `form` | Define the shared Create and Edit form. |
| Width | `max_width` | Set the width of the form. |
| Buttons | `without_sticky_form_actions` | Keep the buttons at the end of the form. |
| Header | `create_header_actions` | Offer actions above the form. |
| Link | `add_resource_url`, `ResourceUrlAction::new`, `url_with` | Build a link without a record. |
| Repeat entry | `without_create_another` | Remove the second Create button. |
| Own buttons | `save_buttons` on a form | Create the record with some fields set. |
| Destination | `create_page_redirect`, `resource_create_page_redirect` | Choose a page for this resource or the whole panel. |
| Confirmation | `created_notification` | Change or omit the success notification. |
