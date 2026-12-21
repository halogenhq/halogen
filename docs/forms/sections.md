---
title: Section, Fieldset, Tabs and Wizard
description: Group fields by subject, save a section independently, switch tabs or validate a wizard step.
type: reference
related:
  - forms/layout
  - forms/field-basics
  - forms/validation
---

Use sections for content that belongs together, tabs for parallel tasks and a wizard for a sequence.

## Section and Fieldset [#section-and-fieldset]

A `Section` gives fields a heading and space for actions. A `Fieldset` gives them a legend. Use `Group` for a layout without a visible heading.

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form in two sections: Order, with its fields in two columns, and Status, with the status as a column of buttons on Shipped and the shipped date."'}

::include[../../go/examples/shop/docs/forms/sections/admin/orders.go#forms/sections/1]{meta='title="admin/orders.go"'}

See [Layout components](layout.md) for columns, labels and visibility, [Field basics](field-basics.md) for positioning and [Setter grammar](setters.md) for method names.

| Option | Rust | Go | Does |
|---|---|---|---|
| Section heading | `description`, `icon` | `Description`, `Icon` | Explain the group or add an icon. |
| Position | `aside` | `Aside` | Place the heading beside the fields when space permits. |
| Appearance | `compact`, `secondary` | `Compact`, `Secondary` | Reduce padding or give a nested section less emphasis. |
| Collapse | `collapsible`, `collapsed`, `persist_collapsed` | `Collapsible`, `Collapsed`, `PersistCollapsed` | Allow closing, start closed or remember the user's choice. |
| Actions | `header_actions`, `footer_actions` | `HeaderActions`, `FooterActions` | Add controls beside the heading or below the fields. |
| Deferred entries | `lazy` | `Lazy` | Load an infolist section as it becomes visible. |
| Fieldset | `without_border` | `WithoutBorder` | Keep the legend and remove the border. |
| Related record | `belongs_to`, `has_one` | `Relationship` | Bind a group or fieldset to one related record. |

<details>
<summary>Section headings, appearance and collapse state</summary>

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/2]{meta='preview="A Contact section with a description above Ethan Carter’s Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/2]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/3]{meta='preview="A Contact section with a mail icon before its heading above Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/3]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/4]

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/4]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/5]{meta='preview="A Contact section with compact spacing around Ethan Carter’s Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/5]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/6]{meta='preview="A Contact section on an inset surface containing Ethan Carter’s Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/6]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/7]{meta='preview="An expanded Contact section with a collapse button above Email and Phone inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/7]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/8]{meta='preview="A collapsed Contact section showing only its heading and expand button, its Email and Phone fields folded away."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/8]{meta='title="admin/customers.go"'}

</details>

<details>
<summary>Groups, fieldsets and label layout</summary>

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/9]{meta='preview="A Contact fieldset framing Ethan Carter’s Email and Phone inputs side by side under its legend."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/9]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/10]{meta='preview="A Contact legend above Email and Phone inputs without an enclosing fieldset border."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/10]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/11]{meta='preview="A Shipped status select above a required Shipped at picker."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/11]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/12]{meta='preview="A Contact section with Ethan Carter’s Email and Phone inputs in two columns."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/12]{meta='title="admin/customers.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/13]{meta='preview="A Contact section with Email and Phone labels beside their inputs."'}

::include[../../go/examples/shop/docs/forms/sections/admin/forms.go#forms/sections/13]{meta='title="admin/customers.go"'}

</details>

### Save one section

Add :rust[`SaveSectionAction`]:go[`action.NewSaveSectionAction()`] to the footer to save the section on Edit independently of changes elsewhere in the form.

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/14]

::include[../../go/examples/shop/docs/forms/sections/admin/status.go#forms/sections/14]{meta='title="admin/orders.go"'}

### Edit one related record

Build the group's fields against the related model. The form loads the related record and saves its values alongside the parent. Validation errors include the relationship name so the user can distinguish similarly named fields.

::include[../../rust/examples/shop/docs/layouts/src/sections.rs#forms/sections/15]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/admin/customer.go#forms/sections/15]{meta='title="admin/orders.go"'}

## Tabs

`Tabs` shows one group at a time. A tab with validation errors carries a mark even when another tab is open.

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-1]{meta='title="src/admin/resources/products.rs" preview="A product’s form in three tabs, Details, Pricing and Specifications, open on Details with its name, slug, category and description."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/products.go#forms/sections/tabs-1]{meta='title="admin/products.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Tab | `tab`, `Tab::new`, `schema` | `Tab`, `NewTab`, `Schema` | Add a labelled tab and its components. |
| Arrangement | `vertical`, `without_container` | `Vertical`, `WithoutContainer` | Put tabs beside the content or omit the surrounding box. |
| Selection | `active_tab`, `persist_tab` | `ActiveTab`, `PersistTab` | Choose an initial position counting from one or remember the last selection. |
| Decoration | `icon`, `badge`, `badge_color` | `Icon`, `Badge`, `BadgeColor` | Add an icon, text badge or badge color. |
| Count | `badge_count` | `BadgeCount` | Show the number of related records. |

The `tab` query parameter selects a tab by its label's slug. A URL selection takes priority over a remembered tab.

<details>
<summary>Vertical tabs, initial selection and layout</summary>

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-2]

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-2]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-3]{meta='preview="Details and Pricing tabs open on Pricing, with Price 249.00."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-3]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-4]{meta='preview="Details and Pricing tabs without a surrounding box, open on the Name input holding Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-4]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-5]{meta='preview="Details and Pricing tabs with the Name label beside Aria Wireless Headphones."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-5]{meta='title="admin/products.go"'}

</details>

<details>
<summary>Badges, counts and visibility</summary>

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-6]{meta='preview="A Details tab with a Public badge above the product Name input."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-6]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-7]{meta='preview="A Details tab with a green Public badge above the product Name input."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/forms.go#forms/sections/tabs-7]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-8]{meta='preview="An Items tab with a badge of 2 above the order’s two item forms."'}

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/items.go#forms/sections/tabs-8]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/tabs.rs#forms/sections/tabs-9]

::include[../../go/examples/shop/docs/forms/sections/tabs/admin/orders.go#forms/sections/tabs-9]{meta='title="admin/orders.go"'}

</details>

## Wizard

Use `Wizard` to validate one step before opening the next.

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form as a wizard of three steps, Customer, Items and Review, on its first step with the customer and the shipping country."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/orders.go#forms/sections/wizard-1]{meta='title="admin/orders.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Step | `step`, `Step::new`, `schema` | `Step`, `NewStep`, `Schema` | Add a named step with fields. |
| Navigation | `skippable`, `skippable_on` | `Skippable`, `SkippableOn` | Allow jumping ahead everywhere or on one operation. |
| Start | `start_on_step` | `StartOnStep` | Choose a position counting from one when the URL omits `step`. |
| Labels | `submit_label`, `completed_icon` | `SubmitLabel`, `CompletedIcon` | Name the last button and mark finished steps. |
| Context | `description`, `icon` | `Description`, `Icon` | Explain a step beside its name. |
| Check | `after_validation` | `AfterValidation` | Run a hook after the step's rules pass. |

**Next** checks the current step without saving the record. Skipping bypasses intermediate checks. The final submission still validates the form and takes the user back to a step with errors.

<details>
<summary>Completion icons and a step check</summary>

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-2]{meta='preview="A two-step wizard open on Review with a Total of 378.00, its Customer step marked done with a circled check."'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/forms.go#forms/sections/wizard-2]{meta='title="admin/orders.go"'}

::include[../../rust/examples/shop/docs/layouts/src/sections/wizard.rs#forms/sections/wizard-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/sections/wizard/admin/shipping.go#forms/sections/wizard-3]{meta='title="admin/orders.go"'}

</details>
