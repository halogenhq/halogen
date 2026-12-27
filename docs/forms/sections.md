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

::include[../../go/examples/shop/docs/forms/sections/admin/resource.go#forms/sections/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Forms/Sections/CustomerResource.php#forms/sections/1]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`description`, `icon` and `columns`]:go[`Description`, `Icon` and `Columns`]:php[`description`, `icon` and `columns`] are optional. Without columns, each field takes a full row.

If a form has too many sections to scroll through, you may split it into [tabs](#tabs). If your team should answer in a certain order, use a [wizard](#wizard). Sections, tabs and steps only arrange fields. They don't change how the record is saved.

## Changing how a section looks [#section-and-fieldset]

### Placing the heading beside the fields

On a wide page, you may place the heading to the left of the fields using :rust[`aside`]:go[`Aside`]:php[`aside`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/4]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/4]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/4]{meta='title="app/Admin/CustomerResource.php"'}

The fields sit in a card of up to 48rem, and the heading stands beside it on the page. If the section itself is narrower than 48rem, the heading moves above the card.

In such a section, a [toggle](toggle.md) that takes the full width becomes a row of the card, with its switch at the end.

### Saving space

The :rust[`compact`]:go[`Compact`]:php[`compact`] method leaves less space around the fields:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with little space around the Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/5]{meta='title="app/Admin/CustomerResource.php"'}

### Making a section less prominent

If a section matters less than the others, give it a quieter background using :rust[`secondary`]:go[`Secondary`]:php[`secondary`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/6]{meta='title="src/admin/resources/customers.rs" preview="A Contact section on a gray background."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/6]{meta='title="app/Admin/CustomerResource.php"'}

You may place a section inside another one. The inner section is drawn without a border.

## Folding a section

You may let your team fold a section they don't need using :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`]. To keep it folded the next time they open the page, add :rust[`persist_collapsed`]:go[`PersistCollapsed`]:php[`persistCollapsed`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/7]{meta='title="src/admin/resources/customers.rs" preview="An open Contact section with an arrow to fold it."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/7]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/7]{meta='title="app/Admin/CustomerResource.php"'}

The browser remembers the choice, so it doesn't follow the user to another device.

