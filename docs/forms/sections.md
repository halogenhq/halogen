---
title: Sections, Tabs & Wizards
description: Group fields under a heading, split them into tabs or ask for them step by step.
type: reference
related:
  - forms/layout
  - forms/conditional-fields
  - forms/form-actions
  - resources/editing-records
---

## Introduction

A section groups fields that belong together under a heading. For example, you may keep a customer's contact details apart from the rest of the form:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/1]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with a mail icon and a description above the Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/1]{meta='title="admin/customers.go"'}

The :rust[`description`, `icon` and `columns`]:go[`Description`, `Icon` and `Columns`] are optional. Without columns, each field takes a full row.

If a form has too many sections to scroll through, split it into [tabs](#tabs). If your team should answer in a certain order, use a [wizard](#wizard). All three only arrange fields, and the record is saved in the same way.

## Changing how a section looks [#section-and-fieldset]

### Placing the heading beside the fields

On a wide page, you may place the heading to the left of the fields using :rust[`aside`]:go[`Aside`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/4]{meta='title="admin/customers.go"'}

The heading takes a third of the width. If the section is narrower than 48rem, it moves back above the fields.

### Saving space

The :rust[`compact`]:go[`Compact`] method leaves less space around the fields:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with little space around the Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/5]{meta='title="admin/customers.go"'}

### Making a section less prominent

If a section matters less than the others, give it a quieter background using :rust[`secondary`]:go[`Secondary`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/6]{meta='title="src/admin/resources/customers.rs" preview="A Contact section on a gray background."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/6]{meta='title="admin/customers.go"'}

You may place a section inside another one. The inner section is drawn without a border.

## Folding a section

You may let your team fold a section they don't need using :rust[`collapsible`]:go[`Collapsible`]. Add :rust[`persist_collapsed`]:go[`PersistCollapsed`] to keep it folded the next time they open the page:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/7]{meta='title="src/admin/resources/customers.rs" preview="An open Contact section with an arrow to fold it."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/7]{meta='title="admin/customers.go"'}

The browser remembers the choice, so it doesn't follow the user to another device.

To start with the section folded, use :rust[`collapsed`]:go[`Collapsed`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/8]{meta='title="src/admin/resources/customers.rs" preview="A folded Contact section showing only its heading."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/8]{meta='title="admin/customers.go"'}

Both :rust[`collapsed` and `persist_collapsed`]:go[`Collapsed` and `PersistCollapsed`] also let the user fold and open the section. The fields of a folded section are still saved. If one of them has an error, the section opens.

In an [infolist](../infolists/entries.md), a section may also wait to load its values until it comes into view, using :rust[`lazy`]:go[`Lazy`]. A form can't use this method.:go[ If one does, the panel doesn't start.]

## Adding buttons to a section

### Beside the heading

You may place [form actions](form-actions.md) at the end of the heading using :rust[`header_actions`]:go[`HeaderActions`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/header-actions]{meta='title="src/admin/resources/orders.rs" preview="An Order section with a Copy number button beside its heading."'}

::include[../../go/examples/shop/docs/forms/sections/admin/status.go#forms/sections/header-actions]{meta='title="admin/orders.go"'}

### Saving one section

The :rust[`footer_actions`]:go[`FooterActions`] method places actions below the fields. Add :rust[`SaveSectionAction`]:go[`action.NewSaveSectionAction()`] there to save the section by itself:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/14]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/admin/status.go#forms/sections/14]{meta='title="admin/orders.go"'}

