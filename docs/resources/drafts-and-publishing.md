---
title: Drafts & Publishing
description: Keep a record as a draft and publish it with a button that sets its status.
type: how-to
related:
  - resources/creating-records
  - resources/editing-records
  - forms/drafts-and-autosave
  - tables/tabs-and-saved-views
api:
  rust: halogen::form::SaveButton
  go: halogenhq.dev/halogen/form.SaveButton
---

## Introduction

Sometimes a record isn't ready for your customers yet. Your team starts a product today, adds its description tomorrow and puts it on sale next week. Until then, the product is a draft.

A draft is a normal record with a column that says so, such as a status. You may add a **Publish** button that saves the form and changes this status in one step. Pass it to the :rust[`save_buttons`]:go[`SaveButtons`]:php[`saveButtons`] method of the form:

::include[../../rust/examples/shop/docs/resources-data/src/drafts_and_publishing.rs#resources/drafts-and-publishing/publish]{meta='title="src/admin/resources/products.rs" preview="A draft product with a name, a description and the Draft status selected, above a Save button and a Publish button."'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/admin/products.go#resources/drafts-and-publishing/publish]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Pages/Drafts/ProductResource.php#resources/drafts-and-publishing/publish]{meta='title="app/Admin/ProductResource.php"'}

**Save** keeps the product as a draft. **Publish** saves everything in the form too, and the status becomes "Active".

:::warning
Halogen doesn't hide a draft from your customers. Your website reads the same table, so its own queries must leave the drafts out.
:::

If you want to keep what someone types before they save it, see [drafts and autosave](../forms/drafts-and-autosave.md) instead. Those drafts stay in the browser.

## Starting with a draft

In the example above, the :rust[`default`]:go[`Default`]:php[`default`] method selects "Draft" on the Create page. Someone who only clicks **Create** gets a draft. If they click **Publish** there, the product is created and published at once.

The status is also a field of the form, so your team sees it and may change it back. If they shouldn't see it, use a [hidden field](../forms/hidden.md) for the status. The button can only set a field that is in the form.

## Adding a publish button

Create a button using :rust[`SaveButton::new`]:go[`form.NewSaveButton`]:php[`SaveButton::make`] and give it a name. Then pass a field and its value to the :rust[`set`]:go[`Set`]:php[`set`] method. You may call it once for each field that the button changes:

::include[../../rust/examples/shop/docs/resources-data/src/drafts_and_publishing.rs#resources/drafts-and-publishing/several]{meta='title="src/admin/resources/products.rs" preview="A draft product with Featured off, above Save, Publish and Publish on the home page buttons."'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/admin/buttons.go#resources/drafts-and-publishing/several]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/resources/drafts-and-publishing.php#resources/drafts-and-publishing/several]{meta='title="app/Admin/ProductResource.php"'}

By default, the text on the button comes from its name. For example, `take-off-sale` becomes "Take off sale". You may write your own using :rust[`label`]:go[`Label`]:php[`label`].

The buttons appear beside the form's own button, in the order you list them. They also work in a [modal](listing-records.md#simple-resources) and in the form of a [relation manager](managing-relationships.md). Pressing Enter or Cmd+S still saves the form without them.

A button does nothing after the save that **Save** wouldn't do. To send an email or call another service, use a [lifecycle hook](lifecycle-hooks.md) or an [action](../actions/index.md).

### Which fields a button may set

A button may set most fields, such as a select, a toggle, a text or a date. It can't set a password, a file, a list of items, a related record or a translated text. If you try, the panel doesn't start and the message names the button.

:::rust
You write the value once, when the panel starts. For this reason, never pass the current time to `set`. To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written).
:::

:::go
You write the value once, when the panel starts. For this reason, never pass the current time to `Set`. To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written).
:::

:::php
To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written). The form then needs no field for it.
:::

## Showing a button at the right time

If the form already holds the values of a button, the button is hidden. In the first example, **Publish** disappears once the product is active, so you don't need a condition for that.

