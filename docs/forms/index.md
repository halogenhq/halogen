---
title: Introduction
description: Build a resource form and follow a field from the moment the form opens until the record is saved.
type: explanation
related:
  - forms/fields
  - forms/validation
  - forms/conditional-fields
  - forms/layout
---

## Defining a form

A resource uses the same form to create a record and to edit it. For example, the shop asks for a customer's name, email address, phone number and country.

:::rust
You may define these fields in your resource's `form` method. Pass each field the column it writes, then give `components` the fields in the order you want them to appear:
:::

:::go
Your resource's `Form` callback receives a model called a probe. Halogen uses pointers to its fields to find the columns when the panel starts.

Pass each input a pointer to the field it edits. Give `form.New` the inputs in the order you want them to appear. The `panels` variable comes from your `panel.go`:
:::

::include[../../rust/examples/shop/docs/forms/src/index/mod.rs#forms/index/2]{meta='title="src/admin/resources/customers.rs" preview="A customer form showing Ethan Carter’s details, with an asterisk beside Name, Email and Country."'}

::include[../../go/examples/shop/docs/forms/index/admin/customers.go#forms/index/2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/index.php#forms/index/2]{meta='title="app/Admin/CustomerResource.php"'}

Your team may leave the phone number blank. If another customer already uses the email address, Halogen shows an error under Email.

## How a form gets its values [#form-state]

When someone creates a record, the form starts with the [defaults you give its fields](fields.md#setting-a-default). On the edit page, Halogen fills the fields from the record instead.

You may change a value as Halogen fills the form using :rust[`after_state_hydrated`]:go[`AfterStateHydrated`]:php[`formatStateUsing`]. For example, the shop shows a product code stored as `aud-1001` in capitals:

::include[../../rust/examples/shop/docs/forms/src/index/form_state.rs#forms/index/form-state-1]{meta='title="src/admin/resources/products.rs" preview="A SKU input displaying AUD-1001 in capitals."'}

::include[../../go/examples/shop/docs/forms/index/form-state/admin/products.go#forms/index/form-state-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/index/form-state-1]{meta='title="app/Admin/ProductResource.php"'}

Opening the form leaves the stored code alone. When your team saves the form, it submits the code in capitals.

:::rust
This method receives the value in its column's type. If you also [format the value for display](conditional-fields.md), Halogen does that afterwards.
:::

:::go
This method receives the value in its column's type. If you also [format the value for display](conditional-fields.md), Halogen does that afterwards.
:::

## Responding to changes

Suppose your team marks an order as shipped. You may show the shipping date and require it as soon as they change the status. A [condition](conditional-fields.md) on the field tells the browser when to show it. The server checks the same condition again, so it refuses a shipped order without a date.

If the answer depends on a database query, use a [live field](conditional-fields.md) to ask the server when the value changes. Or let your team decide when to run the query with a [form action](form-actions.md).

## Locking the whole form

Once an order is delivered or cancelled, you may want to keep it as it is. :rust[Pass a [condition](conditional-fields.md) to the form's `disabled_when` method:]:go[Pass a [condition](conditional-fields.md) to the form's `DisabledWhen` method:]:php[Return a reason from the `formLocked` method of your resource, or `null` to leave the form open:]

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Locked/OrderResource.php#forms/expressions/9]{meta='title="app/Admin/OrderResource.php"'}

The edit page checks the saved order. :rust[If the condition holds,]:go[If the condition holds,]:php[If there is a reason, Halogen shows it above the form, and] your team may read every field but can't save the form. The create page is never locked.

## Saving the form

When your team submits the form, Halogen checks which fields they may change. It cleans the text and converts displayed values before it [validates the fields](validation.md). For example, you may check that a product code is unique after removing spaces around it.

If the form passes validation, you may [change a value before saving it](conditional-fields.md). If you display a price in dollars and store cents, remember to convert it in both directions.

For changes involving several fields, use [resource hooks](../resources/lifecycle-hooks.md). :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]:php[`mutateBeforeFill`] prepares the values for editing. Use :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] before creating a record and :rust[`mutate_before_save`]:go[`MutateBeforeSave`]:php[`mutateBeforeSave`] before updating one.

You may also ask whether to email the customer a confirmation. An [extra input](fields.md#extra-inputs) lets a hook read that choice without adding a column to the order. An [action modal](../actions/modals.md) may collect its own input too.

## Choosing fields

The value you want to save helps you choose a field:

- For a name, price or quantity, use a [text input](text-input.md). For a phone number, use a [phone input](phone-input.md). For notes, use a [textarea](textarea.md).
- For one or more choices, use a [select](select.md), a [relationship select](relationship-select.md) or a [checkbox list](checkbox-list.md). A [checkbox](checkbox.md) is enough for yes or no.
- For a delivery date, use a [date and time picker](date-time-picker.md). You may also offer a date range, a [slider](slider.md), a [color picker](color-picker.md) or an [icon picker](icon-picker.md).
- For longer content, you may [upload files](file-upload.md), [format text](rich-editor.md) or edit code.
- For a collection, use [tags](tags-input.md), key-value pairs, a [repeater](repeater.md) or a builder with several kinds of blocks.

## Arranging the form

You may arrange fields in [columns and groups](layout.md). For a longer form, use [sections, tabs or steps](sections.md). If your team needs to leave a form unfinished, see [drafts and autosave](drafts-and-autosave.md).

The [fields page](fields.md) covers labels, help and other methods fields share. You may also [translate a field](translatable-fields.md), [control who may edit it](../users/authorization.md) and [test both allowed and refused changes](../testing/resources.md).
