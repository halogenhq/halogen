---
title: Layout
description: Arrange fields in columns, put a sidebar beside them and add notes between them.
---

## Introduction

By default, each field of a form takes a full row. To put fields side by side, place them in a `Grid`:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-1]{meta='title="src/admin/resources/customers.rs" preview="Name across the full row, with Email and Phone side by side below it."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/resource.go#forms/layout/grid-and-flex-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Forms/Layout/CustomerResource.php#forms/layout/grid-and-flex-1]{meta='title="app/Admin/CustomerResource.php"'}

A grid is a layout. It changes where fields appear, and never what is saved. You add its fields with :rust[`schema`]:go[`Schema`]:php[`schema`], and you may place one layout inside another.

This page covers grids, rows and the notes you may add between fields. For fields under a heading, in tabs or in steps, see [sections, tabs and wizards](sections.md). An [infolist](../infolists/entries.md) uses the same layouts.

## Choosing the number of columns [#grid-and-flex]

By default, a grid has two columns. You may choose another number using :rust[`columns`]:go[`Columns`]:php[`columns`]. The form has this method too, but its fields still take the full row until you give them a [column span](fields.md#arranging-fields-in-columns):

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-2]{meta='title="src/admin/resources/orders.rs" preview="Number and Total side by side, Shipping country below them, and a Notes textarea across the full row."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-2]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/compose-2]{meta='title="app/Admin/OrderResource.php"'}

The number is a maximum. If the form is too narrow for three columns, it shows two, and one on a phone.

### Adapting to the available width [#container-sizes]

You may choose the number of columns for each width yourself. Start with the narrowest form, then add :rust[a `ContainerSize`]:go[a `schema.ContainerSize`]:php[a size] from which the number changes. Pass :rust[the result to `columns`]:go[the result to `ResponsiveColumns`]:php[them to `columns` as an array]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-3]{meta='title="src/admin/resources/customers.rs" preview="Name, Email, Phone and Country side by side in one row of four columns."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/compose-3]{meta='title="app/Admin/CustomerResource.php"'}

This form has one column at first, two from 24rem and four from 36rem. The width is that of the space around the grid, not of the window, so a form in a narrow modal has fewer columns than on a full page.

These are the sizes:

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

:::php
In the array, use the names above and `default` for the narrowest form. Methods that take one size, such as `from`, take a case of `ContainerSize`, such as `ContainerSize::Sm` or `ContainerSize::ThreeXl`.
:::

### Placing a layout in a grid

A layout may take several columns of the grid around it, as a field does. The :rust[`column_span`, `column_start` and `column_order`]:go[`ColumnSpan`, `ColumnSpanFull`, `ColumnStart` and `ColumnOrder`]:php[`columnSpan`, `columnSpanFull`, `columnStart` and `columnOrder`] methods work as they do [on a field](fields.md#arranging-fields-in-columns). For a span that changes with the width, :rust[pass a `Responsive` value to `column_span`]:go[use `ResponsiveColumnSpan`]:php[pass such an array to `columnSpan`].

## Putting a sidebar beside the form

A `Flex` puts its children in one row. In this example, a small section with the status sits beside the details:

::include[../../rust/examples/shop/docs/layouts/src/layout/grid_and_flex.rs#forms/layout/grid-and-flex-4]{meta='title="src/admin/resources/products.rs" preview="A Details section with the name and price beside a Status section with Featured on."'}

::include[../../go/examples/shop/docs/forms/layout/grid-and-flex/admin/products.go#forms/layout/grid-and-flex-4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/grid-and-flex-4]{meta='title="app/Admin/ProductResource.php"'}

The :rust[`from`]:go[`From`]:php[`from`] method sets the width from which the children share a row. Below it, they are stacked. If you leave it out, they stay side by side on every screen.

By default, the children share the row equally. The :rust[`without_grow`]:go[`WithoutGrow`]:php[`withoutGrow`] method keeps a section or a group at 20rem, and the others take the rest. On a full page, `3xl` is a good width for a form with a sidebar.

## Grouping fields

A `Group` keeps fields together without drawing anything around them. You may use it to stack several sections on one side of a `Flex`, or to give several fields [one condition](conditional-fields.md#showing-several-fields-together).

A group has one column, and you may give it more using :rust[`columns`]:go[`Columns`]:php[`columns`]. Its fields may also belong to a [related record](sections.md#edit-one-related-record), such as the customer of an order.

## Joining inputs under one label [#fused-group]

Some values read as one, such as a region and its country. A `FusedGroup` joins their inputs into one box with a single label:

::include[../../rust/examples/shop/docs/layouts/src/layout/fused_group.rs#forms/layout/fused-group-1]{meta='title="src/admin/resources/customers.rs" preview="California and United States joined in one box under the label Region and country."'}

::include[../../go/examples/shop/docs/forms/layout/fused-group/admin/customers.go#forms/layout/fused-group-1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/fused-group-1]{meta='title="app/Admin/CustomerResource.php"'}

Each input takes an equal part of the box. To make one wider, set the number of parts using :rust[`columns`]:go[`Columns`]:php[`columns`], then give the input a :rust[`column_span`]:go[`ColumnSpan`]:php[`columnSpan`].

Each field keeps its own rules, and any errors appear together below the box. Screen readers still read each field's own label. If the box is too narrow, the inputs are stacked.

## Placing labels beside the inputs

By default, a label sits above its input. The :rust[`inline_label`]:go[`InlineLabel`]:php[`inlineLabel`] method moves every label of a layout beside its input:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-5]{meta='title="src/admin/resources/customers.rs" preview="A Contact section with the Email and Phone labels to the left of their inputs."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-5]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/compose-5]{meta='title="app/Admin/CustomerResource.php"'}

You may call it on a grid, a group, a section, a fieldset or tabs. On a narrow screen, the labels move back above. To move one label only, call it [on the field](fields.md#placing-the-label-beside-the-input).

## Choosing the width of the form [#limiting-the-width-of-the-form]

By default, a form is up to 48rem wide. It takes the whole page in two cases: when its sections sit side by side, and when a section has its heading beside its fields. A section that holds only repeaters, builders or editors takes the whole page too.

If your form only has a few short fields, you may make it narrower using :rust[`max_width`]:go[`MaxWidth`]:php[`maxWidth`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-6]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-6]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/compose-6]{meta='title="app/Admin/CustomerResource.php"'}

To always fill the page, pass :rust[`Width::Full`]:go[`schema.WidthFull`]:php[`Width::Full`].

## Listing the sections of a long form

If a form has many [sections](sections.md), you may show links to them above the form using :rust[`table_of_contents`]:go[`TableOfContents`]:php[`tableOfContents`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/compose-7]{meta='title="src/admin/resources/products.rs" preview="Links to Details and Inventory above the two sections of a product form."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/compose-7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/compose-7]{meta='title="app/Admin/ProductResource.php"'}

The links stay at the top as someone scrolls, and the current section is highlighted. If the sections sit side by side in a `Flex`, the links are hidden.

## Showing or hiding a layout

You may hide a layout on a page using :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`], and show it only to some users using :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. In this example, the cost and the sale price aren't on the create page. On the edit page, only users who may see the cost see them:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/visibility]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/visibility]{meta='title="app/Admin/ProductResource.php"'}

Hidden fields are neither validated nor saved, even if a request sends a value for them. If a column needs a value, keep its field on the create page.

To show a layout depending on the values in the form, give it a [condition](conditional-fields.md#showing-several-fields-together) using :rust[`visible_when` or `hidden_when`]:go[`VisibleWhen` or `HiddenWhen`]:php[`visibleWhen` or `hiddenWhen`].

An [infolist](../infolists/entries.md) takes the same conditions, and there they read the record. You may also decide in your own code, using :rust[`visible_with`]:go[`VisibleFunc`]:php[`visibleUsing`]. A form can't use this method.:go[ If it does, the panel doesn't start.]:php[ If it does, the panel doesn't start.]

A [callout](#showing-a-callout), a text and the other content on this page have all of these methods too.

## Locking a layout

Sometimes a whole part of the form should stay as it is. You may disable every field of a layout while a [condition](conditional-fields.md) holds, using :rust[`disabled_when`]:go[`DisabledWhen`]:php[`disabledWhen`]. In this example, nobody can change how an order ships once it has left:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/lock]{meta='title="src/admin/resources/orders.rs" preview="A Shipped status above a Shipping section whose Shipping method and Gift wrap are disabled."'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/lock]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/lock]{meta='title="app/Admin/OrderResource.php"'}

To let only some users change the fields, pass an ability to :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`]. Everyone else reads the values. Here only users who may see the cost of a product may change its prices:

::include[../../rust/examples/shop/docs/layouts/src/layout/compose.rs#forms/layout/lock-for-users]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/layout/compose/admin/products.go#forms/layout/lock-for-users]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/lock-for-users]{meta='title="app/Admin/ProductResource.php"'}

Halogen neither validates nor saves a locked field, even if a request sends a value for it. If a field inside has a lock of its own, both must let the user change it. If the layout edits [one related record](sections.md#edit-one-related-record), that record stays as it is.

An infolist has nothing to lock, so it can't use these methods.

## Showing a callout

You may need to tell your team something before they save. A callout shows a note between the fields, and its :rust[`status`]:go[`Status`]:php[`status`] sets the color and the icon:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-4]{meta='title="src/admin/resources/orders.rs" preview="An amber callout headed Check the shipping address, with a line about confirming the ZIP code."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-4]{meta='title="app/Admin/OrderResource.php"'}

The :rust[`description`]:go[`Description`]:php[`description`] is optional. Without a status, a callout is gray and has no icon. Screen readers announce the status too.

To show a callout only when it matters, give it a [condition](conditional-fields.md#comparing-numbers-and-dates). If it only concerns some users, pass an ability to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`].

You may also place a callout, or any other content on this page, between the entries of an infolist, but without form actions.

### Changing the icon and color

If no status fits, you may choose an icon and a color of your own using :rust[`icon`]:go[`Icon`]:php[`icon`] and :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-5]{meta='title="src/admin/resources/orders.rs" preview="A green Gift order callout with a gift icon."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-5]{meta='title="app/Admin/OrderResource.php"'}

If you also set a status, your icon and color replace the ones it gives.

### Adding an action to a callout

A callout may hold the [form actions](form-actions.md) that help with its message. Place them below the text using :rust[`footer_actions`]:go[`FooterActions`]:php[`footerActions`]. This one copies the number from the field below:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-7]{meta='title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button below its heading, above the Number input."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-7]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-7]{meta='title="app/Admin/OrderResource.php"'}

To place them at the end of the heading's row instead, use :rust[`control_actions`]:go[`ControlActions`]:php[`controlActions`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-8]{meta='title="src/admin/resources/orders.rs" preview="A Gift order callout with a Copy number button at the end of its heading row, above the Number input."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-8]{meta='title="app/Admin/OrderResource.php"'}

## Explaining an empty list

If a list starts empty, you may say what belongs in it using an `EmptyState`. In this example, a condition hides it once the customer has an address:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-9]{meta='title="src/admin/resources/customers.rs" preview="An empty Addresses repeater above a No address yet panel with a map pin."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/customers.go#forms/layout/content-9]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-9]{meta='title="app/Admin/CustomerResource.php"'}

The :rust[`description` and `icon`]:go[`Description` and `Icon`]:php[`description` and `icon`] are optional.

## Adding text

For a short note between two fields, use :rust[`prime::Text`]:go[`form.NewText`]:php[`Text::make`]. It's muted unless you set a :rust[`color`]:go[`Color`]:php[`color`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-10]{meta='title="src/admin/resources/orders.rs" preview="A line of blue text saying where refunds go."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-10]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-10]{meta='title="app/Admin/OrderResource.php"'}

For several points, use :rust[`prime::UnorderedList`]:go[`form.NewUnorderedList`]:php[`UnorderedList::make`]:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-12]{meta='title="src/admin/resources/orders.rs" preview="A bulleted list of two packing steps."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-12]{meta='title="app/Admin/OrderResource.php"'}

If the note is about one field, prefer its [helper text](fields.md#helping-your-team-fill-in-a-field).

## Adding an icon or an image

You may place an icon using :rust[`prime::Icon`]:go[`form.NewIcon`]:php[`Halogen\Form\Icon`]. If it means something, say what with a :rust[`label`]:go[`Label`]:php[`label`]. The label appears when someone points at the icon, and screen readers read it:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/content-11]{meta='title="src/admin/resources/orders.rs" preview="An amber lock icon."'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/content-11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/content-11]{meta='title="app/Admin/OrderResource.php"'}

Without a label, screen readers skip the icon.

:::php
This class and the enum of the icons are both named `Icon`. The example imports the first one with `use Halogen\Form\Icon as IconNote`.
:::

For an image, pass its URL and a text that describes it to :rust[`prime::Image::new`]:go[`form.NewImage`]:php[`Image::make`]. If the image only decorates the page, use :rust[`prime::Image::decorative`]:go[`form.NewDecorativeImage`]:php[`Image::decorative`] instead:

::include[../../rust/examples/shop/docs/layouts/src/layout/content.rs#forms/layout/image]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/layout/content/admin/callouts.go#forms/layout/image]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/layout.php#forms/layout/image]{meta='title="app/Admin/ProductResource.php"'}

By default, an image fills its column. The :rust[`width`]:go[`Width`]:php[`width`] and :rust[`height`]:go[`Height`]:php[`height`] methods set its size in pixels. If you only set the width, the height follows. If you only set the height, the image still fills its column and may look stretched, so set both.

## Available methods

These methods arrange fields. The form, a grid, a group and a fused group have most of them:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Fields | `components`, `schema` | `form.New`, `Schema` | `Form::make`, `schema` | Add fields to the form or to a layout. |
| Grid | `Grid::new` | `NewGrid` | `Grid::make` | Place fields in columns. |
| Row | `Flex::new`, `from` | `NewFlex`, `From` | `Flex::make`, `from` | Place children side by side, from a width. |
| Group | `Group::new` | `NewGroup` | `Group::make` | Keep fields together without a border. |
| Joined inputs | `FusedGroup::new` | `NewFusedGroup` | `FusedGroup::make` | Join inputs under one label. |
| Columns | `columns`, `Responsive::new` | `Columns`, `ResponsiveColumns` | `columns` | Set the number of columns, or one for each width. |
| Fixed width | `without_grow` | `WithoutGrow` | `withoutGrow` | Keep a section or group narrow in a row. |
| Labels | `inline_label` | `InlineLabel` | `inlineLabel` | Place labels beside the inputs. |
| Form width | `max_width` | `MaxWidth` | `maxWidth` | Set the width of the form. |
| Links | `table_of_contents` | `TableOfContents` | `tableOfContents` | List the sections above the form. |
| Position | `column_span`, `column_span_full`, `column_start`, `column_order` | `ColumnSpan`, `ResponsiveColumnSpan`, `ColumnSpanFull`, `ColumnStart`, `ColumnOrder` | `columnSpan`, `columnSpanFull`, `columnStart`, `columnOrder` | Place a layout in the grid around it. |
| Pages | `hidden_on` | `HiddenOn` | `hiddenOn` | Hide a layout on a page. |
| Condition | `visible_when`, `hidden_when` | `VisibleWhen`, `HiddenWhen` | `visibleWhen`, `hiddenWhen` | Show or hide a layout from the form's values, or an infolist's record. |
| Access | `visible_for`, `editable_for` | `VisibleFor`, `EditableFor` | `visibleFor`, `editableFor` | Show a layout, or let its fields change, to those with an ability. |
| Locking | `disabled_when` | `DisabledWhen` | `disabledWhen` | Disable the fields of a layout from the form's values. |
| Record | `visible_with` | `VisibleFunc` | `visibleUsing` | Decide from the record, in an infolist. |

These add something to read between the fields:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Callout | `Callout::new`, `description` | `NewCallout`, `Description` | `Callout::make`, `description` | Show a note. |
| Callout's look | `status`, `icon`, `color` | `Status`, `Icon`, `Color` | `status`, `icon`, `color` | Set its color and icon. |
| Callout's actions | `footer_actions`, `control_actions` | `FooterActions`, `ControlActions` | `footerActions`, `controlActions` | Add actions below or beside the heading. |
| Empty list | `EmptyState::new`, `description`, `icon` | `NewEmptyState`, `Description`, `Icon` | `EmptyState::make`, `description`, `icon` | Explain what is missing. |
| Text | `prime::Text::new`, `color` | `NewText`, `Color` | `Text::make`, `color` | Show a line of text. |
| List | `prime::UnorderedList::new` | `NewUnorderedList` | `UnorderedList::make` | Show several points. |
| Icon | `prime::Icon::new`, `label`, `color` | `NewIcon`, `Label`, `Color` | `Icon::make`, `label`, `color` | Show an icon and what it means. |
| Image | `prime::Image::new`, `decorative` | `NewImage`, `NewDecorativeImage` | `Image::make`, `decorative` | Show an image. |
| Image size | `width`, `height` | `Width`, `Height` | `width`, `height` | Set its size in pixels. |
