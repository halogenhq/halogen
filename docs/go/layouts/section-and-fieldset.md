---
title: "Section, Fieldset and Group"
description: Group fields and entries with headings, legends, visibility rules, saves of their own and the fields of one related record.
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

The order resource's form splits the work between **Order** and **Status**. The first section gives its fields two columns and lets the notes take a full row. The second shows the statuses as one column of buttons above the shipment date.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/orders.go#layouts/section-and-fieldset/1]{meta='title="admin/orders.go"'}

**Binds to:** nothing of its own. Its fields and entries keep writing and reading `models.Order`, unless a [`Relationship`](#groupbelongs_to) gives the layout a related record.

**Checked at boot:** each component inside, as the form checks it anywhere. The error names the layout, such as `the "Status" section`.

At 48rem the [Flex row](grid-and-flex.md#flex-rows) puts **Status** beside **Order**. A section at the top of a page has its own card. Sections inside another share its card, and a modal's form omits that frame.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Construction](#new) | `NewSection`, `NewFieldset`, `NewGroup` | Heading, legend or no argument | Create a Section, Fieldset or Group. |
| [Children](#schema) | `Schema` | `...form.Component` | Append children. |
| [Description](#description) | `Description` | Text, or a catalog's label | Explain the section. |
| [Heading icon](#icon) | `Icon` | `schema.Icon` | Identify the section. |
| [Heading aside](#aside) | `Aside` | None | Place the heading beside the content. |
| [Compact spacing](#compact) | `Compact` | None | Reduce the section's spacing. |
| [Secondary surface](#secondary) | `Secondary` | None | Reduce the section's emphasis. |
| [Collapsing](#collapsible) | `Collapsible` | None | Add a toggle. |
| [Initial collapse](#collapsed) | `Collapsed` | None | Start folded. |
| [Remembered collapse](#persist_collapsed) | `PersistCollapsed` | None | Keep the user's choice. |
| [Header actions](#header_actions) | `HeaderActions` | `...form.Action` | Place controls by the heading. |
| [Footer actions](#footer_actions) | `FooterActions` | `...form.Action` | Place controls or a save below the content. |
| [Borderless fieldset](#without_border) | `WithoutBorder` | None | Keep a legend without a border. |
| [Fixed aside](#without_grow) | `WithoutGrow` | None | Keep a Section or Group at an aside's width. |
| [Columns](#columns) | `Columns`, `ResponsiveColumns` | `int`, or `schema.Responsive[int]` | Set a child grid. |
| [Inline labels](#inline_label) | `InlineLabel` | None | Inherit side labels. |
| [Grid placement](#column_span) | `ColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `int` or responsive values | Place the layout. |
| [Visibility](#visibility) | `HiddenOn`, `VisibleWhen`, `HiddenWhen`, `VisibleFor`, `VisibleFunc` | Operation, expression, ability or a function over the record | Restrict the layout and its children. |
| [Related record](#groupbelongs_to) | `Group.Relationship`, `Fieldset.Relationship` | Pointer to a `has_one` or `belongs_to` relationship, and its fields | Edit one related record. |
| [Deferred entries](#lazy) | `Lazy` | None | Load an infolist's section once it shows. |

Appearance and actions belong to `Section` alone. For the options of each field, see [Field basics](../forms/field-basics.md).

## Construction

### Construction [#new]

Pass the heading to `NewSection` or the legend to `NewFieldset`. `NewGroup` takes no argument.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#NewSection).

### Children [#schema]

`Schema` appends children to any of the three layouts, fields, entries and other layouts alike.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Schema).

## Section appearance

These forms of a customer hold the same email and phone fields. Choose the treatment that suits the form around them.

### Description [#description]

`Section.Description` explains why the shop asks for contact details. The text sits between **Contact** and its inputs.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/2]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Description).

### Heading icon [#icon]

`Section.Icon` places `schema.IconMail` before **Contact**. Keep the heading meaningful on its own.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/3]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Icon).

### Heading aside [#aside]

`Section.Aside` puts the heading and the description beside the fields at 48rem of section width. Below that they sit above the fields.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/4]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Aside).

### Compact spacing [#compact]

`Section.Compact` reduces the padding around **Contact** and the gaps between its fields.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/5]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Compact).

### Secondary surface [#secondary]

`Section.Secondary` gives **Contact** an inset background. Use it for supporting information outside another card.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/6]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Secondary).

### Collapsing [#collapsible]

`Section.Collapsible` adds a toggle and opens **Contact** by default. A folded section still submits the email and the phone.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/7]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Collapsible).

### Initial collapse [#collapsed]

`Section.Collapsed` starts with the heading and the toggle alone. When the email or the phone fails validation, the section opens to show the error.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/8]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Collapsed).

### Remembered collapse [#persist_collapsed]

`Section.PersistCollapsed` lets the browser remember the user's choice. Give sections distinct headings so that each keeps its own state.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.PersistCollapsed).

### Header actions [#header_actions]

In a form, `Section.HeaderActions` takes the form's actions. The controls beside the heading act on the form's state, and each checks access and handles its own input.

On a View page, the section takes the resource's record actions, and each record decides which the user sees. See [infolist header actions](../infolists/entry-basics.md#sectionheader_actions).

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.HeaderActions).

## Fieldsets and unframed groups

This fieldset gives the two inputs a common legend. The email stays required and unique, and the phone accepts up to 32 characters.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/9]{meta='title="admin/customers.go"'}

### Borderless fieldset [#without_border]

`Fieldset.WithoutBorder` keeps **Contact** as the legend and removes the line around the fields.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/10]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Fieldset.WithoutBorder).

When the fields need only a condition, use a `Group`. This order form keeps the status on the page, and choosing **Shipped** reveals the required shipment date.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/11]{meta='title="admin/orders.go"'}

### Fixed aside [#without_grow]

Use `Section.WithoutGrow` as **Status** does, or `Group.WithoutGrow` for a stack without a frame. In a `Flex` row either one reserves 20rem.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Group.WithoutGrow).