The button only appears on the edit page. Changes elsewhere in the form stay there, unsaved. [Editing records](../resources/editing-records.md#saving-one-section) shows the button and explains what happens on the server.

## Framing fields without a heading

For a small group, a `Fieldset` draws a frame with a label on it. Its fields are in two columns unless you choose another number with :rust[`columns`]:go[`Columns`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/9]{meta='title="src/admin/resources/customers.rs" preview="The Email and Phone inputs side by side in a frame labeled Contact."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/9]{meta='title="admin/customers.go"'}

To keep the label without the frame, use :rust[`without_border`]:go[`WithoutBorder`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/10]{meta='title="src/admin/resources/customers.rs" preview="The label Contact above the Email and Phone inputs, with no frame."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/10]{meta='title="admin/customers.go"'}

Screen readers read the label when someone enters the group. If you need neither a label nor a frame, use a [group](layout.md#grouping-fields).

## Editing one related record [#edit-one-related-record]

A form may also edit a record that belongs to this one. In this example, the order's form holds the fields of its customer:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/15]{meta='title="src/admin/resources/orders.rs" preview="An order number above the name, email and phone of its customer."'}

::include[../../go/examples/shop/docs/forms/sections/admin/customer.go#forms/sections/15]{meta='title="admin/orders.go"'}

:::rust
Use `Group::belongs_to` when the order holds the customer's key, and `Group::has_one` when the related record holds the key. A `Fieldset` has both constructors too, and its label is the name of the relationship. You may change that name using `label`.
:::

:::go
The `Relationship` method accepts a belongs-to or a has-one relationship. A `Fieldset` has the same method.
:::

Halogen saves both records in one transaction. If one of them fails, neither is written. The events of the customer model run, but not the [hooks](../resources/lifecycle-hooks.md) of the customer's resource.

If the order has no customer yet, saving the form creates one. Halogen never deletes the related record. To edit several related records, use a [repeater](repeater.md#editing-related-records).

### Who may edit the related record

The related model needs a resource in the same panel, and its policy applies. If someone may not update customers, they see these fields without being able to change them. If they may not view customers, or create one when it's missing, the fields are hidden.

An error on a related field names the relationship, as in `customer.email`. If another user gives the order a different customer while the form is open, Halogen reports a conflict and writes nothing.

### What a related record can't hold

The panel doesn't start if the fields of a related record include:

- another related record
- a field with :rust[`distinct`]:go[`Distinct`]
- a [form action](form-actions.md)
- a select that creates or edits records, or picks them from a table
- :rust[a `MorphToSelect`]:go[a `form.NewMorphToSelect`]
- a wizard step with :rust[`after_validation`]:go[`AfterValidation`]

:::go
It also can't include:

- a layout with `VisibleFor`
- a hidden field with `FillOnCreateFunc`
- a select for a belongs-to-many relationship

The layout itself holds only the fields of the related record. Put the order's own fields in another layout instead of calling `Schema`. A has-one relationship that uses `of_many` isn't accepted either.
:::

You also can't disable the related form as a whole with a condition. Disable each field instead.

## Tabs

Tabs show one group of fields at a time. Add each one using :rust[`tab`]:go[`Tab`]. Give :rust[`Tab::new`]:go[`form.NewTab`] a label, and pass the fields to :rust[`schema`]:go[`Schema`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-1]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs with icons, open on the name and keywords of a product."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-1]{meta='title="admin/products.go"'}

Saving the form saves every tab. If the browser finds an invalid value, it opens the tab that holds it. If the server finds one, the open tab stays, and the label of the other tab shows the number of errors.

The address of the page holds the open tab, so you may share a link to it. Halogen uses the English label in small letters, with dashes between the words. For example, “Search engines” becomes `?tab=search-engines`.

### Opening on another tab

A form opens on its first tab. You may choose another one using :rust[`active_tab`]:go[`ActiveTab`], counting from one:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-3]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs open on Pricing."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-3]{meta='title="admin/products.go"'}

To open the tab each user last used, call :rust[`persist_tab`]:go[`PersistTab`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-persist]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-persist]{meta='title="admin/products.go"'}

The browser remembers one tab for the whole resource, not one for each record. A tab named in the address comes first, then the remembered one, then the active tab you chose.

### Showing a badge on a tab

You may add a short text to a tab using :rust[`badge`]:go[`Badge`]. It's gray unless you set :rust[`badge_color`]:go[`BadgeColor`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-7]{meta='title="src/admin/resources/products.rs" preview="A Details tab with a green Public badge."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-7]{meta='title="admin/products.go"'}

If the tab holds a list of related records, :rust[`badge_count`]:go[`BadgeCount`] shows how many there are:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-8]{meta='title="src/admin/resources/orders.rs" preview="An Items tab with a badge of 2 above two order items."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/items.go#forms/sections/tabs-8]{meta='title="admin/orders.go"'}

The number changes as someone adds or removes an item. While a tab has errors, their number replaces the badge.

### Placing the tabs beside the fields

If you have many tabs, you may list them to the left of the fields using :rust[`vertical`]:go[`Vertical`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-2]{meta='title="admin/products.go"'}

On a small screen, they return to a row above the fields.

### Removing the box around the tabs

Tabs sit in a box of their own. The :rust[`without_container`]:go[`WithoutContainer`] method removes it:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-4]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs directly on the page, without a box."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-4]{meta='title="admin/products.go"'}

### Showing a tab to some users only

A tab accepts the same [visibility methods](layout.md#showing-or-hiding-a-layout) as any layout. In this example, only admins see the total of an order:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/orders.go#forms/sections/tabs-9]{meta='title="admin/orders.go"'}

The default is for the admin's create page. When someone else creates an order, Halogen saves neither the field nor its default. Set the total in a [hook](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written), or the database refuses the order.

## Wizard

A wizard asks for the fields in steps. Add each one using :rust[`step`]:go[`Step`], with a label for :rust[`Step::new`]:go[`form.NewStep`] and the fields in :rust[`schema`]:go[`Schema`]. Someone can only move on once the current step is valid:

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-1]{meta='title="src/admin/resources/orders.rs" preview="Step 1 of 2, Customer, with a customer select, a country and a Next button."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/forms.go#forms/sections/wizard-1]{meta='title="admin/orders.go"'}

The **Next** button checks the step on the server and saves nothing. It opens the next step without a check if the step has no fields or the form is [locked](conditional-fields.md#locking-the-whole-form). The last step shows the button that saves the form. You may change its text with :rust[`submit_label`]:go[`SubmitLabel`].

A step may have :rust[a `description`, an `icon` and `columns`]:go[a `Description`, an `Icon` and `Columns`]. On a wide page, the steps are listed above the fields. Elsewhere, the user sees “Step 1 of 2”.

The form is checked once more when it's saved. If a step has an error by then, the wizard returns to it. The page's address holds the open step, as in `?step=review`, and uses the English label like a tab. A step hidden by a [condition](conditional-fields.md) is left out, and the View page shows all the steps below each other.

A form with a wizard has no save shortcut and no bar for unsaved changes.

### Letting users skip steps

When an order exists already, making your team go through every step is slow. The :rust[`skippable_on`]:go[`SkippableOn`] method lets them open any step on the pages you name:

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-2]{meta='title="src/admin/resources/orders.rs" preview="Step 2 of 2, Review, with the total of an order and a Back button."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/forms.go#forms/sections/wizard-2]{meta='title="admin/orders.go"'}

To allow it on every page, use :rust[`skippable`]:go[`Skippable`]. The steps they skip are checked when the form is saved.

This example also opens on the second step, using :rust[`start_on_step`]:go[`StartOnStep`]. Steps count from one, and a step named in the address comes first. The :rust[`completed_icon`]:go[`CompletedIcon`] method changes the check mark of a finished step in the list.

### Running code after a step

You may run your own code once a step is valid, before the next one opens. In this example, choosing a customer fills in the country to ship to:

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/shipping.go#forms/sections/wizard-3]{meta='title="admin/orders.go"'}

The function receives the state of the form and may change it. To stop on this step, return :rust[an `InvalidInput`]:go[a `web.InputError`] naming the field that is wrong. The function doesn't run for a step that was skipped, so don't rely on it for a rule. Put rules on the [fields](validation.md) instead.

It runs in the forms of a resource and of a relation manager, on a page that saves its form and in the modal of an action. Anywhere else, the panel doesn't start.

## Available methods

These methods are for sections, fieldsets and related records:

| Option | Rust | Go | Does |
|---|---|---|---|
| Section | `Section::new`, `schema` | `NewSection`, `Schema` | Group fields under a heading. |
| Heading | `description`, `icon` | `Description`, `Icon` | Explain the section. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | Place the fields side by side. |
| Position | `aside` | `Aside` | Place the heading beside the fields. |
| Look | `compact`, `secondary` | `Compact`, `Secondary` | Save space, or use a quieter background. |
| Folding | `collapsible`, `collapsed`, `persist_collapsed` | `Collapsible`, `Collapsed`, `PersistCollapsed` | Fold the section and remember it. |
| Buttons | `header_actions`, `footer_actions` | `HeaderActions`, `FooterActions` | Add actions above or below the fields. |
| Save one section | `SaveSectionAction` | `NewSaveSectionAction` | Save the section by itself. |
| Loading | `lazy` | `Lazy` | Load an [infolist section](../infolists/entries.md) when it comes into view. |
| Fieldset | `Fieldset::new`, `without_border` | `NewFieldset`, `WithoutBorder` | Put a frame or only a label around fields. |
| Related record | `belongs_to`, `has_one`, `label` | `Relationship` | Edit the fields of one related record. |

These are for tabs:

| Option | Rust | Go | Does |
|---|---|---|---|
| Tabs | `Tabs::new`, `tab` | `NewTabs`, `Tab` | Split a form into tabs. |
| Tab | `Tab::new`, `schema`, `icon`, `columns` | `NewTab`, `Schema`, `Icon`, `Columns`, `ResponsiveColumns` | Add a tab and its fields. |
| Opening | `active_tab`, `persist_tab` | `ActiveTab`, `PersistTab` | Choose or remember the open tab. |
| Badge | `badge`, `badge_color`, `badge_count` | `Badge`, `BadgeColor`, `BadgeCount` | Show a text or a number on a tab. |
| Look | `vertical`, `without_container` | `Vertical`, `WithoutContainer` | List the tabs on the left, or remove the box. |

These are for wizards:

| Option | Rust | Go | Does |
|---|---|---|---|
| Wizard | `Wizard::new`, `step` | `NewWizard`, `Step` | Ask for fields in steps. |
| Step | `Step::new`, `schema`, `description`, `icon`, `columns` | `NewStep`, `Schema`, `Description`, `Icon`, `Columns`, `ResponsiveColumns` | Add a step and its fields. |
| Skipping | `skippable`, `skippable_on` | `Skippable`, `SkippableOn` | Let users open any step. |
| Opening | `start_on_step` | `StartOnStep` | Choose the first step shown. |
| Labels | `submit_label`, `completed_icon` | `SubmitLabel`, `CompletedIcon` | Change the save button and the check mark. |
| Code | `after_validation` | `AfterValidation` | Run code once a step is valid. |

Sections, fieldsets and tabs also have the methods of [any layout](layout.md#available-methods), such as :rust[`inline_label` and `visible_when`]:go[`InlineLabel` and `VisibleWhen`]. A section also has :rust[`without_grow`]:go[`WithoutGrow`].
