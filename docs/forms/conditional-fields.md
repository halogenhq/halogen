---
title: Conditional Fields
description: Show, require or change a field as your team fills in another one.
---

## Introduction

Some fields only matter once another one has a certain value. You may show a field depending on the rest of the form using :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/1]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above the Shipped at picker, which holds November 15, 2026."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/resource.go#forms/expressions/1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/ConditionalFields/OrderResource.php#forms/expressions/1]{meta='title="app/Admin/OrderResource.php"'}

The picker appears as soon as someone selects "Shipped" or "Delivered", without a request to the server. When the form is saved, the server checks the same condition again. A hidden field isn't saved, so an edit keeps the value the record already has.

There are three tools on this page:

- A [condition](#writing-a-condition) looks at the values already in the form.
- A [live field](#live-fields) asks your server for something the browser doesn't know.
- A [function on the value](#transforming-values) changes it before or after the form.

## Writing a condition

A condition starts with :rust[`field` and a column of your model]:go[`form.Field` and a pointer to a field of the probe]:php[`field` and a column of your model. Import the function with `use function Halogen\Form\field`]. You then call a method that tests its value.

### Matching a value

The :rust[`eq`]:go[`Eq`]:php[`eq`] method matches one value. The :rust[`is_in`]:go[`IsIn`]:php[`isIn`] method matches any value of a list, as in the first example.

If the field itself holds several values, such as a select with several choices, :rust[`is_in`]:go[`IsIn`]:php[`isIn`] holds as soon as one of them is in your list. The :rust[`eq`]:go[`Eq`]:php[`eq`] method compares the whole list, in the same order.

For a toggle or a checkbox, use :rust[`is_true`]:go[`IsTrue`]:php[`isTrue`].

### Checking if a field is filled

You may check that a field has a value using :rust[`filled`]:go[`Filled`]:php[`filled`]. For example, a sale only needs an end date once it has a price:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/filled]{meta='title="src/admin/resources/products.rs" preview="A Sale price of 199.00 above a Sale ends at picker holding December 1, 2026."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/filled]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/filled]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`blank`]:go[`Blank`]:php[`blank`] method checks the opposite. Spaces alone count as blank, and so does an empty list. A zero counts as filled, and so does a switch that is off.

### Comparing numbers and dates

You may compare a field with a value or with another field. The methods are :rust[`gt`, `gte`, `lt` and `lte`, and each one takes either of them]:go[`GT`, `GTE`, `LT` and `LTE` for a value, and `GTField`, `GTEField`, `LTField` and `LTEField` for another field]:php[`gt`, `gte`, `lt` and `lte`, and each one takes either of them]. :rust[In this example, the form warns about a sale price that isn't lower than the price:]:go[In this example, the form warns about a sale price that isn't lower than the price:]:php[For example, `field($product->sale_price)->lt(field($product->price))` holds while the sale price is lower than the price.]

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/compare-fields]{meta='title="src/admin/resources/products.rs" preview="A Price of 249.00 and a Sale price of 259.00 above a warning that the sale price isn’t lower than the price."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/compare-fields]{meta='title="admin/products.go"'}

If either value is missing, the comparison doesn't hold.:rust[ This is why an empty sale price shows no warning.]:go[ This is why an empty sale price shows no warning.]

### Checking text

You may check how a text begins using :rust[`starts_with`]:go[`StartsWith`]:php[`startsWith`]. Here only audio products, whose codes start with `AUD-`, have :rust[a manual]:go[a manual]:php[specifications]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/text]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/text]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/text]{meta='title="app/Admin/ProductResource.php"'}

To find the text anywhere in the value, use :rust[`contains`]:go[`Contains`]:php[`contains`]. Both methods tell capitals from small letters.

### Counting the items of a list

