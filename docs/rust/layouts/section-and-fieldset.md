---
title: "Section, Fieldset and Group"
description: Group typed fields and entries with headings, legends, visibility rules, saves of their own and the fields of one related record.
type: reference
related:
  - layouts/compose
  - layouts/grid-and-flex
  - layouts/tabs
  - forms/expressions
prerequisites:
  - forms
filament: Section
---

Use a `Section` for a heading and controls, a `Fieldset` for a legend or a `Group` to arrange fields without a frame.

## Usage

In `OrderResource::form`, split the work between **Order** and **Status**. The first section gives its fields two columns and lets notes take a full row. The second uses `OrderStatus` for a single column of buttons above the shipment date.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/1]{meta='title="src/admin/resources/orders.rs" preview="An order’s form in two sections: Order, with its fields in two columns, and Status, with the status as a column of buttons on Shipped and the shipped date."'}

**Binds to:** The child fields or entries. Grouping them leaves their values on `Order`, unless [`belongs_to` or `has_one`](#groupbelongs_to) gives the layout a related record. The resource uses `OrderPolicy` and makes the order number searchable.

**Compiles only on:** Children that implement the form or infolist component trait for the enclosing model.

At 48rem the [Flex row](grid-and-flex.md#flex-rows) puts **Status** beside **Order**. A top-level page section has its own card. Nested sections share the outer card, and modal forms omit that frame.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Construction](#new) | `new` | Heading, legend or no argument | Create a Section, Fieldset or Group. |
| [Children](#schema) | `schema` | Components | Append children. |
| [Description](#description) | `description` | Text | Explain the section. |
| [Heading icon](#icon) | `icon` | `Icon` | Identify the section. |
| [Heading aside](#aside) | `aside` | Flag | Place heading beside content. |
| [Compact spacing](#compact) | `compact` | Flag | Reduce section spacing. |
| [Secondary surface](#secondary) | `secondary` | Flag | Reduce section emphasis. |
| [Collapsing](#collapsible) | `collapsible` | Flag | Add a toggle. |
| [Initial collapse](#collapsed) | `collapsed` | Flag | Start folded. |
| [Remembered collapse](#persist_collapsed) | `persist_collapsed` | Flag | Keep the collapse choice. |
| [Header actions](#header_actions) | `header_actions` | `Actions<M>` or `InfolistActions<M>` | Place controls by the heading. |
| [Footer actions](#footer_actions) | `footer_actions` | Actions or section saves | Place controls below content. |
| [Borderless fieldset](#without_border) | `without_border` | Flag | Keep a legend without a border. |
| [Fixed aside](#without_grow) | `without_grow` | Flag | Keep Section or Group at aside width. |
| [Columns](#columns) | `columns` | `impl Into<Columns>` | Set a child grid. |
| [Inline labels](#inline_label) | `inline_label` | Flag | Inherit side labels. |
| [Grid placement](#column_span) | `column_span / column_span_full / column_start / column_order` | Fixed or responsive values | Place the layout. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for / visible_with` | Operation, expression, ability or record closure | Restrict the layout and children. |
| [Related record](#groupbelongs_to) | `belongs_to / has_one` on a Group or Fieldset | Typed relation | Edit one related record. |
| [Deferred entries](#lazy) | `lazy` | Flag | Load an infolist section when visible. |

Appearance and action settings on `Section` apply to the section itself. For options on individual fields, see [Field basics](../forms/field-basics.md).

## Construction

### Construction [#new]

Pass the heading to `Section::new` or the legend to `Fieldset::new`. `Group::new` takes no arguments.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.new).

### Children [#schema]

Call `schema` to append children to any of the three layouts. A tuple accepts up to 32 mixed components. Use a vector or array for components of one type.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.schema).

## Section appearance

These `Form<Customer>` variations use the same email and phone fields. Choose the treatment that suits the surrounding form.

### Description [#description]

`Section::description` explains why the shop needs contact details. The text sits between **Contact** and its inputs.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/2]{meta='preview="A Contact section with a description above Ethan Carter’s Email and Phone inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.description).

### Heading icon [#icon]

`Section::icon` places `halogen::Icon::Mail` before **Contact**. Keep the heading meaningful on its own.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/3]{meta='preview="A Contact section with a mail icon before its heading above Email and Phone inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.icon).

### Heading aside [#aside]

Use this section in the customer form's `components` tuple. `Section::aside` puts the heading and description beside the fields at 48rem of section width. Below that they sit above the fields.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/4]

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.aside).

### Compact spacing [#compact]

`Section::compact` reduces the padding around **Contact** and the gaps between its fields.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/5]{meta='preview="A Contact section with compact spacing around Ethan Carter’s Email and Phone inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.compact).

### Secondary surface [#secondary]

`Section::secondary` gives **Contact** an inset background. Use it for supporting information outside another card.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/6]{meta='preview="A Contact section on an inset surface containing Ethan Carter’s Email and Phone inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.secondary).

### Collapsing [#collapsible]

`Section::collapsible` adds a toggle and opens **Contact** by default. Folding the section leaves email and phone in the submission.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/7]{meta='preview="An expanded Contact section with a collapse button above Email and Phone inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsible).

### Initial collapse [#collapsed]

`Section::collapsed` starts with only the heading and toggle visible. If validation fails on email or phone, the section opens to reveal the error.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/8]{meta='preview="A collapsed Contact section showing only its heading and expand button, its Email and Phone fields folded away."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.collapsed).

### Remembered collapse [#persist_collapsed]

`Section::persist_collapsed` lets the browser remember the user's choice. Give sections distinct headings so each can keep its own state.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.persist_collapsed).

### Header actions [#header_actions]

In a form, `Section::header_actions` takes `Actions<M>`. The controls beside the heading act on the form's state. Each action checks access and handles its own input.

For a View page, pass `InfolistActions<M>`. Use `add::<A>()` for a resource action or `add_url` for a `UrlAction<M>`. The record determines which actions the user can see. See [infolist header actions](../../infolists/entry-basics.md#offer-a-link-or-action).

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.header_actions).

## Fieldsets and unframed groups

Place this fieldset in the customer form to give the two inputs a common legend. Email remains required and unique. Phone accepts up to 32 characters.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/9]{meta='preview="A Contact fieldset framing Ethan Carter’s Email and Phone inputs side by side under its legend."'}

### Borderless fieldset [#without_border]

`Fieldset::without_border` keeps **Contact** as the legend and removes the line around the fields.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/10]{meta='preview="A Contact legend above Email and Phone inputs without an enclosing fieldset border."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Fieldset.html#method.without_border).

When the group needs only a condition, use `Group`. This order form keeps the status selector visible. Selecting **Shipped** reveals the required shipment date.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/11]{meta='preview="A Shipped status select above a required Shipped at picker."'}

### Fixed aside [#without_grow]

Use `Section::without_grow` as in **Status**, or `Group::without_grow` for an unframed stack. In a `Flex` row either one reserves 20rem.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Group.html#method.without_grow).

## Columns and restrictions

### Columns [#columns]

A section inherits the form's grid and full-row spans. A fieldset fits up to two columns and a group starts with one. Calling `Section::columns` gives each child a span of one. These two inputs share a row when space allows.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/12]{meta='preview="A Contact section with Ethan Carter’s Email and Phone inputs in two columns."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.columns).

### Inline labels [#inline_label]

With `Section::inline_label`, each contact field puts its label beside the input at 24rem of field width. Narrower fields keep it above.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/13]{meta='preview="A Contact section with Email and Phone labels beside their inputs."'}

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.inline_label).

### Grid placement [#column_span]

`column_span` and `column_span_full` size the layout in its parent. `column_start` and `column_order` can vary with width. Keyboard navigation follows declaration order. See [Grid placement](grid-and-flex.md#grid-placement).

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.column_span).

### Visibility [#visibility]

Use `hidden_on` for an operation, `visible_when` or `hidden_when` for an expression and `visible_for` for an ability. Children inherit these conditions. The server skips hidden or denied fields when validating and writing. The layout disappears when no children remain visible.

In an infolist, combine `visible_for` with a `visible_with` closure over the record. If either check hides the layout, the server omits its entry values and header actions too. See [entry visibility](../../infolists/entry-basics.md#restrict-a-group-of-values).

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.visible_for).

## Section saves

### Footer actions [#footer_actions]

`Section::footer_actions` accepts form actions or a section save. To save the status independently on Edit, use this **Status** section in the order form. Import `SaveSectionAction` from `halogen::action`.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/14]

The resource checks update access. Only the submitted section's fields take part in validation and the write. An invalid total elsewhere in the form won't block a status change.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.footer_actions).

## Related records

### Related record [#groupbelongs_to]

A `Group` or a `Fieldset` edits one related record when it starts with `belongs_to` or `has_one`, the kind of the relation. `schema` then gives the closure a form of the related model, whose columns lay the fields out. This order form writes the order and the customer who placed it in one save.

::include[../../../rust/examples/shop/docs/layouts/src/section_and_fieldset.rs#layouts/section-and-fieldset/15]{meta='title="src/admin/resources/orders.rs"'}

The form treats the layout as one field named after the relation. The customer's email is at `customer.email` in the input, in a validation error and in a test, where `FieldPath::related` names it and `FormData::set_related` sets it. A condition on the layout hides the whole record, and a hidden one is neither validated nor written. `label` names the record in a conflict and in a fieldset's legend, which the relation's name does otherwise.

One transaction holds both writes, and the order of the two follows the foreign key:

| Relation | Without a related record | With one |
|---|---|---|
| `belongs_to` | Creates it before the form's record, whose foreign key takes its key and can be `NOT NULL` | Updates it when a field changed |
| `has_one` | Creates it after the form's record | Updates it when a field changed |

No save deletes the related record. Each write runs the related model's hooks and events, and `unique` checks the related table without counting the record itself.

Register the related model's resource, whose policy decides what the user can do. The page asks it first, so no save fails over the related record once the user has typed:

| The policy | The layout |
|---|---|
| Allows `update`, or `create` when there is no record yet | Takes input |
| Denies `update` and allows `view` | Shows the fields read-only |
| Denies both, or denies `create` when there is no record yet | Is left out, with its values |

An order can't do without a customer. A user who may not create one gets a `403` from the order's Create page and from its save.

A save names the related record that the user edited. When another save has given the order a different customer, nothing is written, and the form takes that customer's values.

Use the layout on a resource's own create and edit pages. A relation manager's form doesn't compile with one, and the boot refuses it in a simple resource, in a repeater's items and in a form that writes the same foreign key with another field. [A layout that can't edit its related record](../reference/boot-resources.md#a-layout-that-cant-edit-its-related-record) lists the messages.

To choose among existing records, use a [relationship select](../forms/relationship-select.md). To edit several records with their owner, use a [repeater of related records](../forms/repeater.md#repeaterhas_many).

[API](https://docs.rs/halogen/latest/halogen/form/struct.Group.html#method.belongs_to).

### Deferred entries [#lazy]

On an infolist, `Section::lazy` requests the section's entries when it scrolls into view. The prop `lazyEntries.<key>` uses the heading in kebab case. Choose distinct headings for deferred sections.

[API](https://docs.rs/halogen/latest/halogen/form/struct.Section.html#method.lazy).

## Testing

`the_status_saves_alone` acts as staff and sends only `Order::status` to the order's update route. `_section=1` selects a partial save. The test checks the redirect back to Edit and reads the stored status by ID.

::include[../../../rust/examples/shop/docs/layouts/tests/samples/section_and_fieldset.rs#layouts/section-and-fieldset/16]{meta='title="tests/orders.rs"'}

Use a browser test for the footer button and for sections that open on validation errors.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