You may show a button only while a [condition](../forms/conditional-fields.md) holds using :rust[`visible_when`]:go[`VisibleWhen`]:php[`visibleWhen`], or hide it using :rust[`hidden_when`]:go[`HiddenWhen`]:php[`hiddenWhen`]. To leave it out of the Create or the Edit page, use :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`]. In this example, only a draft can be published, and only a product that isn't a draft can be taken off sale:

::include[../../rust/examples/shop/docs/resources-data/src/drafts_and_publishing.rs#resources/drafts-and-publishing/conditions]{meta='title="src/admin/resources/products.rs" preview="An active product above a Save button and a Take off sale button."'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/admin/buttons.go#resources/drafts-and-publishing/conditions]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/resources/drafts-and-publishing.php#resources/drafts-and-publishing/conditions]{meta='title="app/Admin/ProductResource.php"'}

A condition reads the form as it stands, before the button sets its values. The server checks it again when someone clicks the button.

## Asking for more before publishing

A draft may miss things that a published product needs. In the first example, the description has the :rust[`required_if`]:go[`RequiredIf`]:php[`requiredIf`] rule, so only an active product needs one.

The server sets the values of the button first and then checks the form. If the description is empty, **Publish** shows an error on it and saves nothing. **Save** still keeps the draft without a description. You may use any other [rule that depends on a field](../forms/validation.md#validation-rules) in the same way.

## Deciding who may publish

Often everyone may write a draft, but only some people may publish it. Add an ability to the policy:

::include[../../rust/examples/shop/src/models/product.rs#resources/drafts-and-publishing/ability]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/policies/policies.go#resources/drafts-and-publishing/ability]{meta='title="policies/policies.go"'}

::include[../../php/examples/shop/app/Policies/ProductPolicy.php#resources/drafts-and-publishing/ability]{meta='title="app/Policies/ProductPolicy.php"'}

Then pass it to the :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`] method of the status:

::include[../../rust/examples/shop/docs/resources-data/src/drafts_and_publishing.rs#resources/drafts-and-publishing/access]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/admin/buttons.go#resources/drafts-and-publishing/access]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/resources/drafts-and-publishing.php#resources/drafts-and-publishing/access]{meta='title="app/Admin/ProductResource.php"'}

The others still see the status, but they can't change it. They don't get the **Publish** button either, because a button never sets a field that the user can't change. If they send the request by hand, the server refuses it.

### Hiding only the button

You may also pass an ability to the :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] method of the button:

::include[../../rust/examples/shop/docs/resources-data/src/drafts_and_publishing.rs#resources/drafts-and-publishing/button-access]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/admin/buttons.go#resources/drafts-and-publishing/button-access]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/resources/drafts-and-publishing.php#resources/drafts-and-publishing/button-access]{meta='title="app/Admin/ProductResource.php"'}

:::warning
This only takes away the button. Anyone who may change the status can still select "Active" and click **Save**. To decide who may publish, protect the field.
:::

## Finding the drafts

Your team needs to find what isn't published yet. You may give the drafts a [tab](../tables/tabs-and-saved-views.md) with a count, or add a [filter](../tables/filters.md) on the status.

To publish several drafts at once, write a [bulk action](../actions/bulk-actions.md). A save button only works in a form.

## Publishing with autosave

If the edit page [saves itself](../forms/drafts-and-autosave.md#saving-automatically), it saves the status like any other field. An automatic save never clicks a button for your team, so a draft stays a draft until someone publishes it.

After the product is published, each pause in typing changes the live product. If that's a problem, leave autosave off for this resource.

## Testing a publish button

The browser sends the name of the button in the address of the save, as `?_button=publish`. Your test may do the same. This one checks that a product needs its description before it's published:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/drafts_and_publishing.rs#resources/drafts-and-publishing/test]{meta='title="tests/products.rs"'}

::include[../../go/examples/shop/docs/resources/drafts-and-publishing/tests/products_test.go#resources/drafts-and-publishing/test]{meta='title="tests/products_test.go"'}

::include[../../php/examples/shop/tests/Samples/PublishADraftTest.php#resources/drafts-and-publishing/test]{meta='title="tests/Feature/ProductsTest.php"'}

A button that the user may not use answers with a 403 error, and one that the form doesn't have with a 404.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Buttons | `save_buttons` on a form | `SaveButtons` on a form | `saveButtons` on a form | Add buttons beside the form's own. |
| Button | `SaveButton::new` | `form.NewSaveButton` | `SaveButton::make` | Create a button with a name. |
| Value | `set` | `Set` | `set` | Set a field when the button saves the form. |
| Text | `label` | `Label` | `label` | Write the text of the button. |
| Condition | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | `visibleWhen`, `hiddenWhen` | Show or hide the button while a condition holds. |
| Page | `hidden_on` | `HiddenOn` | `hiddenOn` | Leave the button out of a page. |
| Access | `visible_for` | `VisibleFor` | `visibleFor` | Show the button to those with an ability. |
