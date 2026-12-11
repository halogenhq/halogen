---
title: Customize the Create page
description: Choose the creation destination, confirmation, form width and header actions, and support repeated record entry.
type: how-to
related:
  - resources/edit-page
  - resources/lifecycle-hooks
  - notifications/reference
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord
---

Configure what users see while creating a record and where they go after it succeeds.

Start with a [registered resource](create-a-resource.md) and its [form](../forms/index.md). [The life of a write](../concepts/writes.md) explains validation, creation and hooks.

## Choose the destination

Return a typed destination from `create_page_redirect`:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::ResourcePage;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn create_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
        ResourcePage::Index
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

This customer form returns to List after creation. Without an override, creation opens Edit. A panel-wide `resource_create_page_redirect(RedirectPage::Index)` sets the default for resources that omit the hook. `Edit` and `View` are other panel defaults.

A resource hook wins over the panel setting. If the user can't open the requested destination, Halogen tries Edit, View, then Index. The destination doesn't grant an ability.

## Keep repeated entry on Create

**Create & create another** starts an empty creation form after a successful write. It remains on Create rather than following the normal redirect. Invalid input stays in the form with field errors, and a save in progress prevents duplicate submission.

`Table::without_create_another()` removes the repeated-entry control from creation pages and list modals. [Simple resources](simple-resources.md) explains that workflow; modal saves retain the list rather than using page redirects.

## Arrange the form and header

Create lives at `/admin/customers/create` and uses the resource's `form`. Sections become cards; fields between sections share a card. `Form::max_width` limits card width, and the resource's `max_content_width` overrides the panel's page width.

`create_header_actions` takes and returns `Actions<Self>`. Create has no header actions by default. A custom action in that header must be recordless because the record doesn't exist yet. Use [page action placement](../actions/placing-actions.md) for supported action kinds.

The bottom action bar offers **Create** and **Cancel** and stays visible while the form extends below it. `without_sticky_form_actions` puts it below the form. `Cmd+S` or `Ctrl+S` submits the form.

## Word the confirmation

`created_notification(record) -> Option<Notification>` returns the toast for the saved record. Return `None` to suppress it. The hook is synchronous and receives the created record; the default confirmation is **Created.**

Use [notification options](../notifications/reference.md) for bodies and follow-up links. Additional messages sent from hooks accumulate beside the creation confirmation.

## Check creation access

The resource's `create` policy protects both the form and its submission. A direct denied page returns `403`; hidden buttons don't replace this server check. Tenant ownership is supplied by the panel, and the resource validates writable fields before writing.

Test invalid input, an unauthorized user and the resulting redirect with [resource assertions](../testing/resources.md). A redirect test should check a destination that the test user can actually open.


## See also

- How-to: [Customize the Edit page](edit-page.md)
- How-to: [Run code around a write](lifecycle-hooks.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
