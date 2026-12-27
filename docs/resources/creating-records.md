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

When someone adds a customer from the list, Halogen opens the resource's form. The policy's :rust[`create`]:go[`Create`]:php[`create`] ability decides who may do this. Halogen checks it when the page opens and again when the form is submitted.

You may choose the fields using the :rust[`form`]:go[`Form`]:php[`form`] method. A team that takes calls may only need a name, an email address and a country:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/form]{meta='title="src/admin/resources/customers.rs" preview="A Create customer page with Name, Email and Country fields, an All customers link and a single Create button beside Cancel."'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/form]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Creating/CustomerResource.php#resources/creating-records/form]{meta='title="app/Admin/CustomerResource.php"'}

If the email address is already in use, the form shows an error beside it. You may give fields a [default value](../forms/fields.md) or [fill them from a link](labels-and-urls.md#prefill).

## Arranging the form

By default, the form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). The buttons stay at the bottom of the window, in a bar that also tells the user whether they have unsaved changes.

The example above makes the form narrower using the :rust[`max_width`]:go[`MaxWidth`]:php[`maxWidth`] method. To put the buttons at the end of the form instead, :rust[use `without_sticky_form_actions` on the resource]:go[use `WithoutStickyFormActions` on the resource]:php[return `false` from the `hasStickyFormActions` method of your resource]. Both settings also apply when [editing a record](editing-records.md).

### Adding a link above the form

The Create page has no header actions by default. You may add some using the :rust[`create_header_actions`]:go[`CreateHeaderActions`]:php[`createHeaderActions`] method. In the example above, **All customers** lets the user check the list before they enter another customer.

The customer doesn't exist yet, so the link must work without a record. Create it using :rust[`ResourceUrlAction::new`]:go[`NewResourceURLAction`]:php[`UrlAction::make`] and build its address with :rust[`url_with`]:go[`URLFunc`]:php[`url`].:rust[ Pass it to `add_resource_url`.]

You may also add an [action](../actions/index.md) that runs on the resource.

## Creating several records in a row

The **Create and add another** button saves the record, clears the form and keeps the user on Create. It does this even if you choose a different page to open after saving.

If your team usually adds one record at a time, you may remove this button using the :rust[`without_create_another`]:go[`WithoutCreateAnother`]:php[`withoutCreateAnother`] method on the table. It also works in a [simple resource](listing-records.md#simple-resources).

::include[../../rust/examples/shop/docs/resources-structure/src/pages.rs#resources/pages/simple-resources-3]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/resources/pages/simple-resources/single/categories.go#resources/pages/simple-resources-3]{meta='title="admin/categories.go"'}

## Adding your own buttons

You may add a button that creates the record with some fields set, such as **Publish** beside **Create**. Pass it to the :rust[`save_buttons`]:go[`SaveButtons`]:php[`saveButtons`] method of the form, as shown in [drafts and publishing](drafts-and-publishing.md).

## Choosing where to go after creation

By default, Halogen opens the record for editing. To go somewhere else, use the :rust[`create_page_redirect`]:go[`CreatePageRedirectFunc`]:php[`createPageRedirect`] method. It receives the customer you just created. This example returns to the list:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/create-page-1]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/pages/create-page-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/CustomerResource.php#resources/pages/create-page-1]{meta='title="app/Admin/CustomerResource.php"'}

To choose a page for every resource, use the :rust[`resource_create_page_redirect`]:go[`ResourceCreatePageRedirect`]:php[`resourceCreatePageRedirect`] method on the panel. This example opens View after creation and returns to the list after an edit:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/pages/edit-page-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/resources/pages/edit-page/admin/panel.go#resources/pages/edit-page-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Pages/Redirect/AdminPanelProvider.php#resources/pages/edit-page-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

A resource's own choice wins over the panel's. If the user can't open the page you chose, Halogen tries Edit, then View, then the list.

## Changing the confirmation

After creating a record, Halogen shows a success notification. You may write your own [notification](../panels/notifications.md), such as one with the customer's name. :rust[Define this method in a separate `impl CustomerResource` block:]:go[For example, you may build the message in a function that takes the customer's name:]:php[For example, you may build the message in a method that takes the customer's name:]

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/welcome]{meta='title="src/admin/resources/customers.rs" preview="A success notification titled Customer created with Ethan Carter underneath."'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/welcome]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/CustomerResource.php#resources/creating-records/welcome]{meta='title="app/Admin/CustomerResource.php"'}

Return it from :rust[`created_notification`]:go[`CreatedNotificationFunc`]:php[`createdNotification`], which receives the saved record. To show no notification at all, return :rust[`None`]:go[`nil, nil`]:php[`null`]:

::include[../../rust/examples/shop/docs/resources/src/pages.rs#resources/creating-records/notification]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/pages/create-page/admin/customers.go#resources/creating-records/notification]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Pages/Confirmed/CustomerResource.php#resources/creating-records/notification]{meta='title="app/Admin/CustomerResource.php"'}

To change the values before they are saved, use a [lifecycle hook](lifecycle-hooks.md).

## Available methods

These methods control the Create page and what happens after it.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Permission | `create` | `Create` | `create` | Decide who may add a record. |
| Fields | `form` | `Form` | `form` | Define the shared Create and Edit form. |
| Width | `max_width` | `MaxWidth` | `maxWidth` | Set the width of the form. |
| Buttons | `without_sticky_form_actions` | `WithoutStickyFormActions` | `hasStickyFormActions` | Keep the buttons at the end of the form. |
| Header | `create_header_actions` | `CreateHeaderActions` | `createHeaderActions` | Offer actions above the form. |
| Link | `add_resource_url`, `ResourceUrlAction::new`, `url_with` | `NewResourceURLAction`, `URLFunc` | `UrlAction::make`, `url` | Build a link without a record. |
| Repeat entry | `without_create_another` | `WithoutCreateAnother` | `withoutCreateAnother` | Remove the second Create button. |
| Own buttons | `save_buttons` on a form | `SaveButtons` on a form | `saveButtons` on a form | Create the record with some fields set. |
| Destination | `create_page_redirect`, `resource_create_page_redirect` | `CreatePageRedirectFunc`, `ResourceCreatePageRedirect` | `createPageRedirect`, `resourceCreatePageRedirect` | Choose a page for this resource or the whole panel. |
| Confirmation | `created_notification` | `CreatedNotificationFunc` | `createdNotification` | Change or omit the success notification. |
