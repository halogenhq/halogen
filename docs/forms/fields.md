---
title: Fields
description: Label a field, help your team fill it in and decide when the form accepts its value.
type: reference
related:
  - forms/validation
  - forms/conditional-fields
  - forms/form-actions
  - users/authorization
  - reference/method-names
---

## Introduction

A field gives your team a way to edit one value. For example, the shop uses a [text input](text-input.md) for the code on a product's shelf label:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/1]{meta='title="src/admin/resources/products.rs" preview="A required SKU input holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/1]{meta='title="app/Admin/ProductResource.php"'}

You may use the same methods to label a [select](select.md), require a [date](date-time-picker.md) or add help to a [file upload](file-upload.md). Each field offers the methods that apply to it.

## Changing the label

By default, Halogen makes a label from the column name. For example, `shipping_country` becomes "Shipping country". You may give the field another label using :rust[`label`]:go[`Label`]:php[`label`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/2]{meta='title="src/admin/resources/orders.rs" preview="An input labelled Order number holding 10263."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/2]{meta='title="app/Admin/OrderResource.php"'}

If a section heading already tells your team what to enter, use :rust[`hidden_label`]:go[`HiddenLabel`]:php[`hiddenLabel`]. Keep a meaningful label so a screen reader can still announce it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/3]{meta='title="src/admin/resources/products.rs" preview="A Product name section with Aria Wireless Headphones in the input and no repeated label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/3]{meta='title="app/Admin/ProductResource.php"'}

### Placing the label beside the input

By default, the label appears above the input. Use :rust[`inline_label`]:go[`InlineLabel`]:php[`inlineLabel`] to put it beside the input when the container is at least `sm` wide:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/4]{meta='title="src/admin/resources/customers.rs" preview="A Phone label beside an input holding +1 415 555 0142."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/4]{meta='title="app/Admin/CustomerResource.php"'}

## Helping your team fill in a field

You may show an example in an empty field using :rust[`placeholder`]:go[`Placeholder`]:php[`placeholder`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/5]{meta='title="src/admin/resources/customers.rs" preview="An empty Phone input suggesting +1 555 0100."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/5]{meta='title="app/Admin/CustomerResource.php"'}

The placeholder disappears as soon as someone types. If the instructions should stay in view, put them below the input using :rust[`helper_text`]:go[`HelperText`]:php[`helperText`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/6]{meta='title="src/admin/resources/products.rs" preview="A Stock input showing 25 with Reordered below 10 units underneath."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/6]{meta='title="app/Admin/ProductResource.php"'}

### Adding a hint

To show a short note opposite the label, use :rust[`hint`]:go[`Hint`]:php[`hint`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/7]{meta='title="src/admin/resources/orders.rs" preview="A Shipping country input with the hint Where the parcel goes."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/7]{meta='title="app/Admin/OrderResource.php"'}

You may add an icon to the hint using :rust[`hint_icon`]:go[`HintIcon`]:php[`hintIcon`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/8]{meta='title="src/admin/resources/orders.rs" preview="A lock beside the hint Set by the store above order number 10263."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/8]{meta='title="app/Admin/OrderResource.php"'}

To draw attention to the hint, choose a color using :rust[`hint_color`]:go[`HintColor`]:php[`hintColor`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/9]{meta='title="src/admin/resources/products.rs" preview="A Price input with the amber hint Includes tax."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/9]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/9]{meta='title="app/Admin/ProductResource.php"'}

If you only need the icon, you may explain it in a tooltip using :rust[`hint_icon_tooltip`]:go[`HintIconTooltip`]:php[`hintIconTooltip`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/10]{meta='title="src/admin/resources/orders.rs" preview="A lock opposite the Number label. Hover over it to read how the store numbers orders."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/10]{meta='title="app/Admin/OrderResource.php"'}

To put a button beside the hint, see [form actions](form-actions.md).

### Formatting help and hints

You may pass Markdown to :rust[`helper_text`]:go[`HelperText`]:php[`helperText`] or :rust[`hint`]:go[`Hint`]:php[`hint`] using :rust[`Text::markdown`]:go[`form.Markdown`]:php[`Markdown::make`]. Halogen renders it on the server. :rust[For plain text, you may pass a string or use `Text::plain`.]

You may also put an icon directly after the label using :rust[`after_label`]:go[`AfterLabel`]:php[`afterLabel`] with :rust[`Slot::icon`]:go[`form.NewIconSlot`]:php[`Slot::icon`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/guidance]{meta='title="src/admin/resources/products.rs" preview="A store icon after SKU, a Warehouse hint and a reminder with shelf label in bold."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/fields/guidance]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/guidance]{meta='title="app/Admin/ProductResource.php"'}

For text in the same place, use :rust[`Slot::text`]:go[`form.NewTextSlot`]:php[`Slot::text`]. You may add an icon before it with :rust[`prefix_icon`]:go[`PrefixIcon`]:php[`prefixIcon`] and color both using :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/11]{meta='title="src/admin/resources/products.rs" preview="A gray globe and Public after the Name label."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/11]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/11]{meta='title="app/Admin/ProductResource.php"'}

### Counting characters

Use :rust[`below_content`]:go[`BelowContent`]:php[`belowContent`] with :rust[`Slot::character_count`]:go[`form.NewCharacterCountSlot`]:php[`Slot::characterCount`] to show how many characters someone has typed. If you set a maximum length, the count shows the limit too:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/12]{meta='title="src/admin/resources/products.rs" preview="A product code of AUD-1001 with 8 / 32 below it."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/12]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/12]{meta='title="app/Admin/ProductResource.php"'}

You may also place text or an icon under the input. A character count belongs below the input and can't go after the label.

## Requiring a value

Use :rust[`required`]:go[`Required`]:php[`required`] to show an asterisk beside the label and require a value on the server:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/13]{meta='title="src/admin/resources/customers.rs" preview="An asterisk beside Name above Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/field-basics/13]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/13]{meta='title="app/Admin/CustomerResource.php"'}

If you only need the value on one page, use :rust[`required_on`]:go[`RequiredOn`]:php[`requiredOn`]. Here your team enters the order number when creating the order. The :rust[`disabled_on`]:go[`DisabledOn`]:php[`disabledOn`] method keeps it from being changed on the edit page:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/14]{meta='title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 without a required mark on the edit page."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/14]{meta='title="app/Admin/OrderResource.php"'}

To keep the rule and leave out the asterisk, use :rust[`without_required_mark`]:go[`WithoutRequiredMark`]:php[`withoutRequiredMark`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/15]{meta='title="src/admin/resources/categories.rs" preview="A required Name field holding Headphones with no asterisk."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/categories.go#forms/field-basics/15]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/15]{meta='title="app/Admin/CategoryResource.php"'}

If a column can't be empty, its select, radio buttons, toggle buttons, icon or date is required without calling the method. When you give the field a [default](#setting-a-default), the asterisk isn't shown, as the form starts with a value.

### Checking a field before submission

By default, the server validates the field when your team submits the form. The :rust[`live_validation`]:go[`LiveValidation`]:php[`liveValidation`] method also checks it when someone changes the value and leaves the field. The check doesn't save anything.

For example, you may check whether an email address is taken right away. Use :rust[`without_live_validation`]:go[`WithoutLiveValidation`]:php[`withoutLiveValidation`] to wait for submission even if the panel checks other fields early:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/live-validation]{meta='title="src/admin/resources/customers.rs" preview="An error below Email says the address is taken, with Phone still empty."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/customers.go#forms/fields/live-validation]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/live-validation]{meta='title="app/Admin/CustomerResource.php"'}

See [validation](validation.md) for the rules you may apply and how to word an error.

## Setting a default

You may give a field a starting value on the create page using :rust[`default`]:go[`Default`]:php[`default`]. For example, the shop starts each product as a draft:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/17]{meta='title="src/admin/resources/products.rs" preview="An open Status select with Draft chosen and Active and Archived available."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/17]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/17]{meta='title="app/Admin/ProductResource.php"'}

If the value depends on when the form opens or who opens it, use :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. Here the order starts with the current date and time:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/18]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/18]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/18]{meta='title="app/Admin/OrderResource.php"'}

When creating a record, Halogen also uses the default if the request omits a field the user may write. A default never replaces the value on an existing record.

## Showing a field on particular pages

You may hide a field on a particular page using :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`]. For example, the shop doesn't ask when an order shipped while someone is taking it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/19]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/19]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/19]{meta='title="app/Admin/OrderResource.php"'}

If it's shorter to list the pages where the field belongs, use :rust[`visible_on`]:go[`VisibleOn`]:php[`visibleOn`]. :rust[Call it once for each page you want to include.]:go[Pass the operations together.]:php[Pass the operations together.] For example, you may show the order number when creating or viewing an order:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/20]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/20]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/20]{meta='title="app/Admin/OrderResource.php"'}

Halogen skips validation and saving for a field hidden on that page. To carry a value through the form without showing a control, use a [hidden field](hidden.md).

### Depending on another field

You may hide a field using :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`] and require it using :rust[`required_when`]:go[`RequiredWhen`]:php[`requiredWhen`]. Each method takes a [condition](conditional-fields.md). Here your team only sees the required gift message when they choose gift wrapping:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/gifts]{meta='title="src/admin/resources/orders.rs" preview="Gift wrap is on and the required Gift message reads Happy birthday, Maya!"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/fields/gifts]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/gifts]{meta='title="app/Admin/OrderResource.php"'}

To show a field only while a condition holds, use :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`]. By default, the form leaves the field out when the condition hides it. If you still want to validate and save the value, use :rust[`dehydrated_when_hidden`]:go[`DehydratedWhenHidden`]:php[`dehydratedWhenHidden`]:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/6]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/expressions/admin/products.go#forms/expressions/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/6]{meta='title="app/Admin/ProductResource.php"'}

This saves a change to Featured even if someone then switches the product back to Draft. It doesn't override a page restriction, a disabled field or a read-only field.

## Preventing changes

Use :rust[`disabled`]:go[`Disabled`]:php[`disabled`] if your team needs to see a value but can't change it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/21]{meta='title="src/admin/resources/products.rs" preview="A disabled product code holding AUD-1001."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/21]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/21]{meta='title="app/Admin/ProductResource.php"'}

You may also disable a field on just one page using :rust[`disabled_on`]:go[`DisabledOn`]:php[`disabledOn`]. This lets your team choose the customer when taking the order and keeps that choice on the edit page:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/22]{meta='title="src/admin/resources/orders.rs" preview="A disabled Customer select showing Ethan Carter."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/22]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/22]{meta='title="app/Admin/OrderResource.php"'}

If the decision depends on the form's values, use :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`]. Here the shipping method is disabled once the order has shipped or been delivered:

::include[../../rust/examples/shop/docs/forms/src/expressions/mod.rs#forms/expressions/disabled-when]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above a disabled Shipping method holding Express."'}

::include[../../go/examples/shop/docs/forms/expressions/admin/orders.go#forms/expressions/disabled-when]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/conditional-fields.php#forms/expressions/disabled-when]{meta='title="app/Admin/OrderResource.php"'}

For a value such as a total that your application calculates, you may use :rust[`read_only`]:go[`ReadOnly`]:php[`readOnly`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/23]{meta='title="src/admin/resources/orders.rs" preview="A read-only Total input with a dollar sign before 378.00."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/23]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/23]{meta='title="app/Admin/OrderResource.php"'}

Halogen neither validates nor writes a field the user can't change. An edit keeps the stored value.

When creating a record, a required column still needs a value. Set it in the :rust[`mutate_before_create`]:go[`MutateBeforeCreate`]:php[`mutateBeforeCreate`] [hook](../resources/lifecycle-hooks.md) and give the field a [default](#setting-a-default) too. Without the default, Halogen reports the column when the panel starts.

### Deciding who may see or change a field

The :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] method takes an ability that decides who may see the field and its value. Use :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`] when other users may see the value but may only read it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/fields/access]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/prices.go#forms/fields/access]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/fields/access]{meta='title="app/Admin/ProductResource.php"'}

In this example, only admins see the cost. Staff may see the price but can't change it. See [authorization](../users/authorization.md) for how to define an ability.

## Focusing a field

You may place the cursor in a field when the page opens using :rust[`autofocus`]:go[`Autofocus`]:php[`autofocus`]. If several fields ask for focus, the first one gets it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/24]{meta='title="src/admin/resources/products.rs" preview="An empty required Name input ready for typing."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/products.go#forms/field-basics/24]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/24]{meta='title="app/Admin/ProductResource.php"'}

## Arranging fields in columns

By default, a field takes the full row of the form, or one column inside a [grid](layout.md). Use :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`] to choose how many columns it takes. Here the order number and total each take one column and the notes take two:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/25]{meta='title="src/admin/resources/orders.rs" preview="Number and Total share a row above Notes spanning two columns."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/25]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/25]{meta='title="app/Admin/OrderResource.php"'}

Use :rust[`column_span_full`]:go[`ColumnSpanFull`]:php[`columnSpanFull`] to fill a row whatever the number of columns:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/26]{meta='title="src/admin/resources/orders.rs" preview="Number and Shipping country share a row above a full-width Notes textarea."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/26]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/26]{meta='title="app/Admin/OrderResource.php"'}

To change the width as the container grows, :rust[pass a responsive value]:go[pass a responsive value]:php[pass an array of widths] to :rust[`column_span`]:go[`ResponsiveColumnSpan`]:php[`columnSpan`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-2]{meta='preview="A three-column grid holding the Name input, Aria Wireless Headphones, and the SKU input, AUD-1001."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/layout/grid-and-flex-2]{meta='title="app/Admin/ProductResource.php"'}

### Choosing a starting column and order

The :rust[`column_start`]:go[`ColumnStart`]:php[`columnStart`] method counts columns from one. If the form has room for two columns, this example leaves the first one empty beside the total:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/27]{meta='title="src/admin/resources/orders.rs" preview="Number across a full row above Total in the second column, with the first column empty."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/27]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/27]{meta='title="app/Admin/OrderResource.php"'}

Use :rust[`column_order`]:go[`ColumnOrder`]:php[`columnOrder`] to change the order on screen. Negative numbers come before fields without an order and positive numbers come after them:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/28]{meta='title="src/admin/resources/orders.rs" preview="Total appears before Number, followed by Shipping country on the next row."'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/orders.go#forms/field-basics/28]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/28]{meta='title="app/Admin/OrderResource.php"'}

See [layouts](layout.md) for grids, groups and container sizes.

## Setting panel defaults

To set defaults for the whole panel, pass :rust[`FormDefaults::new`]:go[`halogen.NewFormDefaults`]:php[`FormDefaults::make`] to :rust[`form_defaults`]:go[`FormDefaults`]:php[`formDefaults`]. By default, text fields other than passwords trim surrounding whitespace, time pickers show seconds and validation waits for submission.

Use :rust[`without_trim`]:go[`WithoutTrim`]:php[`withoutTrim`] to keep the whitespace, :rust[`without_seconds`]:go[`WithoutSeconds`]:php[`withoutSeconds`] to omit seconds and :rust[`live_validation`]:go[`LiveValidation`]:php[`liveValidation`] to check fields as your team leaves them:

::include[../../rust/examples/shop/docs/forms/src/field_basics/mod.rs#forms/field-basics/31]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/admin/panel.go#forms/field-basics/31]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Defaults/AdminPanelProvider.php#forms/field-basics/31]{meta='title="app/Providers/AdminPanelProvider.php"'}

An individual field's setting takes precedence over the panel's default.

## Collecting a value without saving it [#extra-inputs]

Suppose you want to ask whether to email the customer an order confirmation. The answer tells your application what to do after creating the order. It doesn't need a column.

:::rust
Derive `halogen::Input` for the extra values and declare `input = OrderInput` on the resource. You may place the input's fields beside the order's columns and read the input in `after_create`:
:::

:::go
Use `FormWithExtra` to receive the extra input beside the model probe. In `AfterCreate`, read the submitted choice using `form.Extra[OrderInput](ctx)`:
:::

:::php
Pass the field `$order->input('send_confirmation')` in place of a column. You may put it beside the order's own fields. Once the order is saved, the resource's `onInputs` method receives the answer:
:::

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/orders.go#forms/field-basics/extra-inputs-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Hooks/Extra/OrderResource.php#forms/field-basics/extra-inputs-1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If a request leaves out the toggle, Halogen uses its default, so this example sends the email. If you'd rather send it only when someone asks, leave the default off.
:::

:::go
If a request leaves out the toggle, Halogen uses its default, so this example sends the email. If you'd rather send it only when someone asks, leave the default off.
:::

:::php
If a request leaves out the toggle, this example doesn't send the email.
:::

To prefill an extra field while editing, set it in :rust[`mutate_before_fill`]:go[`MutateBeforeFill`]:php[`mutateBeforeFill`]. For decisions that must run before the write, use the [resource hooks](../resources/lifecycle-hooks.md) :rust[`before_create`]:go[`BeforeCreate`]:php[`beforeCreate`] and :rust[`before_save`]:go[`BeforeSave`]:php[`beforeSave`].

You may also ask someone to confirm an email address. The :rust[`confirmed`]:go[`Confirmed`]:php[`confirmed`] rule looks for a second field with `_confirmation` after the first field's name. Only the original address belongs on the record:

::include[../../rust/examples/shop/docs/forms/src/field_basics/extra_inputs.rs#forms/field-basics/extra-inputs-2]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/extra-inputs/admin/customers.go#forms/field-basics/extra-inputs-2]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/fields.php#forms/field-basics/extra-inputs-2]{meta='title="app/Admin/CustomerResource.php"'}

## Available methods

See [method names](../reference/method-names.md) for how to choose between a fixed value, a condition and a function. See also [conditional fields](conditional-fields.md), [translations](translatable-fields.md) and [validation](validation.md).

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
