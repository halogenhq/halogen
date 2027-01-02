---
title: Fields
description: Label a field, help your team fill it in and decide when the form accepts its value.
---

## Introduction

A field lets your team edit one value. For example, the shop uses a [text input](text-input.md) for the code on a product's shelf label:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/1]{meta='title="src/admin/resources/products.rs" preview="A required SKU input holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/resource.go#forms/field-basics/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/Fields/ProductResource.php#forms/field-basics/1]{meta='title="app/Admin/ProductResource.php"'}

This page covers the methods that fields share, such as labels, help and defaults. A field only has the methods that make sense for it.

## Changing the label

By default, Halogen makes the label from the column's name, so `shipping_country` becomes "Shipping country". You may choose another label using :rust[`label`]:go[`Label`]:php[`label`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/2]{meta='title="src/admin/resources/orders.rs" preview="An input labelled Order number holding 10263."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/2]{meta='title="app/Admin/OrderResource.php"'}

If the heading of a section already names the field, you may hide the label using :rust[`hidden_label`]:go[`HiddenLabel`]:php[`hiddenLabel`]. Screen readers still announce it, so keep a label that makes sense on its own:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/3]{meta='title="src/admin/resources/products.rs" preview="A Product name section with Aria Wireless Headphones in the input and no repeated label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/3]{meta='title="app/Admin/ProductResource.php"'}

### Placing the label beside the input

By default, the label sits above the input. Use :rust[`inline_label`]:go[`InlineLabel`]:php[`inlineLabel`] to put it beside the input. On a narrow form, the label moves back above:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/4]{meta='title="src/admin/resources/customers.rs" preview="A Phone label beside an input holding +1 415 555 0142."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/4]{meta='title="app/Admin/CustomerResource.php"'}

## Helping your team fill in a field

You may show an example in an empty field using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/5]{meta='title="src/admin/resources/customers.rs" preview="An empty Phone input suggesting +1 555 0100."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/5]{meta='title="app/Admin/CustomerResource.php"'}

A placeholder disappears as soon as someone types. For instructions that should stay in view, use :rust[`helper_text`]:go[`HelperText`]:php[`helperText`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/6]{meta='title="src/admin/resources/products.rs" preview="A Stock input showing 25 with Reordered below 10 units underneath."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/6]{meta='title="app/Admin/ProductResource.php"'}

### Adding a hint

To show a short note at the other end of the label's row, use :rust[`hint`]:go[`Hint`]:php[`hint`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/7]{meta='title="src/admin/resources/orders.rs" preview="A Shipping country input with the hint Where the parcel goes."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/7]{meta='title="app/Admin/OrderResource.php"'}

You may add an icon to the hint using :rust[`hint_icon`]:go[`HintIcon`]:php[`hintIcon`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/8]{meta='title="src/admin/resources/orders.rs" preview="A lock beside the hint Set by the store above order number 10263."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/8]{meta='title="app/Admin/OrderResource.php"'}

To draw attention to the hint, give it a color using :rust[`hint_color`]:go[`HintColor`]:php[`hintColor`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/9]{meta='title="src/admin/resources/products.rs" preview="A Price input with the amber hint Includes tax."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/9]{meta='title="app/Admin/ProductResource.php"'}

If the icon is enough, you may leave out the text and explain the icon in a tooltip using :rust[`hint_icon_tooltip`]:go[`HintIconTooltip`]:php[`hintIconTooltip`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/10]{meta='title="src/admin/resources/orders.rs" preview="A lock opposite the Number label. Hover over it to read how the store numbers orders."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/10]{meta='title="app/Admin/OrderResource.php"'}

To put a button beside the hint, see [form actions](form-actions.md).

### Formatting help and hints

Help and hints may use Markdown. Pass :rust[`Text::markdown`]:go[`form.Markdown`]:php[`Markdown::make`] to :rust[`helper_text`]:go[`HelperText`]:php[`helperText`] or :rust[`hint`]:go[`Hint`]:php[`hint`] in place of plain text.

You may also put an icon right after the label. Pass :rust[`Slot::icon`]:go[`form.NewIconSlot`]:php[`Slot::icon`] to the :rust[`after_label`]:go[`AfterLabel`]:php[`afterLabel`] method:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/guidance]{meta='title="src/admin/resources/products.rs" preview="A store icon after SKU, a Warehouse hint and a reminder with shelf label in bold."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/fields/guidance]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/guidance]{meta='title="app/Admin/ProductResource.php"'}

For text in the same place, use :rust[`Slot::text`]:go[`form.NewTextSlot`]:php[`Slot::text`]. You may put an icon before the text using :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`], and color both using :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/11]{meta='title="src/admin/resources/products.rs" preview="A gray globe and Public after the Name label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/11]{meta='title="app/Admin/ProductResource.php"'}

### Counting characters

You may count the characters as someone types. Pass :rust[`Slot::character_count`]:go[`form.NewCharacterCountSlot`]:php[`Slot::characterCount`] to the :rust[`below_content`]:go[`BelowContent`]:php[`belowContent`] method. If the field has a maximum length, the count shows it too:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/12]{meta='title="src/admin/resources/products.rs" preview="A product code of AUD-1001 with 8 / 32 below it."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/12]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/12]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`below_content`]:go[`BelowContent`]:php[`belowContent`] method takes text and icons as well. A character count can't go after the label.

## Requiring a value

The :rust[`required`]:go[`Required`]:php[`required`] method adds an asterisk to the label, and the server refuses an empty value:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/13]{meta='title="src/admin/resources/customers.rs" preview="An asterisk beside Name above Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/13]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/13]{meta='title="app/Admin/CustomerResource.php"'}

To require the value on one page only, use :rust[`required_on`]:go[`RequiredOn`]:php[`requiredOn`]. Here your team enters the order number when creating an order, and :rust[`disabled_on`]:go[`DisabledOn`]:php[`disabledOn`] keeps it from changing on the edit page:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/14]{meta='title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 without a required mark on the edit page."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/14]{meta='title="app/Admin/OrderResource.php"'}

To require a value without showing the asterisk, use :rust[`without_required_mark`]:go[`WithoutRequiredMark`]:php[`withoutRequiredMark`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/15]{meta='title="src/admin/resources/categories.rs" preview="A required Name field holding Headphones with no asterisk."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/field-basics/15]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/15]{meta='title="app/Admin/CategoryResource.php"'}

:::rust
If the column can't be null, its number, select, radio, toggle buttons, icon or date is required without calling the method. To let your team leave it empty, make the column nullable and its field an `Option`, such as `Option<i64>`. If you give the field a [default](#setting-a-default), the asterisk isn't shown, because the form starts with a value.
:::

:::go
If the column can't be null, its number, select, radio, toggle buttons, icon or date is required without calling the method. To let your team leave it empty, make the column nullable and its field a pointer, such as `*int64`. If you give the field a [default](#setting-a-default), the asterisk isn't shown, because the form starts with a value.
:::

:::php
A select with one choice, a radio, toggle buttons and an icon picker are required without calling the method. If the column may be null, call `nullable` on the field to let your team leave it empty.

A text field that is left empty saves an empty string. If you call `nullable`, it saves `null` instead. An empty number or date always saves `null`. If its column can't be null, call `required` or give the field a [default](#setting-a-default), or the panel's test and `php artisan halogen:doctor` report it.
:::

### Checking a field before submission

By default, the server validates a field when the form is submitted. You may also check it as soon as someone changes it and moves on, using :rust[`live_validation`]:go[`LiveValidation`]:php[`liveValidation`]. This check saves nothing.

For example, you may tell your team right away that an email address is taken:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/live-validation]{meta='title="src/admin/resources/customers.rs" preview="An error below Email says the address is taken, with Phone still empty."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/fields/live-validation]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/live-validation]{meta='title="app/Admin/CustomerResource.php"'}

If the [whole panel](#setting-panel-defaults) checks fields early, you may make one field wait for the submission using :rust[`without_live_validation`]:go[`WithoutLiveValidation`]:php[`withoutLiveValidation`]. For the rules you may add and the wording of errors, see [validation](validation.md).

## Setting a default

You may start the create page with a value using :rust[`default`]:go[`Default`]:php[`default`]. In this example, each product starts as a draft:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/17]{meta='title="src/admin/resources/products.rs" preview="An open Status select with Draft chosen and Active and Archived available."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/17]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/17]{meta='title="app/Admin/ProductResource.php"'}

If the value depends on the moment or on the user, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. Here an order starts with the current date and time:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/18]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/18]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/18]{meta='title="app/Admin/OrderResource.php"'}

The function runs on the server, so it may also ask the database. Here a new category goes after the others:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/default-query]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/fields/default-query]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/default-query]{meta='title="app/Admin/CategoryResource.php"'}

:::rust
A file upload, a one-time code and a [repeater](repeater.md) don't have this method.
:::

The function runs each time a page loads the form, so keep its query fast. :rust[If it returns an error, the page shows that error.]:go[If it returns an error, the page shows that error.]:php[If it throws an exception, the page shows that error.]

The default also applies when a request creates a record without sending the field. It never changes a record that already exists.

## Showing a field on particular pages

You may hide a field on some pages using :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`]. In this example, the create page doesn't ask when the order shipped:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/19]{meta='title="app/Admin/OrderResource.php"'}

If it's shorter to list the pages that have the field, use :rust[`visible_on`]:go[`VisibleOn`]:php[`visibleOn`]. :rust[Call it once for each page.]:go[Pass all the pages in one call.]:php[Pass all the pages in one call.] Here the order number appears when creating or viewing an order:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/20]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/20]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/20]{meta='title="app/Admin/OrderResource.php"'}

A field that is hidden on a page is neither validated nor saved there. To send a value without showing an input, use a [hidden field](hidden.md).

### Depending on another field

You may hide a field while a [condition](conditional-fields.md) holds using :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`], and require it using :rust[`required_when`]:go[`RequiredWhen`]:php[`requiredWhen`]. Here the gift message appears, and is required, once someone chooses gift wrapping:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/gifts]{meta='title="src/admin/resources/orders.rs" preview="Gift wrap is on and the required Gift message reads Happy birthday, Maya!"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/fields/gifts]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/gifts]{meta='title="app/Admin/OrderResource.php"'}

The :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`] method shows a field only while its condition holds. By default, a field that a condition hides isn't saved. If you want to save it anyway, use :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`]:php[`dehydratedWhenHidden`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/6]{meta='title="app/Admin/ProductResource.php"'}

Here a change to Featured is saved even if someone then turns the product back into a draft. The method doesn't save a field that is hidden on the page, disabled or read-only.

## Preventing changes

If your team should see a value without changing it, use :rust[`disabled`]:go[`Disabled`]:php[`disabled`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/21]{meta='title="src/admin/resources/products.rs" preview="A disabled product code holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/21]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/21]{meta='title="app/Admin/ProductResource.php"'}

To disable it on one page only, use :rust[`disabled_on`]:go[`DisabledOn`]:php[`disabledOn`]. Here your team chooses the customer when taking the order, and can't change it later:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/22]{meta='title="src/admin/resources/orders.rs" preview="A disabled Customer select showing Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/22]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/22]{meta='title="app/Admin/OrderResource.php"'}

To disable it depending on the rest of the form, pass a [condition](conditional-fields.md) to :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`]. Here the shipping method can't change once the order has shipped:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/disabled-when]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/disabled-when]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/disabled-when]{meta='title="app/Admin/OrderResource.php"'}

For a value that your application calculates, such as a total, use :rust[`read_only`]:go[`ReadOnly`]:php[`readOnly`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/23]{meta='title="src/admin/resources/orders.rs" preview="A read-only Total input with a dollar sign before 378.00."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/23]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/23]{meta='title="app/Admin/OrderResource.php"'}

The server ignores a value sent for any of these fields, so an edit keeps what the record holds.

A new record still needs a value for each column that can't be empty. Set it in the :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] [hook](../resources/lifecycle-hooks.md).:rust[ Give the field a [default](#setting-a-default) too, or the panel doesn't start.]:go[ Give the field a [default](#setting-a-default) too, or the panel doesn't start.]

### Deciding who may see or change a field

You may show a field only to some users by passing an ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. If the others may read the value but not change it, use :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/access]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/prices.go#forms/fields/access]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/access]{meta='title="app/Admin/ProductResource.php"'}

Here only admins see the cost. Staff see the price but can't change it. To define an ability, see [authorization](../users/authorization.md).

## Focusing a field

You may place the cursor in a field when the page opens using :rust[`autofocus`]:go[`Autofocus`]:php[`autofocus`]. If several fields ask for it, the first one gets it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/24]{meta='title="src/admin/resources/products.rs" preview="An empty required Name input ready for typing."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/24]{meta='title="app/Admin/ProductResource.php"'}

## Arranging fields in columns

By default, a field takes a full row of the form, or one column inside a [grid](layout.md). You may choose how many columns it takes using :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/25]{meta='title="src/admin/resources/orders.rs" preview="Number and Total share a row above Notes spanning two columns."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/25]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/25]{meta='title="app/Admin/OrderResource.php"'}

To fill the row whatever the number of columns, use :rust[`column_span_full`]:go[`ColumnSpanFull`]:php[`columnSpanFull`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/26]{meta='title="src/admin/resources/orders.rs" preview="Number and Shipping country share a row above a full-width Notes textarea."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/26]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/26]{meta='title="app/Admin/OrderResource.php"'}

You may also change the span with the width of the form. Pass :rust[a responsive value to `column_span`]:go[a responsive value to `ResponsiveColumnSpan`]:php[an array of widths to `columnSpan`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-2]{meta='preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/layout/grid-and-flex-2]{meta='title="app/Admin/ProductResource.php"'}

### Choosing a starting column and order

The :rust[`column_start`]:go[`ColumnStart`]:php[`columnStart`] method places a field in a certain column, counting from one. Here the total starts in the second column, and the first one stays empty:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/27]{meta='title="src/admin/resources/orders.rs" preview="Number across a full row above Total in the second column, with the first column empty."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/27]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/27]{meta='title="app/Admin/OrderResource.php"'}

You may change the order on the screen using :rust[`column_order`]:go[`ColumnOrder`]:php[`columnOrder`]. A field with a negative number comes before the others, and one with a positive number comes after them:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/28]{meta='title="src/admin/resources/orders.rs" preview="Total appears before Number, followed by Shipping country on the next row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/28]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/28]{meta='title="app/Admin/OrderResource.php"'}

See [layouts](layout.md) for grids, groups and container sizes.

## Setting panel defaults

You may set some defaults for every form of the panel. Pass :rust[`FormDefaults::new`]:go[`halogen.NewFormDefaults`]:php[`FormDefaults::make`] to the panel's :rust[`form_defaults`]:go[`FormDefaults`]:php[`formDefaults`] method:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/31]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/panel.go#forms/field-basics/31]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Defaults/AdminPanelProvider.php#forms/field-basics/31]{meta='title="app/Providers/AdminPanelProvider.php"'}

- By default, Halogen trims the spaces around text, except in a password. The :rust[`without_trim`]:go[`WithoutTrim`]:php[`withoutTrim`] method keeps them.
- By default, time pickers show seconds. The :rust[`without_seconds`]:go[`WithoutSeconds`]:php[`withoutSeconds`] method hides them.
- By default, the server validates a form when it's submitted. The :rust[`live_validation`]:go[`LiveValidation`]:php[`liveValidation`] method also checks each field as your team leaves it.

A field's own setting wins over the panel's.

## Collecting a value without saving it [#extra-inputs]

Suppose you want to ask whether to email the customer an order confirmation. Your application needs the answer once, after it creates the order, so it doesn't need a column.

:::rust
Derive `halogen::Input` on a struct for the extra values, and declare it on the resource with `input = OrderInput`. You may then place its fields beside those of the order, and read the answers in `after_create`:
:::

:::go
Use `FormWithExtra`, whose callback receives the extra input beside the probe of the model. In `AfterCreate`, read the answer with `form.Extra[OrderInput](ctx)`:
:::

:::php
Pass the field `$order->input('send_confirmation')` in place of a column. Once the order is saved, the resource's `onInputs` method receives the answer:
:::

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/orders.go#forms/field-basics/extra-inputs-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Extra/OrderResource.php#forms/field-basics/extra-inputs-1]{meta='title="app/Admin/OrderResource.php"'}

If a request leaves out the toggle, Halogen uses its default, so this example sends the email. To send it only when someone asks, start the toggle off.

To fill in an extra field on the edit page, set its value in :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]:php[`mutateBeforeFill`]. If the answer decides something before the record is written, read it in the :rust[`before_create`]:go[`BeforeCreate`]:php[`beforeCreate`] or :rust[`before_save`]:go[`BeforeSave`]:php[`beforeSave`] [hook](../resources/lifecycle-hooks.md).

An extra input also helps when someone must type an email address twice. The :rust[`confirmed`]:go[`Confirmed`]:php[`confirmed`] rule compares a field with the one that has the same name and `_confirmation` after it. Only the first is saved on the record:

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/customers.go#forms/field-basics/extra-inputs-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/extra-inputs-2]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

For what the endings of the names mean, such as :rust[`_when` and `_with`]:go[`When` and `Func`]:php[`When` and `Using`], see [method names](../reference/method-names.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Label | `label`, `hidden_label`, `inline_label` | `Label`, `HiddenLabel`, `InlineLabel` | `label`, `hiddenLabel`, `inlineLabel` | Change, hide or move the label. |
| Guidance | `placeholder`, `helper_text` | `Placeholder`, `HelperText` | `placeholder`, `helperText` | Show an example or lasting instructions. |
| Hint | `hint`, `hint_icon`, `hint_color`, `hint_icon_tooltip` | `Hint`, `HintIcon`, `HintColor`, `HintIconTooltip` | `hint`, `hintIcon`, `hintColor`, `hintIconTooltip` | Add a note or icon beside the label. |
| Formatting | `Text::plain`, `Text::markdown` | `Markdown` | `Markdown::make` | Use plain text or Markdown. |
| Placement | `after_label`, `below_content` | `AfterLabel`, `BelowContent` | `afterLabel`, `belowContent` | Add content after the label or below the input. |
| Content | `Slot::text`, `Slot::icon`, `Slot::character_count` | `NewTextSlot`, `NewIconSlot`, `NewCharacterCountSlot` | `Slot::text`, `Slot::icon`, `Slot::characterCount` | Show text, an icon or a count. |
| Decoration | `prefix_icon`, `color` | `PrefixIcon`, `Color` | `prefixIcon`, `color` | Add an icon or color to the text. |
| Required | `required`, `required_on`, `required_when` | `Required`, `RequiredOn`, `RequiredWhen` | `required`, `requiredOn`, `requiredWhen` | Require a value always, on a page or under a condition. |
| Blank value | | | `nullable` | Let a choice stay empty, or save `null` for empty text. |
| Asterisk | `without_required_mark` | `WithoutRequiredMark` | `withoutRequiredMark` | Hide the mark and keep the rule. |
| Timing | `live_validation`, `without_live_validation` | `LiveValidation`, `WithoutLiveValidation` | `liveValidation`, `withoutLiveValidation` | Check a changed field on blur or wait for submission. |
| Initial value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Set the value on the create page. |
| Pages | `hidden_on`, `visible_on` | `HiddenOn`, `VisibleOn` | `hiddenOn`, `visibleOn` | Exclude or include particular pages. |
| Conditions | `hidden_when`, `visible_when`, `dehydrated_when_hidden` | `HiddenWhen`, `VisibleWhen`, `DehydratedWhenHidden` | `hiddenWhen`, `visibleWhen`, `dehydratedWhenHidden` | Control visibility and submission. |
| Disabled | `disabled`, `disabled_on`, `disabled_when` | `Disabled`, `DisabledOn`, `DisabledWhen` | `disabled`, `disabledOn`, `disabledWhen` | Disable a field always, on a page or under a condition. |
| Read only | `read_only` | `ReadOnly` | `readOnly` | Display a value without accepting changes. |
| Access | `visible_for`, `editable_for` | `VisibleFor`, `EditableFor` | `visibleFor`, `editableFor` | Check an ability to see or edit the value. |
| Focus | `autofocus` | `Autofocus` | `autofocus` | Focus the field when the page opens. |
| Width | `column_span`, `column_span_full` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull` | `columnSpan`, `columnSpanFull` | Take several columns or the full row. |
| Position | `column_start`, `column_order` | `ColumnStart`, `ColumnOrder` | `columnStart`, `columnOrder` | Set a starting column or visual order. |
| Panel defaults | `form_defaults`, `FormDefaults::new` | `FormDefaults`, `NewFormDefaults` | `formDefaults`, `FormDefaults::make` | Set defaults for all forms. |
| Panel options | `without_trim`, `without_seconds`, `live_validation` | `WithoutTrim`, `WithoutSeconds`, `LiveValidation` | `withoutTrim`, `withoutSeconds`, `liveValidation` | Keep spaces, omit seconds or check fields early. |
| Extra input | `input` on the resource | `FormWithExtra`, `form.Extra` | `input` on the columns, `onInputs` | Collect a value apart from the record. |
| Confirmation | `confirmed` | `Confirmed` | `confirmed` | Check a second copy of a value. |