To start with the section folded, use :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/8]{meta='title="src/admin/resources/customers.rs" preview="A folded Contact section showing only its heading."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/8]{meta='title="app/Admin/CustomerResource.php"'}

If you call :rust[`collapsed` or `persist_collapsed`]:go[`Collapsed` or `PersistCollapsed`]:php[`collapsed` or `persistCollapsed`], you don't need :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] as well. The fields of a folded section are still saved. If one of them has an error, the section opens.

In an [infolist](../infolists/entries.md), a section may also wait to load its values until it scrolls into view, using :rust[`lazy`]:go[`Lazy`]:php[`lazy`]. A form can't use this method.:go[ If it does, the panel doesn't start.]:php[ If it does, the panel doesn't start.]

## Adding buttons to a section

### Beside the heading

You may place [form actions](form-actions.md) at the end of the heading using :rust[`header_actions`]:go[`HeaderActions`]:php[`headerActions`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/header-actions]{meta='title="src/admin/resources/orders.rs" preview="An Order section with a Copy number button beside its heading."'}

::include[../../go/examples/shop/docs/forms/sections/admin/status.go#forms/sections/header-actions]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/header-actions]{meta='title="app/Admin/OrderResource.php"'}

### Saving one section

The :rust[`footer_actions`]:go[`FooterActions`]:php[`footerActions`] method places actions below the fields. Add :rust[`SaveSectionAction`]:go[`action.NewSaveSectionAction()`]:php[`SaveSectionAction`] there to save the section by itself:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/14]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/admin/status.go#forms/sections/14]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/14]{meta='title="app/Admin/OrderResource.php"'}

The button only appears on the edit page. Changes elsewhere in the form stay there, unsaved. To see the button and what happens on the server, read [saving one section](../resources/editing-records.md#saving-one-section).

## Framing fields without a heading

For a small group, a `Fieldset` draws a frame with a label on it. By default, its fields are in two columns. You may choose another number using :rust[`columns`]:go[`Columns`]:php[`columns`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/9]{meta='title="src/admin/resources/customers.rs" preview="The Email and Phone inputs side by side in a frame labeled Contact."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/9]{meta='title="app/Admin/CustomerResource.php"'}

To keep the label without the frame, use :rust[`without_border`]:go[`WithoutBorder`]:php[`withoutBorder`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/10]{meta='title="src/admin/resources/customers.rs" preview="The label Contact above the Email and Phone inputs, with no frame."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/10]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/10]{meta='title="app/Admin/CustomerResource.php"'}

Screen readers read the label when someone enters the group. If you need neither a label nor a frame, use a [group](layout.md#grouping-fields).

## Editing one related record [#edit-one-related-record]

A form may also edit a record that belongs to this one. In this example, the order's form holds the fields of its customer:

::include[../../rust/examples/shop/docs/layouts/src/sections/mod.rs#forms/sections/15]{meta='title="src/admin/resources/orders.rs" preview="An order number above the name, email and phone of its customer."'}

::include[../../go/examples/shop/docs/forms/sections/admin/customer.go#forms/sections/15]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/15]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Use `Group::belongs_to` when the order holds the customer's key, and `Group::has_one` when the related record holds the key. A `Fieldset` has both constructors too, and its label is the name of the relationship. You may change that name using `label`.
:::

:::go
The `Relationship` method accepts a belongs-to or a has-one relationship. A `Fieldset` has the same method.
:::

:::php
Use `Group::belongsTo` when the order holds the customer's key, and `Group::hasOne` when the related record holds the key. A `Fieldset` has both constructors too, and its label is the name of the relationship. You may change that name using `label`.

The function of a [live field](conditional-fields.md#live-fields) inside the group may read and change the fields of the customer, and those of the order too.
:::

Halogen saves both records in one transaction. If one of them fails, neither is written. The events of the customer model run, but the [hooks](../resources/lifecycle-hooks.md) of the customer's resource don't.

If the order has no customer yet, saving the form creates one. Halogen never deletes the related record. To edit several related records, use a [repeater](repeater.md#editing-related-records).

### Who may edit the related record

The related model needs a resource in the same panel, and the policy of that resource applies:

- If someone may not update customers, they see these fields but can't change them.
- If they may not view customers, the fields are hidden. They are also hidden if the order has no customer and the user may not create one.
- If the customer is in the [trash](../resources/deleting-records.md), the fields are hidden until someone restores them.

An error on a related field has the name of the relationship in front, as in `customer.email`. If another user gives the order a different customer while the form is open, Halogen reports a conflict and writes nothing.

### What a related record can't hold

The panel doesn't start if the fields of a related record include:

- another related record
- a field with :rust[`distinct`]:go[`Distinct`]:php[`distinct`]
- a [form action](form-actions.md)
- a select that creates or edits records, or picks them from a table
- :rust[a `MorphToSelect`]:go[a `form.NewMorphToSelect`]:php[a `MorphToSelect`]
- a wizard step with :rust[`after_validation`]:go[`AfterValidation`]:php[`afterValidation`]

:::go
It also can't include:

- a layout with `VisibleFor`
- a hidden field with `FillOnCreateFunc`
- a select for a belongs-to-many relationship

The layout itself holds only the fields of the related record. Put the order's own fields in another layout instead of calling `Schema`. A has-one relationship that uses `of_many` isn't accepted either.
:::

:::php
The layout holds only the fields that its closure returns. Put the order's own fields in another layout instead of calling `schema`. A has-one relationship that uses `ofMany` isn't accepted either.

Only the create and edit pages of a resource may hold a related record. The modal of an action, a relation manager and the items of a list can't.
:::

You also can't disable the related record's fields together with one condition. Disable each field instead.

## Tabs

Tabs show one group of fields at a time. :rust[Add each one using `tab`.]:go[Add each one using `Tab`.]:php[Pass them to `Tabs::make` as a list.] Give :rust[`Tab::new`]:go[`form.NewTab`]:php[`Tab::make`] a label, and pass the fields to :rust[`schema`]:go[`Schema`]:php[`schema`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-1]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs with icons, open on the name and keywords of a product."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-1]{meta='title="app/Admin/ProductResource.php"'}

Saving the form saves every tab. If a value is invalid, the form opens the tab that holds it and focuses the field. The label of each tab shows its number of errors.

The page's address holds the open tab, so you may share a link to it. The name in the address is the tab's English label, in small letters with dashes between the words. For example, "Search engines" becomes `?tab=search-engines`.:php[ If you translate the label with `__()`, name the tab yourself, as in `key('search-engines')`, so the link works in every language.]

### Opening on another tab

By default, a form opens on its first tab. You may choose another one using :rust[`active_tab`]:go[`ActiveTab`]:php[`activeTab`], counting from one:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-3]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs open on Pricing."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-3]{meta='title="app/Admin/ProductResource.php"'}

To open the tab that each user last used, call :rust[`persist_tab`]:go[`PersistTab`]:php[`persistTab`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-persist]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-persist]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-persist]{meta='title="app/Admin/ProductResource.php"'}

The browser remembers one tab for the whole resource, not one for each record. A tab named in the address comes first, then the remembered one, then the one you chose.

### Showing a badge on a tab

You may add a short text to a tab using :rust[`badge`]:go[`Badge`]:php[`badge`]. The badge is gray unless you set :rust[`badge_color`]:go[`BadgeColor`]:php[`badgeColor`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-7]{meta='title="src/admin/resources/products.rs" preview="A Details tab with a green Public badge."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-7]{meta='title="app/Admin/ProductResource.php"'}

If the tab holds a list of related records, you may show how many there are using :rust[`badge_count`]:go[`BadgeCount`]:php[`badgeCount`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-8]{meta='title="src/admin/resources/orders.rs" preview="An Items tab with a badge of 2 above two order items."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/items.go#forms/sections/tabs-8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-8]{meta='title="app/Admin/OrderResource.php"'}

The number changes as someone adds or removes an item. While a tab has errors, their number replaces the badge.

### Placing the tabs beside the fields

If you have many tabs, you may list them to the left of the fields using :rust[`vertical`]:go[`Vertical`]:php[`vertical`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-2]{meta='title="app/Admin/ProductResource.php"'}

On a small screen, they return to a row above the fields.

### Removing the box around the tabs

Tabs sit in a box of their own. You may remove it using :rust[`without_container`]:go[`WithoutContainer`]:php[`withoutContainer`]:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-4]{meta='title="src/admin/resources/products.rs" preview="Details and Pricing tabs directly on the page, without a box."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/tabs-4]{meta='title="app/Admin/ProductResource.php"'}

### Showing a tab to some users only

A tab has the same [visibility methods](layout.md#showing-or-hiding-a-layout) as any layout. In this example, only admins see the total of an order:

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/orders.go#forms/sections/tabs-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Totals/OrderResource.php#forms/sections/tabs-9]{meta='title="app/Admin/OrderResource.php"'}

::include[../../php/examples/shop/docs/app/Policies/OrderPolicy.php#forms/sections/tabs-9]{meta='title="app/Policies/OrderPolicy.php"'}

The default is for the admin's create page. When someone else creates an order, Halogen saves neither the field nor its default. Set the total in a [hook](../resources/lifecycle-hooks.md#change-the-forms-values-before-theyre-written) too, or the database refuses the order.

## Wizard

A wizard asks for the fields in steps, and nobody can move on until the current step is valid. :rust[Add each one using `step`, with a label for `Step::new` and the fields in `schema`:]:go[Add each one using `Step`, with a label for `form.NewStep` and the fields in `Schema`:]:php[Pass them to `Wizard::make` as a list, with a label for `Step::make` and the fields in `schema`:]

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-1]{meta='title="src/admin/resources/orders.rs" preview="Step 1 of 2, Customer, with a customer select, a country and a Next button."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/forms.go#forms/sections/wizard-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/wizard-1]{meta='title="app/Admin/OrderResource.php"'}

The **Next** button checks the step on the server and saves nothing. If the step has no fields, or if the form is [locked](conditional-fields.md#locking-the-whole-form), the next step opens without a check.

The last step has the button that saves the form. You may change its text using :rust[`submit_label`]:go[`SubmitLabel`]:php[`submitLabel`]. The whole form is checked once more at that point, and the wizard returns to a step that has an error.

A step may have :rust[a `description`, an `icon` and `columns`]:go[a `Description`, an `Icon` and `Columns`]:php[a `description`, an `icon` and `columns`]. On a wide page, the steps are listed above the fields. On a narrow one, the user sees "Step 1 of 2".

A few things differ from other forms:

- The page's address holds the open step, as in `?step=review`. The name comes from the label, as it does for a tab.:php[ A step has the `key` method too.]
- A step hidden by a [condition](conditional-fields.md) is left out.
- The View page shows all the steps below each other.
- There is no keyboard shortcut to save, and no bar for unsaved changes.

### Letting users skip steps

Going through every step is slow when your team only wants to change one value of an existing order. The :rust[`skippable_on`]:go[`SkippableOn`]:php[`skippableOn`] method lets them open any step on the pages you name:

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-2]{meta='title="src/admin/resources/orders.rs" preview="Step 2 of 2, Review, with the total of an order and a Back button."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/forms.go#forms/sections/wizard-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/wizard-2]{meta='title="app/Admin/OrderResource.php"'}

To allow it on every page, use :rust[`skippable`]:go[`Skippable`]:php[`skippable`]. The steps they skip are still checked when the form is saved.

This example also opens on the second step, using :rust[`start_on_step`]:go[`StartOnStep`]:php[`startOnStep`]. Steps count from one, and a step named in the address comes first. To change the check mark of a finished step, use :rust[`completed_icon`]:go[`CompletedIcon`]:php[`completedIcon`].

### Running code after a step

You may run your own code once a step is valid, before the next one opens. In this example, choosing a customer fills in the country to ship to:

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/shipping.go#forms/sections/wizard-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/sections.php#forms/sections/wizard-3]{meta='title="app/Admin/OrderResource.php"'}

The function receives the values of the form and may change them. To stop on this step, :rust[return an `InvalidInput`]:go[return a `web.InputError`]:php[throw a `ValidationException`] that names the field with the wrong value.

:::warning
The function doesn't run for a step that someone skips. Put rules on the [fields](validation.md) instead.
:::

You may use it in the form of a resource or a relation manager, on a page that saves its form and in the modal of an action. :rust[Anywhere else, the panel doesn't start.]:go[Anywhere else, the panel doesn't start.]:php[A step among the fields of a [related record](#edit-one-related-record) can't use it.]

## Available methods

These methods are for sections, fieldsets and related records:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Section | `Section::new`, `schema` | `NewSection`, `Schema` | `Section::make`, `schema` | Group fields under a heading. |
| Heading | `description`, `icon` | `Description`, `Icon` | `description`, `icon` | Explain the section. |
| Columns | `columns` | `Columns`, `ResponsiveColumns` | `columns` | Place the fields side by side. |
| Position | `aside` | `Aside` | `aside` | Place the heading beside the fields. |
| Look | `compact`, `secondary` | `Compact`, `Secondary` | `compact`, `secondary` | Save space, or use a quieter background. |
| Folding | `collapsible`, `collapsed`, `persist_collapsed` | `Collapsible`, `Collapsed`, `PersistCollapsed` | `collapsible`, `collapsed`, `persistCollapsed` | Fold the section and remember it. |
| Buttons | `header_actions`, `footer_actions` | `HeaderActions`, `FooterActions` | `headerActions`, `footerActions` | Add actions above or below the fields. |
| Save one section | `SaveSectionAction` | `NewSaveSectionAction` | `SaveSectionAction` | Save the section by itself. |
| Loading | `lazy` | `Lazy` | `lazy` | Load an [infolist section](../infolists/entries.md) when it comes into view. |
| Fieldset | `Fieldset::new`, `without_border` | `NewFieldset`, `WithoutBorder` | `Fieldset::make`, `withoutBorder` | Put a frame or only a label around fields. |
| Related record | `belongs_to`, `has_one`, `label` | `Relationship` | `belongsTo`, `hasOne`, `label` | Edit the fields of one related record. |

These are for tabs:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Tabs | `Tabs::new`, `tab` | `NewTabs`, `Tab` | `Tabs::make` | Split a form into tabs. |
| Tab | `Tab::new`, `schema`, `icon`, `columns` | `NewTab`, `Schema`, `Icon`, `Columns`, `ResponsiveColumns` | `Tab::make`, `schema`, `icon`, `columns` | Add a tab and its fields. |
| Name in the address | | | `key` | Name a tab or a step whose label is translated. |
| Opening | `active_tab`, `persist_tab` | `ActiveTab`, `PersistTab` | `activeTab`, `persistTab` | Choose or remember the open tab. |
| Badge | `badge`, `badge_color`, `badge_count` | `Badge`, `BadgeColor`, `BadgeCount` | `badge`, `badgeColor`, `badgeCount` | Show a text or a number on a tab. |
| Look | `vertical`, `without_container` | `Vertical`, `WithoutContainer` | `vertical`, `withoutContainer` | List the tabs on the left, or remove the box. |

These are for wizards:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Wizard | `Wizard::new`, `step` | `NewWizard`, `Step` | `Wizard::make` | Ask for fields in steps. |
| Step | `Step::new`, `schema`, `description`, `icon`, `columns` | `NewStep`, `Schema`, `Description`, `Icon`, `Columns`, `ResponsiveColumns` | `Step::make`, `schema`, `description`, `icon`, `columns` | Add a step and its fields. |
| Skipping | `skippable`, `skippable_on` | `Skippable`, `SkippableOn` | `skippable`, `skippableOn` | Let users open any step. |
| Opening | `start_on_step` | `StartOnStep` | `startOnStep` | Choose the first step shown. |
| Labels | `submit_label`, `completed_icon` | `SubmitLabel`, `CompletedIcon` | `submitLabel`, `completedIcon` | Change the save button and the check mark. |
| Code | `after_validation` | `AfterValidation` | `afterValidation` | Run code once a step is valid. |

Sections, fieldsets and tabs also have the methods of [any layout](layout.md#available-methods), such as :rust[`inline_label` and `visible_when`]:go[`InlineLabel` and `VisibleWhen`]:php[`inlineLabel` and `visibleWhen`]. A section also has :rust[`without_grow`]:go[`WithoutGrow`]:php[`withoutGrow`].
