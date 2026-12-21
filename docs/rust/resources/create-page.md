---
title: Customize the Create page
description: Choose the creation destination, confirmation, form width and header actions, and support repeated record entry.
type: how-to
related:
  - resources/edit-page
  - resources/lifecycle-hooks
  - panels/notifications
  - testing/resources
prerequisites:
  - resources
filament: CreateRecord
---

After a customer save, send the user back to the list or let them enter another customer. Start with a [registered resource](create-a-resource.md) and its [form](../../forms/index.md).

## Choose the destination

Return `ResourcePage::Index` from `CustomerResource::create_page_redirect`. The hook receives the saved `&Customer`. This destination needs no key, so the function leaves the argument unused.

::include[../../../rust/examples/shop/docs/resources/src/create_page.rs#resources/create-page/1]{meta='title="src/admin/resources/customers.rs"'}

The example focuses on the redirect. If you use Shop's customers table, include its required country field in the form too.

By default, Create opens Edit. Set `Panel::resource_create_page_redirect` to `RedirectPage::Index`, `Edit` or `View` for resources without a hook. The resource takes precedence. If the user can't open the chosen record page, Halogen tries Edit, then View, then the list.

## Keep repeated entry on Create

**Create & create another** clears the form after a successful save and keeps the user on Create. Validation errors leave the input in place. The submit button stays disabled during the request.

Call `Table::without_create_another()` to remove that choice from both pages and [list modals](simple-resources.md). A modal save keeps the user on the list.

## Arrange the form and header

At `/admin/customers/create`, Halogen draws the fields from `CustomerResource::form`. Each section gets a card. Fields between sections share one. Set `Form::max_width` for the cards or `max_content_width` on the resource for the page.

The header starts empty. Implement `create_header_actions(actions: Actions<Self>) -> Actions<Self>` to add [actions that run without a record](../../actions/placing-actions.md).

**Create** and **Cancel** stay in view as the user scrolls. Use `without_sticky_form_actions` to put them after the last field. Users can submit with `Cmd+S` or `Ctrl+S`.

## Word the confirmation

The default toast says **Created.** Use `created_notification` to build a [notification](../../panels/notifications.md#options) from the saved customer. This synchronous hook returns `Option<Notification>`. Return `None` to omit the confirmation. Messages from other hooks still appear.

## Check creation access

The server checks the policy's `create` ability on both the page request and submission. A denied page returns `403`. During [the write](../concepts/writes.md), Halogen validates writable fields and supplies the tenant for tenant-owned records.

Test a denied request, invalid input and a successful redirect. Pick a destination the test user can open.

## See also

- How-to: [Customize the Edit page](edit-page.md)
- How-to: [Run code around a write](lifecycle-hooks.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
