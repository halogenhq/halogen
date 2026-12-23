---
title: Layout
description: Arrange fields in columns, put a sidebar beside them and add notes between them.
type: reference
related:
  - forms/sections
  - forms/fields
  - forms/conditional-fields
  - infolists/entries
---

## Introduction

By default, each field of a form takes a full row. To put fields side by side, place them in a `Grid`:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-1]{meta='title="src/admin/resources/customers.rs" preview="Name across the full row, with Email and Phone side by side below it."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/customers.go#forms/layout/grid-and-flex-1]{meta='title="admin/customers.go"'}

A grid is a layout. It changes where fields appear, and never what is saved. You add its fields with :rust[`schema`]:go[`Schema`], and you may place one layout inside another.

This page covers grids, rows and the notes you may add between fields. For fields under a heading, in tabs or in steps, see [sections, tabs and wizards](sections.md). An [infolist](../infolists/entries.md) uses the same layouts.

## Choosing the number of columns [#grid-and-flex]

A grid has two columns unless you choose another number with :rust[`columns`]:go[`Columns`]. You may also call this method on the form. A field of the form still takes the full row until you give it a [column span](fields.md#arranging-fields-in-columns):

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-2]{meta='title="src/admin/resources/orders.rs" preview="Number and Total side by side, Shipping country below them, and a Notes textarea across the full row."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-2]{meta='title="admin/orders.go"'}

The number is a maximum. If the form is too narrow for three columns, Halogen shows two, and one on a phone.

### Adapting to the available width [#container-sizes]

You may choose the number of columns for each width yourself. Start with the narrowest form, then add a :rust[`ContainerSize`]:go[`schema.ContainerSize`] from which the number changes. Pass the result to :rust[`columns`]:go[`ResponsiveColumns`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-3]{meta='title="src/admin/resources/customers.rs" preview="Name, Email, Phone and Country side by side in one row of four columns."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-3]{meta='title="admin/customers.go"'}

This grid has one column at first, two from 24rem and four from 36rem. The width is that of the space around the grid, not of the window. This means a form in a narrow modal uses fewer columns than the same form on a full page.

The sizes are:

| Size | Width | Size | Width |
|---|---|---|---|
| `xs` | 20rem | `3xl` | 48rem |
| `sm` | 24rem | `4xl` | 56rem |
| `md` | 28rem | `5xl` | 64rem |
| `lg` | 32rem | `6xl` | 72rem |
| `xl` | 36rem | `7xl` | 80rem |
| `2xl` | 42rem | | |

:::rust
In code, write the number last, as in `ContainerSize::Sm` and `ContainerSize::Xl3`.
:::

:::go
In code, they are constants such as `schema.ContainerSizeSM` and `schema.ContainerSize3XL`.
:::

### Placing a layout in a grid

A layout may take several columns of the grid around it, as a field does. The :rust[`column_span`, `column_start` and `column_order`]:go[`ColumnSpan`, `ColumnSpanFull`, `ColumnStart` and `ColumnOrder`] methods work the same way as [on a field](fields.md#arranging-fields-in-columns). For a span that changes with the width, :rust[pass a `Responsive` value to `column_span`]:go[use `ResponsiveColumnSpan`].

## Putting a sidebar beside the form

A `Flex` puts its children side by side and lets them share the row. In this example, a small section with the status sits beside the details:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-4]{meta='title="src/admin/resources/products.rs" preview="A Details section with the name and price beside a Status section with Featured on."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-4]{meta='title="admin/products.go"'}

The :rust[`from`]:go[`From`] method sets the width from which the row is used. Below it, the children are stacked. If you leave it out, they stay side by side on every screen.

The :rust[`without_grow`]:go[`WithoutGrow`] method keeps a section or a group at a fixed width, and the others take the rest. On a full page, `3xl` is a good width for a form with a sidebar.

## Grouping fields

A `Group` puts fields together without drawing anything around them. You may use it to stack several sections on one side of a `Flex`, or to give several fields [one condition](conditional-fields.md#showing-several-fields-together).

A group has one column. You may give it more with :rust[`columns`]:go[`Columns`]. Its fields may also belong to a [related record](sections.md#edit-one-related-record), such as the customer of an order.

## Joining inputs under one label [#fused-group]

Some values read as one, such as a region and its country. A `FusedGroup` joins their inputs into one box with a single label:

::include[../../rust/examples/shop/docs/layouts/src/layout/fused_group.rs#forms/layout/fused-group-1]{meta='title="src/admin/resources/customers.rs" preview="California and United States joined in one box under the label Region and country."'}

::include[../../go/examples/shop/docs/forms/layout/fused-group/admin/customers.go#forms/layout/fused-group-1]{meta='title="admin/customers.go"'}

Each input takes an equal part of the box. To make one wider, choose the number of parts with :rust[`columns`]:go[`Columns`] and give the input a :rust[`column_span`]:go[`ColumnSpan`].

Each field keeps its own rules, and any errors appear together below the box. Screen readers still read each field's own label. If the box is too narrow, the inputs are stacked.

## Placing labels beside the inputs

By default, a label sits above its input. The :rust[`inline_label`]:go[`InlineLabel`] method moves every label of a layout to the side:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels to the left of their inputs."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-5]{meta='title="admin/customers.go"'}

You may call it on a grid, a group, a section, a fieldset or tabs. On a narrow screen, the labels move back above their inputs. To move one label only, call it [on the field](fields.md#placing-the-label-beside-the-input).

## Choosing the width of the form [#limiting-the-width-of-the-form]

A form is up to 48 rem wide. It takes the whole page if its sections sit side by side, or if a section has its title beside its fields. A section that holds only repeaters, builders or editors takes the whole page too.

If your form only has a few short fields, you may make it narrower using :rust[`max_width`]:go[`MaxWidth`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-6]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-6]{meta='title="admin/customers.go"'}

To fill the page with any form, use :rust[`Width::Full`]:go[`schema.WidthFull`].

## Listing the sections of a long form

If a form has many [sections](sections.md), you may show links to them above the form using :rust[`table_of_contents`]:go[`TableOfContents`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-7]{meta='title="src/admin/resources/products.rs" preview="Links to Details and Inventory above the two sections of a product form."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-7]{meta='title="admin/products.go"'}

The links stay at the top while someone scrolls, and the current section is highlighted. If the sections sit side by side in a `Flex`, the links are hidden.

## Showing or hiding a layout

You may hide a layout on a page using :rust[`hidden_on`]:go[`HiddenOn`], and show it only to some users using :rust[`visible_for`]:go[`VisibleFor`]. In this example, the cost and the sale price aren't on the create page. On the edit page, only those who may see the cost see them:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/visibility]{meta='title="admin/products.go"'}

Halogen neither validates nor saves these fields while they're hidden, even if someone sends a value for them. If a column must have a value, keep its field on the create page.

To decide from the values in the form, use :rust[`visible_when` or `hidden_when`]:go[`VisibleWhen` or `HiddenWhen`] with a [condition](conditional-fields.md#showing-several-fields-together). A field may then [keep its value](conditional-fields.md#keeping-the-value-of-a-hidden-field) while it's hidden. In an infolist, you may also decide from the record itself, using :rust[`visible_with`]:go[`VisibleFunc`]. See [entries](../infolists/entries.md) for an example. :go[A form can't use `VisibleFunc`, and the panel doesn't start if it does.]

## Showing a callout

You may need to tell your team something before they save. A callout shows a note between the fields, and its :rust[`status`]:go[`Status`] sets the color and the icon:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-4]{meta='title="src/admin/resources/orders.rs" preview="An amber callout headed Check the shipping address, with a line about confirming the ZIP code."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-4]{meta='title="admin/orders.go"'}

The :rust[`description`]:go[`Description`] is optional. Without a status, a callout is gray and has no icon. Screen readers announce the status too.

To show a callout only when it matters, give it a [condition](conditional-fields.md#comparing-numbers-and-dates). It never saves anything.

### Changing the icon and color

If no status fits, choose an icon and a color of your own using :rust[`icon`]:go[`Icon`] and :rust[`color`]:go[`Color`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-5]{meta='title="src/admin/resources/orders.rs" preview="A green Gift order callout with a gift icon."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-5]{meta='title="admin/orders.go"'}

You may use them with a status too. They then replace the ones it gives.

### Adding an action to a callout

A callout may hold the [form actions](form-actions.md) that help with its message. Place them below the text using :rust[`footer_actions`]:go[`FooterActions`]. This one copies the number from the field below it:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-7]{meta='title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button below its heading, above the Number input."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-7]{meta='title="admin/orders.go"'}

Or, place them at the end of the heading's row using :rust[`control_actions`]:go[`ControlActions`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-8]{meta='title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button at the end of its heading row, above the Number input."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-8]{meta='title="admin/orders.go"'}

## Explaining an empty list

If a list starts empty, you may say what belongs in it using an `EmptyState`. This one disappears once the customer has an address:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-9]{meta='title="src/admin/resources/customers.rs" preview="An empty Addresses repeater above a No address yet panel with a map pin."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/customers.go#forms/layout/content-9]{meta='title="admin/customers.go"'}

The :rust[`description` and `icon`]:go[`Description` and `Icon`] are optional.

## Adding text

For a short note between two fields, use :rust[`prime::Text`]:go[`form.NewText`]. It's muted unless you set a :rust[`color`]:go[`Color`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-10]{meta='title="src/admin/resources/orders.rs" preview="A line of blue text saying where refunds go."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-10]{meta='title="admin/orders.go"'}

For several points, use :rust[`prime::UnorderedList`]:go[`form.NewUnorderedList`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-12]{meta='title="src/admin/resources/orders.rs" preview="A bulleted list of two packing steps."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-12]{meta='title="admin/orders.go"'}

If the note is about one field, prefer its [helper text](fields.md#helping-your-team-fill-in-a-field).

## Adding an icon or an image

You may place an icon using :rust[`prime::Icon`]:go[`form.NewIcon`]. If it means something, say what with a :rust[`label`]:go[`Label`], which appears on hover and is read by screen readers:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-11]{meta='title="src/admin/resources/orders.rs" preview="An amber lock icon."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-11]{meta='title="admin/orders.go"'}

Without a label, screen readers skip the icon.

For an image, pass its URL and a text that describes it to :rust[`prime::Image::new`]:go[`form.NewImage`]. If the image only decorates the page, use :rust[`prime::Image::decorative`]:go[`form.NewDecorativeImage`] instead:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/image]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/image]{meta='title="admin/products.go"'}

An image fills its column by default. The :rust[`width`]:go[`Width`] and :rust[`height`]:go[`Height`] methods set its size in pixels. If you only set the width, the height follows. If you only set the height, the image still fills its column and may look stretched, so set both.

## Available methods

These methods arrange fields. The form, a grid, a group and a fused group have most of them:

| Option | Rust | Go | Does |
|---|---|---|---|
| Fields | `components`, `schema` | `form.New`, `Schema` | Add fields to the form or to a layout. |
| Grid | `Grid::new` | `NewGrid` | Place fields in columns. |
| Row | `Flex::new`, `from` | `NewFlex`, `From` | Place children side by side, from a width. |
| Group | `Group::new` | `NewGroup` | Keep fields together without a border. |
| Joined inputs | `FusedGroup::new` | `NewFusedGroup` | Join inputs under one label. |
| Columns | `columns`, `Responsive::new` | `Columns`, `ResponsiveColumns` | Set the number of columns, or one for each width. |
| Fixed width | `without_grow` | `WithoutGrow` | Keep a section or group narrow in a row. |
| Labels | `inline_label` | `InlineLabel` | Place labels beside the inputs. |
| Form width | `max_width` | `MaxWidth` | Set the width of the form. |
| Links | `table_of_contents` | `TableOfContents` | List the sections above the form. |
| Position | `column_span`, `column_span_full`, `column_start`, `column_order` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | Place a layout in the grid around it. |
| Pages | `hidden_on` | `HiddenOn` | Hide a layout on a page. |
| Condition | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | Show or hide a layout from the form's values. |
| Access | `visible_for` | `VisibleFor` | Show a layout to those with an ability. |
| Record | `visible_with` | `VisibleFunc` | Decide from the record, in an infolist. |

These add something to read between the fields:

| Option | Rust | Go | Does |
|---|---|---|---|
| Callout | `Callout::new`, `description` | `NewCallout`, `Description` | Show a note. |
| Callout's look | `status`, `icon`, `color` | `Status`, `Icon`, `Color` | Set its color and icon. |
| Callout's actions | `footer_actions`, `control_actions` | `FooterActions`, `ControlActions` | Add actions below or beside the heading. |
| Empty list | `EmptyState::new`, `description`, `icon` | `NewEmptyState`, `Description`, `Icon` | Explain what is missing. |
| Text | `prime::Text::new`, `color` | `NewText`, `Color` | Show a line of text. |
| List | `prime::UnorderedList::new` | `NewUnorderedList` | Show several points. |
| Icon | `prime::Icon::new`, `label`, `color` | `NewIcon`, `Label`, `Color` | Show an icon and what it means. |
| Image | `prime::Image::new`, `decorative` | `NewImage`, `NewDecorativeImage` | Show an image. |
| Image size | `width`, `height` | `Width`, `Height` | Set its size in pixels. |