To check whether a list has more than one item, use :rust[`count_gt(1)`:]:go[`CountGt(1)`:]:php[`countGt(1)`, as in `field($customer->newsletters)->countGt(1)`.]

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/count-gt]{meta='title="src/admin/resources/customers.rs" preview="New arrivals and Offers checked, above a note that this customer gets several emails a week."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/customers.go#forms/expressions/count-gt]{meta='title="admin/customers.go"'}

### Combining conditions

Use :rust[`and`]:go[`And`]:php[`and`] when two conditions must both hold. In this example, the home page only features active products that are in stock:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/2]{meta='title="src/admin/resources/products.rs" preview="An Active status and a Stock of 25 above the Featured switch, which is on."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/2]{meta='title="app/Admin/ProductResource.php"'}

Use :rust[`or`]:go[`Or`]:php[`or`] when one of them is enough, and :rust[`not`]:go[`Not`]:php[`not`] to turn a condition around. Here the form asks for notes on a parcel that leaves the country, and on every gift:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/or-not]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/or-not]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/or-not]{meta='title="app/Admin/OrderResource.php"'}

:::rust
You may also write `!` before a condition instead of calling `not`.
:::

### Reading the form around an item

In the items of a [repeater](repeater.md) or a [builder](builder.md), a condition reads the fields of the same item. To read a field of the form around the item, :rust[start the condition with `outer_field` instead of `field`]:go[pass `form.Field` a pointer from the function of that form]:php[start the condition with `outerField` instead of `field`]. In this example, a customer in the United States needs a postal code in each address:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/outer-field]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/customers.go#forms/expressions/outer-field]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/outer-field]{meta='title="app/Admin/CustomerResource.php"'}

When someone changes the country, every address follows. A field of a [related record](sections.md#edit-one-related-record) may read the form around it in the same way.

:::rust
If the item is inside another item, `outer_field` reads the form of the outer item. Call `outer` on it for each form further out, as in `outer_field(Customer::country).outer()`.
:::

:::go
If the item is inside another item, use the pointer of any form around it. Halogen finds the form that the pointer belongs to.
:::

:::php
Import the function with `use function Halogen\Form\outerField`. If the item is inside another item, `outerField` reads the form of the outer item. Call `outer` on it for each form further out, as in `outerField($customer->country)->outer()`.
:::

The form around must have the field, or the panel doesn't start. The same happens if the condition reads the list that holds the item.

## Showing or hiding a field

The :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`] method shows a field while its condition holds. The :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`] method hides it instead. In this example, the end of the sale is hidden until the sale has a price:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/hidden-when]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/hidden-when]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/hidden-when]{meta='title="app/Admin/ProductResource.php"'}

If you call one of these methods twice on a field, the last call replaces the first. To check several things, [combine the conditions](#combining-conditions) in one call.

:::warning
A condition can't show, hide or disable the field it reads. Two fields can't depend on each other either. In both cases, the panel doesn't start.
:::

### Showing several fields together

You don't need to repeat a condition on each field. Put the fields in a [group](layout.md#grouping-fields) and give the group the condition. A [callout](layout.md#showing-a-callout) and the other layouts take conditions too:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/5]{meta='title="src/admin/resources/products.rs" preview="An Active product with a Stock of 4 and Featured on, above a Running low warning."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/5]{meta='title="app/Admin/ProductResource.php"'}

While the group is hidden, its fields are neither validated nor saved, except those that [keep their value](#keeping-the-value-of-a-hidden-field).

### Combining a page and a condition

You may limit a field to certain pages and give it a condition as well. The field then appears only if both allow it. In this example, the shipping date never appears on the create page:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/7]{meta='title="app/Admin/OrderResource.php"'}

