---
title: Forms
description: Build a resource form and follow a field from the moment the form opens until the record is saved.
---

## Defining a form

Your resource has one form, which creates records and edits them. In this example, the shop asks for a customer's name, email address, phone number and country.

:::rust
Define the fields in your resource's `form` method. Pass each field the column it writes, then give `components` the fields in the order they should appear:
:::

:::go
Define the fields in a function and pass its name to your resource's `Form` method. The function receives a probe, an empty model whose fields you point to. Pass each field a pointer to the model field it writes, then give `form.New` the fields in the order they should appear. The `panels` variable comes from your `panel.go`:
:::

::include[../../rust/examples/shop/docs/forms/src/index/mod.rs#forms/index/2]{meta='title="src/admin/resources/customers.rs" preview="A customer form showing Ethan Carter’s details, with an asterisk beside Name, Email and Country."'}

::include[../../go/examples/shop/docs/forms/index/admin/customers.go#forms/index/2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Forms/Index/CustomerResource.php#forms/index/2]{meta='title="app/Admin/CustomerResource.php"'}

The phone number may stay blank, since its field isn't required. If another customer already uses the email address, an error appears under Email and nothing is saved.

## How a form gets its values [#form-state]

The create page starts with the [defaults you give its fields](fields.md#setting-a-default). The edit page starts with the values of the record.

:::rust
A column that your model marks `#[serde(skip)]` never reaches the browser, so its field starts empty. Like a [password](text-input.md#asking-for-a-password), it keeps the saved value unless someone fills it in.

Leave a toggle or a slider on such a column out of the form, since the user can't see its value or turn it off. To show the value after all, set it in the [`mutate_before_fill`](../resources/lifecycle-hooks.md) hook.
:::

:::go
A column that your model tags `json:"-"` never reaches the browser. Only a [password](text-input.md#asking-for-a-password) may write one, and the panel doesn't start if another field does.
:::

:::php
A column that your model lists in `$hidden` never reaches the browser, so its field starts empty. Like a [password](text-input.md#asking-for-a-password), it keeps the saved value unless someone fills it in.

Leave a toggle or a slider on such a column out of the form, since the user can't see its value or turn it off. To show the value after all, set it in the [`mutateBeforeFill`](../resources/lifecycle-hooks.md) hook.
:::

You may change a value before the form shows it using :rust[`after_state_hydrated`]:go[`AfterStateHydrated`]:php[`formatStateUsing`]. For example, the shop shows a product code stored as `aud-1001` in capitals:

::include[../../rust/examples/shop/docs/forms/src/index/form_state.rs#forms/index/form-state-1]{meta='title="src/admin/resources/products.rs" preview="A SKU input displaying AUD-1001 in capitals."'}

::include[../../go/examples/shop/docs/forms/index/form-state/admin/products.go#forms/index/form-state-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/index/form-state-1]{meta='title="app/Admin/ProductResource.php"'}

Opening the form doesn't change the record. If someone then saves the form, the code is saved in capitals.

:::rust
Your function receives the value in its column's type. To show a value in another unit or notation, see [changing a value](conditional-fields.md#transforming-values).
:::

:::go
Your function receives the value in its column's type. To show a value in another unit or notation, see [changing a value](conditional-fields.md#transforming-values).
:::

## Responding to changes

Suppose an order needs its shipping date only once it's marked as shipped. You may give the field a [condition](conditional-fields.md), and the browser shows the field as soon as the status changes. The server checks the same condition again when someone saves the form.

If the answer is in your database, use a [live field](conditional-fields.md#live-fields), which asks the server each time the value changes. Or, let your team ask for it with a button using a [form action](form-actions.md).

## Locking the whole form

Once an order is delivered or cancelled, you may want to keep it as it is. Pass a [condition](conditional-fields.md) to the :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`] method of the form:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Locked/OrderResource.php#forms/expressions/9]{meta='title="app/Admin/OrderResource.php"'}

The condition reads the saved order. While it holds, your team may read the edit page but can't save it. The create page is never locked.

## Saving the form

When someone submits the form, Halogen leaves out the fields they may not change. It then trims the text, runs the functions you set to convert values, and [validates](validation.md) the result. This is why a rule such as `unique` checks a product code without the spaces around it.

You may also [change a value](conditional-fields.md#transforming-values) after it's validated, just before it's saved. You don't need this for an amount stored in cents: a [money input](text-input.md#saving-amounts-in-cents) converts it for you.

To change several fields together, use the [hooks](../resources/lifecycle-hooks.md) of the resource:

- :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]:php[`mutateBeforeFill`] runs before the edit page shows the values.
- :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] runs before a record is created.
- :rust[`mutate_before_save`]:go[`MutateBeforeSave`]:php[`mutateBeforeSave`] runs before a record is updated.

Sometimes a form asks for something that isn't part of the record, such as whether to email the customer a confirmation. An [extra input](fields.md#extra-inputs) passes the answer to a hook, so you don't need a column for it.

## Choosing fields

Start from the value you want to save:

- For a name, a price or a quantity, use a [text input](text-input.md). For a phone number, use a [phone input](phone-input.md), and for notes, a [textarea](textarea.md).
- For one or more choices, use a [select](select.md), a [radio](radio.md), [toggle buttons](toggle-buttons.md) or a [checkbox list](checkbox-list.md). For related records, use a [relationship select](relationship-select.md).
- For yes or no, use a [checkbox](checkbox.md) or a [toggle](toggle.md).
- For a date, use a [date and time picker](date-time-picker.md) or a [date range picker](date-range-picker.md).
- For a rough number, use a [slider](slider.md). You may also offer a [color picker](color-picker.md) or an [icon picker](icon-picker.md).
- For files, use a [file upload](file-upload.md). For long content, use a [rich editor](rich-editor.md), a [Markdown editor](markdown-editor.md) or a [code editor](code-editor.md).
- For a list, use a [tags input](tags-input.md), a [key-value field](key-value.md), a [repeater](repeater.md) or a [builder](builder.md).

## Arranging the form

:::go
If your form has more than ten fields, write a function for each section. The function takes the probe and returns the section, as in `func pricing(p *models.Product) *form.Section`. The form then lists them, as in `form.New(details(p), pricing(p), sale(p))`.
:::

You may arrange fields in [columns and groups](layout.md), or split a long form into [sections, tabs or steps](sections.md). If your team may leave a form unfinished, see [drafts and autosave](drafts-and-autosave.md).

For labels, help and the other methods that fields share, see the [fields page](fields.md). You may also [translate a field](translatable-fields.md), [control who may edit it](../users/authorization.md) and [test your form](../testing/resources.md).
