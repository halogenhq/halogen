---
title: Creating Records
description: Choose the fields, buttons, confirmation and destination for someone adding a record.
type: how-to
related:
  - resources/listing-records
  - resources/editing-records
  - resources/lifecycle-hooks
  - forms/validation
filament: CreateRecord
---

## Introduction

When someone adds a customer from the list, Halogen opens the resource's form. The :rust[`create`]:go[`Create`]:php[`create`] ability on the [policy](../users/policies.md) decides who may add a customer. Halogen checks it again when the user submits the form.

Use the :rust[`form`]:go[`Form`]:php[`form`] method to choose the fields. For example, a team taking calls may only need a name, an email address and a country:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/form]{meta='title="src/admin/resources/customers.rs" preview="A Create customer page with Name, Email and Country fields, an All customers link and a single Create button beside Cancel."'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/form]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Creating/CustomerResource.php#resources/creating-records/form]{meta='title="app/Admin/CustomerResource.php"'}

If the email address is already in use, the form shows an error beside it. You may set [defaults](../forms/fields.md) for fields or [fill them from a link](labels-and-urls.md#prefill).

## Arranging the form

By default, the form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form) and the buttons stay at the bottom of the window. The bar also tells your team whether they have unsaved changes.

For a short form like the one above, you may limit its width using :rust[`max_width`]:go[`MaxWidth`]:php[`maxWidth`]. :rust[Use `without_sticky_form_actions` on the resource to put the buttons at the end of the form. Both settings also apply]:go[Use `WithoutStickyFormActions` on the resource to put the buttons at the end of the form. Both settings also apply]:php[The width also applies] when [editing a record](editing-records.md).

### Adding a link above the form

The Create page has no header actions by default. In the example above, :rust[`create_header_actions`]:go[`CreateHeaderActions`]:php[`createHeaderActions`] adds **All customers** so the user can check the list before entering another customer.

The customer doesn't exist yet, so the link needs to work without a record. Use :rust[`ResourceUrlAction::new`]:go[`NewResourceURLAction`]:php[`UrlAction::make`] with :rust[`url_with`]:go[`URLFunc`]:php[`url`] to build it.:rust[ Pass it to `add_resource_url`.]

You may also offer an [action](../actions/index.md) that runs on the resource.

## Creating several records in a row

By default, **Create & create another** saves the record and clears the form for the next one.:rust[ It keeps the user on Create even if you choose a different destination after saving.]:go[ It keeps the user on Create even if you choose a different destination after saving.]

:::rust
If your team usually adds one record at a time, use `without_create_another` on the table. The same setting works in a [simple resource](listing-records.md#simple-resources):
:::

:::go
If your team usually adds one record at a time, use `WithoutCreateAnother` on the table. The same setting works in a [simple resource](listing-records.md#simple-resources):
:::

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}

## Choosing where to go after creation

By default, Halogen opens the record for editing. To return to the list instead, use :rust[`create_page_redirect`]:go[`CreatePageRedirectFunc`]:php[`createPageRedirect`]. The method receives the customer you just created:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/create-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/pages/create-page-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/CustomerResource.php#resources/pages/create-page-1]{meta='title="app/Admin/CustomerResource.php"'}

To choose a default for every resource, use :rust[`resource_create_page_redirect`]:go[`ResourceCreatePageRedirect`]:php[`resourceCreatePageRedirect`] on the panel. This example opens View after creation and returns to the list after an edit:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/panel.go#resources/pages/edit-page-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/AdminPanelProvider.php#resources/pages/edit-page-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The resource's choice takes precedence over the panel's default. If the user can't open the requested page, Halogen tries Edit, then View, then the list.

## Changing the confirmation

By default, Halogen shows a success notification after creating a record. You may include the customer's name in your own [notification](../panels/notifications.md). :rust[Define this method in a separate `impl CustomerResource` block:]:go[For example, you may build the message in a function that takes the customer's name:]:php[For example, you may build the message in a method that takes the customer's name:]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/welcome]{meta='title="src/admin/resources/customers.rs" preview="A success notification titled Customer created with Ethan Carter underneath."'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/welcome]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/CustomerResource.php#resources/creating-records/welcome]{meta='title="app/Admin/CustomerResource.php"'}

To skip the notification, return :rust[`None`]:go[`nil, nil`]:php[`null`]. To show the message above, return it from :rust[`created_notification`]:go[`CreatedNotificationFunc`]:php[`createdNotification`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/notification]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/notification]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/CustomerResource.php#resources/creating-records/notification]{meta='title="app/Admin/CustomerResource.php"'}

If you need to change the values before the insert, use a [lifecycle hook](lifecycle-hooks.md). The notification receives the saved record.

## Available methods

These methods control the Create page and what happens when the form succeeds.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Permission | `create` | `Create` | `create` | Decide who may add a record. |
| Fields | `form` | `Form` | `form` | Define the shared Create and Edit form. |
| Width | `max_width` | `MaxWidth` | `maxWidth` | Set the width of the form. |
| Buttons | `without_sticky_form_actions` | `WithoutStickyFormActions` | | Keep the buttons at the end of the form. |
| Header | `create_header_actions` | `CreateHeaderActions` | `createHeaderActions` | Offer actions above the form. |
| Link | `add_resource_url`, `ResourceUrlAction::new`, `url_with` | `NewResourceURLAction`, `URLFunc` | `UrlAction::make`, `url` | Build a link without a record. |
| Repeat entry | `without_create_another` | `WithoutCreateAnother` | | Remove the second Create button. |
| Destination | `create_page_redirect`, `resource_create_page_redirect` | `CreatePageRedirectFunc`, `ResourceCreatePageRedirect` | `createPageRedirect`, `resourceCreatePageRedirect` | Choose a page for this resource or the whole panel. |
| Confirmation | `created_notification` | `CreatedNotificationFunc` | `createdNotification` | Change or omit the success notification. |