For :rust[`hidden_on` and `visible_on`]:go[`HiddenOn` and `VisibleOn`]:php[`hiddenOn` and `visibleOn`], see the [fields page](fields.md#showing-a-field-on-particular-pages).

### Keeping the value of a hidden field

By default, a hidden field isn't saved, and other conditions read it as empty. The same is true of a disabled field. To validate and save a hidden field anyway, use :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`]:php[`dehydratedWhenHidden`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/6]{meta='title="app/Admin/ProductResource.php"'}

This only applies to a field that a condition hides. If the page or a policy hides the field, or if it's disabled, its value still isn't saved.

## Requiring or disabling a field

You may require a value while a condition holds using :rust[`required_when`]:go[`RequiredWhen`]:php[`requiredWhen`]. In this example, your team must say why an order was cancelled:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/3]{meta='title="src/admin/resources/orders.rs" preview="A Cancelled status above a required Notes textarea saying the customer ordered it twice."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/3]{meta='title="app/Admin/OrderResource.php"'}

If the condition only compares one field with one value, :rust[`required_if`]:go[`RequiredIf`]:php[`requiredIf`] is shorter. You may read about it and similar rules on the [validation](validation.md#validation-rules) page.

If you use both on one field, call :rust[`required_when`]:go[`RequiredWhen`]:php[`requiredWhen`] first. It replaces the conditions set before it, while the shorter methods add to them.

To keep a value as it is, use :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`]. Here the shipping method can't change once the parcel has left:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/disabled-when]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/disabled-when]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/disabled-when]{meta='title="app/Admin/OrderResource.php"'}

The server ignores a value sent for a disabled field, so the record keeps its own. On the create page, the column uses its default. If the column needs a value and has no default, set it in a [hook](../resources/lifecycle-hooks.md).

A condition follows the values in the form, so someone who may change the status can open the field again. To keep a field from some users, [decide who may change it](fields.md#deciding-who-may-see-or-change-a-field) instead.

To disable several fields together, [lock their section or group](layout.md#locking-a-layout) instead of repeating the condition.

### Locking the whole form

You may also call :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`] on the form. In this example, nobody can edit an order that was delivered or cancelled:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Locked/OrderResource.php#forms/expressions/9]{meta='title="app/Admin/OrderResource.php"'}

This condition reads the saved record, not what someone types, and only on the edit page. While it holds, the page has no Save button and the server refuses an update. To tell your team why, [lock the form from the resource](../resources/editing-records.md#locking-the-form) instead.

## Options that depend on another field [#dependent-options]

A [select](select.md#options-that-depend-on-another-field), a [radio](radio.md#options-that-depend-on-another-field), a [checkbox list](checkbox-list.md#options-that-depend-on-another-field) and [toggle buttons](toggle-buttons.md#options-that-depend-on-another-field) may load their options from the value of another field, using :rust[`options_with`]:go[`OptionsFunc`]:php[`optionsUsing`]. If the options are records, your function may query them. This one returns the categories under another category:

::include[../../rust/examples/shop/docs/forms/src/expressions/dependent_options.rs#forms/expressions/dependent-options-2]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/dependent-options/admin/categories.go#forms/expressions/dependent-options-2]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Subcategories.php#forms/expressions/dependent-options-2]{meta='title="app/Admin/CategoryResource.php"'}

When the other field changes, Halogen loads the options again and clears a choice that isn't among them. While the other field is empty, your function isn't called and there are no options. When the form is saved, the server checks the choice again.

In an item of a repeater, the options may depend on a field of the [form around it](select.md#depending-on-the-form-around-an-item).

You may depend on several fields. :rust[Pass a tuple of up to four columns, and your function receives a tuple of their values.]:go[Pass them after the function, which receives their values as strings in the same order.]:php[Pass their columns after the function, which receives their values as strings in the same order.]

## Asking the server for a value [#live-fields]

A condition can't look something up in your database. For that, pass a function to :rust[`after_state_updated`]:go[`AfterStateUpdated`]:php[`afterStateUpdated`]. It runs on the server each time someone changes the field. In this example, choosing a customer fills in the country they live in:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-1]{meta='title="src/admin/resources/orders.rs" preview="Ethan Carter chosen as the Customer, with United States filled in below as the Shipping country."'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/orders.go#forms/expressions/live-fields-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/live-fields-1]{meta='title="app/Admin/OrderResource.php"'}

Your function receives the form as it is on the screen. Read a field with :rust[`get`]:go[`Get`]:php[`get`] and change one with :rust[`set`]:go[`Set`]:php[`set`]. Nothing is saved until someone submits the form, and they may still change what you filled in.

A function only runs when someone changes its own field. If your code sets a field that has a function too, that function doesn't run.

Your function can only read the fields that the user may see, and only change those they may edit. It may also fill in a :rust[`read_only`]:go[`ReadOnly`]:php[`readOnly`] field, which shows the value and isn't saved. If someone changes the field again before the answer arrives, Halogen ignores the first answer.

### Choosing when the request is sent

By default, the form sends a request at each change. For a text input, this means one for every character. You may wait until someone stops typing using :rust[`live_debounced`]:go[`LiveDebounced`]:php[`liveDebounced`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-2]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_number.go#forms/expressions/live-fields-2]{meta='title="admin/order_number.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/live-fields-2]{meta='title="app/Admin/OrderResource.php"'}

To send the request when they leave the field, use :rust[`live_on_blur`]:go[`LiveOnBlur`]:php[`liveOnBlur`], as in the next example.

### Changing how a field appears

Your function may also change other fields on the page. In this example, a parcel that leaves the country has fewer options:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-state]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/shipping.go#forms/expressions/live-state]{meta='title="admin/shipping.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/live-state]{meta='title="app/Admin/OrderResource.php"'}

There are four methods for this:

- :rust[`set_options`]:go[`SetOptions`]:php[`setOptions`] replaces the options that a select shows.:go[ Pass each one as a `schema.SelectOption`.]:php[ Pass each label by its value.]
- :rust[`set_hidden`]:go[`SetHidden`]:php[`setHidden`] hides a field.
- :rust[`set_disabled`]:go[`SetDisabled`]:php[`setDisabled`] disables a field.
- :rust[`set_required`]:go[`SetRequired`]:php[`setRequired`] adds the asterisk.

Pass `false` to the last three to undo an earlier call. A field's own conditions still apply, so you can't show a field that :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`] hides.

If the create and edit pages should behave differently, :rust[call `operation`]:go[call `Operation`]:php[read `operation`] to find out which one is open.

:::warning
These four methods only change the page. When the form is saved, Halogen checks the field's own options, rules and conditions. To refuse a value, also give the field a condition or a [rule](validation.md).
:::

### Filling a field in a repeater

Inside a [repeater](repeater.md), your function receives the item that changed. Here each line of an order starts at the price of its product:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_items.go#forms/expressions/live-fields-3]{meta='title="admin/order_items.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/expressions/live-fields-3]{meta='title="app/Admin/OrderResource.php"'}

:::php
Use the columns of the item, as the example does, to read and set the fields of that item.
:::

### Adding up a repeater

You may give the repeater itself a function too. It runs when someone changes, adds or removes an item. Read the items with :rust[`items`]:go[`Items`]:php[`items`], and set a field of the form:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/running-total]{meta='title="src/admin/resources/orders.rs" preview="Two items, headphones for 249.00 and earbuds for 129.00, above a read-only Total of 378.00."'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/order_total.go#forms/expressions/running-total]{meta='title="admin/order_total.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/expressions/running-total]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Each item has the same `get` method as the form. It returns `None` for a field that is still empty.
:::

:::go
You receive a pointer to a `models.OrderItem` for each item. A field that is still empty holds its zero value.
:::

:::php
You receive a collection of `OrderItem` models, which aren't saved. An attribute that is still empty is `null`.
:::

If a field of the item has a function of its own, that one runs first. The total then counts the price that it filled in.

The total isn't saved with the form, since the field is read-only. Add up the stored items in the :rust[`after_create` and `after_save`]:go[`AfterCreate` and `AfterSave`]:php[`afterCreate` and `afterSave`] [hooks](../resources/lifecycle-hooks.md) and save it there. If the column can't be empty, set it to zero in :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`].

:rust[The `items` method takes the relationship of the repeater, or the column if the items are [saved as JSON](repeater.md).]:go[The `Items` method takes the relationship of the repeater. If the items are [saved as JSON](repeater.md), pass the list inside the column, as in `&c.Addresses.V`.]:php[The `items` method reads the items of a [related-records repeater](repeater.md#editing-related-records). For a list in a JSON column, use `get` with the column.]

### Filling the items of a repeater

A function may also change the items, :rust[using `items_mut`]:go[using the same `Items` method]:php[using `eachItem` with the relationship, or `eachItemIn` with the column and the class of its items]. It works in a function of the repeater and in one of any other field of the form. In this example, the country of a customer fills the addresses that don't have one yet:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/fill-items]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/addresses.go#forms/expressions/fill-items]{meta='title="admin/addresses.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/expressions/fill-items]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
Each item has the methods of the form, such as `get`, `set` and `set_disabled`. They take the columns of the item.
:::

:::go
Pass a pointer into the item to any method of the state, such as `Set` or `SetDisabled`. A plain `address.Country = country` changes nothing on the page.
:::

:::php
Your closure runs once for each item. It receives the item, which has the methods of the form, and the item's columns.
:::

Only the fields that you set change. Everything else that your team typed stays as it is, even in the same item. If the user can't see or change a field of the items, setting it has no effect.

Setting a field of an item runs neither the function of that field nor the one of the repeater. To replace the whole list of a JSON column, use :rust[`set`]:go[`Set`]:php[`set`] with the column.

### Adding and removing the items of a repeater

Sometimes a choice decides which items belong in the list. In this example, choosing a customer starts the order at the products of their last one. The blank lines go first, and an order that has a product already stays as it is:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/add-items]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/last_order.go#forms/expressions/add-items]{meta='title="admin/last_order.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/expressions/add-items]{meta='title="app/Admin/OrderResource.php"'}

:::rust
The `add` method puts an item at the end of the list and returns it. It returns `None` if the list already has its `max_items`. To remove items, pass `retain` a function that returns `true` for the ones to keep.
:::

:::go
The `AddItem` method puts an item at the end of the list and returns a pointer to it. Its second result is `false` if the list already has its `MaxItems`. To remove an item, pass its pointer to `RemoveItem`.
:::

:::php
The `addItem` method puts an item at the end of the list and passes it to your closure. It returns `false` if the list already has its `maxItems`. To remove items, pass `removeItems` a closure that returns `true` for the ones to drop. For a list in a JSON column, use `addItemIn` and `removeItemsIn`, which also take the class of the items.
:::

An item that you add starts at the defaults of its fields, like one that the user adds. That is why each line here has a quantity of 1. The items that stay keep what your team typed in them and any file that is still uploading. The cursor stays where it was, and a screen reader says how many items came and went.

If someone edits the list before the answer arrives, Halogen leaves their list as it is. Nothing is saved until they submit the form. The save then checks the :rust[`min_items`]:go[`MinItems`]:php[`minItems`] of the repeater and whether the user may create and delete the related records.

You can add and remove items even if the repeater uses :rust[`without_adding` or `without_deleting`]:go[`WithoutAdding` or `WithoutDeleting`]:php[`withoutAdding` or `withoutDeleting`], which only remove the buttons. A repeater that the user can't change keeps its items.

### Filling a field in an action

Live fields also work in the form of an [action](../actions/modals.md). In this example, choosing UPS starts the tracking number with `1Z`:

::include[../../rust/examples/shop/docs/forms/src/expressions/live_fields.rs#forms/expressions/live-fields-4]{meta='title="src/admin/actions/ship_with_carrier.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/admin/ship_with_carrier.go#forms/expressions/live-fields-4]{meta='title="admin/ship_with_carrier.go"'}

::include[../../php/examples/shop/docs/app/Forms/ShipInput.php#forms/expressions/live-fields-4]{meta='title="app/Admin/Actions/ShipInput.php"'}

::include[../../php/examples/shop/docs/app/Forms/ShipWithCarrier.php#forms/expressions/live-fields-4]{meta='title="app/Admin/Actions/ShipWithCarrier.php"'}

### Testing a live field

You may test the function without a browser. Set a value and check what the form fills in:

::include[../../rust/examples/shop/docs/forms/tests/samples/expressions.rs#forms/expressions/live-fields-5]{meta='title="tests/orders.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/live-fields/tests/orders_test.go#forms/expressions/live-fields-5]{meta='title="tests/orders_test.go"'}

::include[../../php/examples/shop/tests/OrderFormTest.php#forms/expressions/live-fields-5]{meta='title="tests/Feature/OrderFormTest.php"'}

## Changing a value before or after the form [#transforming-values]

Sometimes the column should hold something else than what someone typed. For example, you may save an email address in lowercase or a weight in grams.

A few common changes have a method of their own. Halogen [trims text](text-input.md#cleaning-text-before-validation) by default, and a text input may also remove characters or [follow another field](text-input.md#filling-one-field-from-another). For anything else, use one of these methods.

### Before validation

Use :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]:php[`dehydrateStateUsing`] when the rules should check the changed value. This example puts the email address in lowercase before it checks whether another customer uses it:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/transforming-values-4]{meta='title="app/Admin/CustomerResource.php"'}

The value isn't validated yet when your function receives it as :rust[JSON]:go[`any`]:php[`mixed`], so return anything you don't recognize as it is.:go[ This method isn't available on a field that holds a list or a relationship.]

### After validation

Use :rust[`mutate_dehydrated_state_with`]:go[`MutateDehydratedStateFunc`]:php[`mutateDehydratedStateUsing`] to change a valid value just before it's saved.:rust[ Your function receives the type of the column.]:go[ Your function receives the type of the column.] Here a name keeps one space between its words:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-5]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/customers.go#forms/expressions/transforming-values-5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/transforming-values-5]{meta='title="app/Admin/CustomerResource.php"'}

### When the form opens

Use :rust[`after_state_hydrated`]:go[`AfterStateHydrated`]:php[`formatStateUsing`] to change the saved value before the page shows it. :rust[Your function also receives the type of the column. It runs on the default of a create form too:]:go[Your function also receives the type of the column. It runs on the default of a create form too:]:php[Your function receives the value as the form holds it, such as the text of a date:]

::include[../../rust/examples/shop/docs/forms/src/index/form_state.rs#forms/index/form-state-1]{meta='title="src/admin/resources/products.rs" preview="A SKU input displaying AUD-1001 in capitals."'}

::include[../../go/examples/shop/docs/forms/index/form-state/admin/products.go#forms/index/form-state-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/index/form-state-1]{meta='title="app/Admin/ProductResource.php"'}

:::rust
This function and the one of `mutate_dehydrated_state_with` must take and return the type of the column, or the panel doesn't start.
:::

:::go
This function and the one of `MutateDehydratedStateFunc` must take and return the type of the column, or the panel doesn't start.
:::

### Showing another unit

If the form shows a value in another unit, convert it both ways. The :rust[`format_state_with`]:go[`FormatStateFunc`]:php[`formatStateUsing`] method converts the saved value for the page, and :rust[`dehydrate_state_with`]:go[`DehydrateStateFunc`]:php[`dehydrateStateUsing`] converts it back. This form shows kilograms and saves grams:

::include[../../rust/examples/shop/docs/forms/src/expressions/transforming_values.rs#forms/expressions/transforming-values-7]{meta='title="src/admin/resources/parcels.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/transforming-values/admin/parcel.go#forms/expressions/transforming-values-7]{meta='title="admin/parcel.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/transforming-values-7]{meta='title="app/Admin/ParcelResource.php"'}

:rust[If a field also uses `after_state_hydrated`, that function runs first. ]:go[If a field also uses `AfterStateHydrated`, that function runs first. ]You may call each of these methods more than once, and the functions run in order.

## Available methods

These methods build a condition:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `field` | `form.Field` | `field` | Start a condition with a field. |
| Form around an item | `outer_field`, `outer` | `form.Field` | `outerField`, `outer` | Start a condition in an item with a field of the form around it. |
| Value | `eq`, `is_in`, `is_true` | `Eq`, `IsIn`, `IsTrue` | `eq`, `isIn`, `isTrue` | Match a value, one of a list or a switch that is on. |
| Presence | `filled`, `blank` | `Filled`, `Blank` | `filled`, `blank` | Check that there is a value, or none. |
| Comparison | `gt`, `gte`, `lt`, `lte` | `GT`, `GTE`, `LT`, `LTE` | `gt`, `gte`, `lt`, `lte` | Compare with a value. |
| Two fields | The same, with `field` | `GTField`, `GTEField`, `LTField`, `LTEField` | The same, with `field` | Compare with another field. |
| Text | `starts_with`, `contains` | `StartsWith`, `Contains` | `startsWith`, `contains` | Find a text at the start or anywhere. |
| List | `count_gt` | `CountGt` | `countGt` | Check that a list has more items than a number. |
| Logic | `and`, `or`, `not` | `And`, `Or`, `Not` | `and`, `or`, `not` | Combine conditions or turn one around. |

These methods use a condition or change a value:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Visibility | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | `visibleWhen`, `hiddenWhen` | Show or hide a field or a layout. |
| Hidden value | `dehydrated_when_hidden` | `DehydratedWhenHidden` | `dehydratedWhenHidden` | Save a field that a condition hides. |
| Required | `required_when` | `RequiredWhen` | `requiredWhen` | Require a value. |
| Disabled | `disabled_when` | `DisabledWhen` | `disabledWhen` | Disable a field or the whole form. |
| Before validation | `dehydrate_state_with` | `DehydrateStateFunc` | `dehydrateStateUsing` | Change what the rules check. |
| After validation | `mutate_dehydrated_state_with` | `MutateDehydratedStateFunc` | `mutateDehydratedStateUsing` | Change what is saved. |
| On opening | `after_state_hydrated` | `AfterStateHydrated` | `formatStateUsing` | Change the saved value first. |
| Display | `format_state_with` | `FormatStateFunc` | `formatStateUsing` | Convert the saved value for the page. |

These methods belong to a live field and the form its function receives:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Function | `after_state_updated` | `AfterStateUpdated` | `afterStateUpdated` | Run on the server when the field changes. |
| Timing | `live`, `live_on_blur`, `live_debounced` | `Live`, `LiveOnBlur`, `LiveDebounced` | `liveOnBlur`, `liveDebounced` | Send at each change, on leaving or after a pause. |
| Values | `get`, `set` | `Get`, `Set` | `get`, `set` | Read or change a field. |
| Items | `items`, `items_mut` | `Items` | `items`, `eachItem`, `eachItemIn` | Read or change the items of a repeater. |
| Number of items | `add`, `retain` | `AddItem`, `RemoveItem` | `addItem`, `addItemIn`, `removeItems`, `removeItemsIn` | Add or remove items. |
| Appearance | `set_options`, `set_hidden`, `set_disabled`, `set_required` | `SetOptions`, `SetHidden`, `SetDisabled`, `SetRequired` | `setOptions`, `setHidden`, `setDisabled`, `setRequired` | Change a field on the page. |
| Page | `operation` | `Operation` | `operation` | Tell the create page from the edit page. |