## Columns and restrictions

### Columns [#columns]

A section inherits the form's grid, where each child takes the whole row. A fieldset fits up to two columns and a group starts with one. `Section.Columns` gives each child one column of its own grid. These two inputs share a row where space allows.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/12]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Columns).

### Inline labels [#inline_label]

With `Section.InlineLabel`, each field puts its label beside the input at 24rem of field width. A narrower field keeps it above.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/forms.go#layouts/section-and-fieldset/13]{meta='title="admin/customers.go"'}

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.InlineLabel).

### Grid placement [#column_span]

`ColumnSpan` and `ColumnSpanFull` size the layout in its parent. `ResponsiveColumnSpan`, `ColumnStart` and `ColumnOrder` follow the container's width. Keyboard navigation follows the order of the code. See [Grid placement](grid-and-flex.md#grid-placement).

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.ColumnSpan).

### Visibility [#visibility]

Use `HiddenOn` for an operation, `VisibleWhen` or `HiddenWhen` for an expression and `VisibleFor` for an ability. The children inherit these conditions, and the server neither validates nor writes a field that they hide. The layout disappears when no child shows.

In an infolist, combine `VisibleFor` with `VisibleFunc`, a function over the record. When either hides the layout, the server leaves out its entries' values and its header's actions too. See [entry visibility](../infolists/entry-basics.md#sectionvisible_with).

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.VisibleFor).

## Section saves

### Footer actions [#footer_actions]

`Section.FooterActions` takes form actions, or the save of the section alone. This form of an order saves the status on its own from the edit page.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/status.go#layouts/section-and-fieldset/14]{meta='title="admin/orders.go"'}

The resource's `Update` still decides. The save validates and writes the section's fields alone, so an invalid total elsewhere in the form doesn't stop a change of status.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.FooterActions).

## Related records

### Related record [#groupbelongs_to]

`Group.Relationship` and `Fieldset.Relationship` make the layout edit one related record, of a `belongs_to` or a `has_one` relationship. The second argument receives the related model and returns its fields. This order form writes the order and the customer who placed it in one save.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/admin/customer.go#layouts/section-and-fieldset/15]{meta='title="admin/orders.go"'}

The form treats the layout as one field named after the relationship. The customer's email is at `customer.email` in the input, in a validation error and in a test. A condition on the layout hides the whole record, and a hidden one is neither validated nor written.

One transaction holds both writes, and the order of the two follows the foreign key:

| Relationship | Without a related record | With one |
|---|---|---|
| `belongs_to` | Creates it before the form's record, whose foreign key takes its key and can be `NOT NULL` | Updates it when a field changed |
| `has_one` | Creates it after the form's record | Updates it when a field changed |

No save deletes the related record. Each write runs the related model's hooks and events, and `Unique` checks the related table without counting the record itself.

Register the related model's resource, whose policy decides what the user can do. The page asks it first, so no save fails over the related record once the user has typed:

| The policy | The layout |
|---|---|
| Allows `Update`, or `Create` when there is no record yet | Takes input |
| Denies `Update` and allows `View` | Shows the fields read-only |
| Denies both, or denies `Create` when there is no record yet | Is left out, with its values |

A save names the related record that the user edited. When another save has given the order a different customer, nothing is written, and the form takes that customer's values.

Use the layout on a resource's own create and edit pages. The boot refuses it in a simple resource, a relation manager and the items of a repeater, and in a form that writes the same foreign key with another field:

```text
halogen: the admin panel's orders resource: its form edits the customer relationship's record and writes its foreign key customer_id too, which would relate another record: keep the layout or the field
```

Give a simple resource create and edit pages of its own, or edit the record in its own resource. To choose among existing records, use a [relationship select](../forms/relationship-select.md). To edit several records with their owner, use a [repeater of related records](../forms/repeater.md#repeaterhas_many).

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Group.Relationship).

### Deferred entries [#lazy]

On an infolist, `Section.Lazy` requests the section's entries when it scrolls into view. The prop `lazyEntries.<key>` takes the heading in kebab case, so give the deferred sections distinct headings.

[API](https://pkg.go.dev/halogenhq.dev/halogen/form#Section.Lazy).

## Testing

`TestTheStatusSavesAlone` acts as a member of the staff and sends the status alone to the order's update route. `_section=1` marks the save of one section. The test checks the redirect and reads the stored status.

::include[../../../go/examples/shop/docs/layouts/section-and-fieldset/tests/orders_test.go#layouts/section-and-fieldset/16]{meta='title="tests/orders_test.go"'}

Use a browser test for the footer's button and for a section that opens on a validation error.

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
