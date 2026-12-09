---
title: Field basics
description: Set labels, hints, required marks, defaults, grid placement and actions beside form fields.
type: reference
related:
  - forms/validation
  - forms/conditions
  - forms/field-authorization
  - forms/layout
  - forms/text-input
prerequisites:
  - forms
filament: Field
---

Every field, whatever it edits, takes the options on this page: they name it, explain it, start it with a value, place it in the form's grid and set actions beside it.

## Usage

Options chain on the field's constructor, in the resource's `form`:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Slot, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Color, Icon};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name)
                .required()
                .max_length(255)
                .autofocus()
                .hint("Shown on the store")
                .hint_icon(Icon::Store)
                .hint_color(Color::Info),
            TextInput::new(Product::sku)
                .label("SKU")
                .placeholder("AUD-HP-001")
                .helper_text("The code on the warehouse's shelf label.")
                .required()
                .max_length(32)
                .below_content(Slot::character_count()),
            TextInput::new(Product::stock)
                .default(0)
                .suffix("units")
                .column_span(1),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

A field without a label reads its column's name in sentence case, so `Product::name` is **Name** and `placed_at` is **Placed at**. Its options live on the field, so a field shows the same label, hints and default wherever the form appears: on the create and edit pages, in a [simple resource's](../resources/simple-resources.md) modal and in a relation manager.

## Options

| Method | Takes | Does |
|---|---|---|
| [`label`](#label) | text or a catalog key | Sets the text above the field |
| [`hidden_label`](#hidden_label) | | Hides the label from sight, not from screen readers |
| [`inline_label`](#inline_label) | | Sets the label beside the input |
| [`placeholder`](#placeholder) | `impl Into<String>` | The text an empty input shows |
| [`helper_text`](#helper_text) | text or `Text::markdown` | A line under the field |
| [`hint`](#hint) | text or `Text::markdown` | A short note at the end of the label's row |
| [`hint_icon`](#hint_icon) | `Icon` | An icon beside the hint |
| [`hint_color`](#hint_color) | `Color` | Colors the hint and its icon |
| [`hint_icon_tooltip`](#hint_icon_tooltip) | `impl Into<String>` | A tooltip on the hint's icon |
| [`after_label`](#after_label) | `Slot` | Text or an icon after the label |
| [`below_content`](#below_content) | `Slot` | Text, an icon or a character count under the input |
| [`required`](#required) | | Requires a value on the create and edit pages |
| [`required_on`](#required_on) | `Operation` | Requires a value on one page |
| [`without_required_mark`](#without_required_mark) | | Drops the mark from a required field's label |
| [`default`](#default) | a value of the column | The value a create page starts with |
| [`default_with`](#default_with) | `Fn(&User) -> V` | The value a create page starts with, per user |
| [`hidden_on`](#hidden_on), [`visible_on`](#visible_on) | `Operation` | Leaves the field off a page, or off all pages but some |
| [`disabled`](#disabled), [`disabled_on`](#disabled_on) | `Operation` for `disabled_on` | Shows the field disabled |
| [`read_only`](#read_only) | | Shows the value without a way to change it |
| [`autofocus`](#autofocus) | | Focuses the field when the page opens |
| [`column_span`](#column_span), [`column_span_full`](#column_span_full) | a number or `Responsive` | How many grid columns the field spans |
| [`column_start`](#column_start) | a number or `Responsive` | The grid column the field starts at |
| [`column_order`](#column_order) | a number or `Responsive` | The field's place in its grid's order |
| [`hint_action`](#hint_action) | a form action type | A server action at the end of the label's row |
| [`hint_client_action`](#hint_client_action) | `ClientAction` | A browser action at the end of the label's row |

Every field also takes the options of these pages, which each explain one job:

| Job | Options | Page |
|---|---|---|
| Check the value | `unique`, `confirmed`, `required_if`, `rule`, `validation_message`, `live_validation`… | [Validate input](validation.md) |
| Follow the form's values | `visible_when`, `hidden_when`, `required_when`, `disabled_when`, `dehydrated_when_hidden` | [Show, hide and disable fields](conditions.md) |
| Decide who sees and changes it | `visible_to`, `editable_by` | [Control who sees and changes a field](field-authorization.md) |
| Shape the value | `format_state`, `dehydrate_state`, `after_state_hydrated`, `mutate_dehydrated_state` | [Transform values on the way in and out](transforming-values.md) |
| Run code as the user types | `after_state_updated`, `live`, `live_on_blur`, `live_debounced` | [React to input on the server](live-fields.md) |

Each field's own options, such as `TextInput::email` or `Select::searchable`, are on its reference page, from [`TextInput`](text-input.md) on.

## Label and help

### `label`

Sets the text above the field. It takes words, or a key of your application's catalog, which the panel reads in the request's locale (see [Translate a panel](../panels/languages.md)).

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).label("Order number")
# ; }
```

Without it, the label is the column's name in sentence case.

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.label)

### `hidden_label`

Takes the label off the screen. Screen readers still read it, so the field keeps its name for them. A field whose label is hidden shows no [required mark](#required).

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::FileUpload;
use crate::models::Product;
# fn main() { let _ =
FileUpload::new(Product::images).image().hidden_label()
# ; }
```

Shop's product images sit alone in a section headed **Media**, which already names them.

[`hidden_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_label)

### `inline_label`

Sets the label beside the input, in a third of the row, once the field's container is 24 rem wide (the `Sm` [container size](layout.md#container-sizes)). In a narrower one the label goes back above the input, so a phone gives the input the whole width.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().inline_label()
# ; }
```

`Section`, `Grid`, `Group`, `Fieldset` and `Tabs` take `inline_label()` too, which sets it for every field inside (see [Lay out a form](layout.md#set-labels-beside-their-inputs)).

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.inline_label)

### `placeholder`

The text that an empty input shows. It disappears as the user types, so it suits an example of the format, not an instruction the user needs while typing.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().placeholder("+1 555 0100")
# ; }
```

[`placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.placeholder)

### `helper_text`

A line of text under the field. Screen readers read it as the input's description.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).helper_text("Reordered below 10 units.")
# ; }
```

It takes plain text or a `halogen::form::Text`. `Text::markdown("Starts with `https://`")` renders Markdown on the server, with its links, emphasis, code and lists, and passes the HTML through the [`RichEditor`](rich-editor.md)'s allow-list before any page receives it, so a `<script>` or a `javascript:` link never renders. Markdown of one paragraph shows as a plain line.

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.helper_text)

### `hint`

A short note at the end of the label's row, such as "Optional" or "Shown on the store". It takes plain text or `Text::markdown`, as `helper_text` does, and screen readers read it with the input's description.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::shipping_country).hint("Where the parcel goes")
# ; }
```

[`hint` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint)

### `hint_icon`

An icon beside the hint, or alone at the end of the label's row when the field has no hint. It takes a `halogen::Icon`: one of lucide's, such as `Icon::Lock`, or one that your asset module registers, such as `Icon::custom("brand-mark")` (see [Icons](../panels/icons.md)).

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).hint("Set by the store").hint_icon(Icon::Lock)
# ; }
```

[`hint_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_icon)

### `hint_color`

Colors the hint and its icon with a `halogen::Color`, such as `Color::Info` or `Color::Warning`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Color;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).hint("Includes tax").hint_color(Color::Warning)
# ; }
```

[`hint_color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_color)

### `hint_icon_tooltip`

A tooltip on the hint's icon. The keyboard reaches it as the pointer does, and screen readers read it as the icon's description.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number)
    .hint_icon(Icon::Lock)
    .hint_icon_tooltip("The store numbers orders as customers place them.")
# ; }
```

[`hint_icon_tooltip` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_icon_tooltip)

### `after_label`

Adds a slot after the label, ahead of the hint. Each call adds one. A `halogen::form::Slot` is one of:

- `Slot::text(..)`: text or `Text::markdown`, which `with_icon` marks with an icon;
- `Slot::icon(..)`: an icon alone;
- `Slot::character_count()`: the value's length as the user types, which belongs under the input only.

Both `text` and `icon` take `color`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Slot, Textarea};
use halogen::{Color, Icon};
use crate::models::Product;
# fn main() { let _ =
Textarea::new(Product::description)
    .after_label(Slot::text("Public").with_icon(Icon::Globe).color(Color::Gray))
# ; }
```

`after_label(Slot::character_count())` panics while the panel builds the form, so the panel fails to boot.

[`after_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.after_label)

### `below_content`

Adds a slot under the input, after the helper text. Each call adds one. `Slot::character_count()` counts the value's characters as the user types, out of the field's `max_length` when it has one, as in "18 / 32", and turns red past it.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Slot, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).max_length(32).below_content(Slot::character_count())
# ; }
```

[`below_content` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.below_content)

## The required mark

The label of a field that the page requires ends with a mark: an asterisk, which screen readers skip, then the word "required", which only screen readers read. The mark follows what the page requires at each moment, so a field that a [condition](conditions.md#require-a-field-under-a-condition) or a [live field](live-fields.md) requires gains and loses it as the user fills in the form. The input carries the `required` attribute for assistive technology, and the check stays the server's.

### `required`

Requires a value on the create and edit pages, both in the browser's hint and through the `required` rule on the server. Text that is only whitespace has no value once the field [trims](text-input.md#trim) it.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).required()
# ; }
```

A number input over a column that isn't an `Option` is required wherever its page writes it, unless it has a [`default`](#default): an empty number input sends no number, which the column can't hold.

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required)

### `required_on`

Requires a value on one page only, with `Operation::Create` or `Operation::Edit` from `halogen::form`, such as an order's number, which the team types when they take the order and never changes after.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Operation, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).required_on(Operation::Create).disabled_on(Operation::Edit)
# ; }
```

A password that a create needs and an edit may leave blank takes `required_on(Operation::Create)` too.

[`required_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required_on)

### `without_required_mark`

Drops the mark from the label where the requirement is obvious, such as a form of one field. The field stays required.

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Category;
# fn main() { let _ =
TextInput::new(Category::name).required().without_required_mark()
# ; }
```

[`without_required_mark` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_required_mark)

## Defaults

A field with a default opens the create page with a value in it, unless the page's URL fills the field (see [Link to a resource's pages](../resources/linking.md)). The user can change it like any other value. A create whose input leaves the field out writes the default while the field is writable. The field's [`after_state_hydrated`](transforming-values.md#change-the-value-a-page-shows) hooks run on the default as the create page opens.

A create must give a value to every column that the model requires: every column that isn't an `Option`, `#[default]`, the key or a timestamp. The panel checks at boot that each field over such a column is required on create, has a default, or sits beside a [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses) of the same column. A field that the create page hides or disables, or that a condition or a policy method may hide or lock, doesn't count as required there. Otherwise the panel fails to boot, naming the field:

```text
a create could leave out `sku`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

### `default`

The value every user's create page starts with, of the column's type. `TextInput`, `Textarea`, `Select`, `CheckboxList`, `Radio`, `ToggleButtons`, `Toggle`, `Checkbox`, `DateTimePicker`, `DatePicker`, `TimePicker`, `ColorPicker`, `Hidden`, `MarkdownEditor` and `CodeEditor` take it, and all of them but `CodeEditor` take `default_with`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::Select;
use halogen::HasOptions;
use crate::models::{Product, ProductStatus};
# fn main() { let _ =
Select::new(Product::status)
    .options(ProductStatus::options())
    .default(ProductStatus::Draft)
# ; }
```

A `default` whose value the column doesn't take, where the field's types haven't refused it at compile time, stops the panel's boot.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### `default_with`

Works the value out when the create page opens, from the user who opens it and from whatever else is known then, such as the time. The closure takes the panel's user type and returns a value the column takes, so `None` leaves an `Option` column empty.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use laravel::time::Timestamp;
use crate::models::{Order, User};
# fn main() { let _ =
DateTimePicker::new(Order::placed_at).default_with(|_: &User| laravel::now().timestamp())
# ; }
```

A value the column doesn't take is a server error when the create page opens, and so is a closure over a user type other than the panel's. A value that isn't the user's to choose, such as who created a record, is no default: [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses) writes it, and no page shows it.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Hide and disable

A field that a page hides, disables or shows read-only submits nothing from that page. The server neither validates nor writes what a request sends for it there, so an edit keeps the record's value. On create, a field default doesn't write an excluded field: supply the value through a model default, a resource hook or `Hidden::fill_on_create`. Hiding a field from some users is [`visible_to`](field-authorization.md#show-a-field-to-some-users), and hiding it while the form holds some values is [`visible_when`](conditions.md#show-a-field-while-another-holds-a-value).

### `hidden_on`

Leaves the field off one page: `Operation::Create`, `Operation::Edit` or `Operation::View`.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Operation};
use crate::models::Order;
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create)
# ; }
```

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_on)

### `visible_on`

Shows the field on that page only, or with more calls, on those pages only.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Operation, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).visible_on(Operation::Create).visible_on(Operation::View)
# ; }
```

[`visible_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.visible_on)

### `disabled`

Shows the field disabled on every page: on the inset surface, in muted text that stays legible in both themes. Its `default` only sets what the create page shows.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).disabled()
# ; }
```

[`disabled` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled)

### `disabled_on`

Disables the field on one page, such as an order's customer, which stays as it was placed.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Operation, Select};
use crate::models::{Customer, Order};
# fn main() { let _ =
Select::relationship(Order::customer_id, Customer::name).disabled_on(Operation::Edit)
# ; }
```

[`disabled_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled_on)

### `read_only`

Shows the value in full, on a clear surface inside a dashed edge, with no way to change it, so it reads apart from both an editable and a disabled input.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::total).prefix("$").read_only()
# ; }
```

[`read_only` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.read_only)

## Focus

### `autofocus`

Focuses the field when the page opens. When several fields ask for it, the first wins.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::name).required().autofocus()
# ; }
```

[`autofocus` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autofocus)

## Place in the grid

A form lays its components out on a grid of columns, which [Lay out a form](layout.md) explains. These options place one field on it. Each takes a number for every container size, or a `Responsive` value that changes with the container's width.

### `column_span`

How many of the grid's columns the field spans. On the form's own grid a field spans every column unless it says otherwise; in a layout with columns of its own, such as a `Grid` or a `Section` with `columns`, it spans one.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{ContainerSize, Responsive, Textarea};
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).column_span(Responsive::new(1).at(ContainerSize::Md, 2))
# ; }
```

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span)

### `column_span_full`

Spans every column of the grid, at every width.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::Textarea;
use crate::models::Order;
# fn main() { let _ =
Textarea::new(Order::notes).rows(3).column_span_full()
# ; }
```

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span_full)

### `column_start`

Starts the field at a grid column, counted from one, leaving the columns before it empty on its row.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::total).prefix("$").column_start(2)
# ; }
```

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_start)

### `column_order`

Moves the field in its grid's order: below zero before the components without an order, above zero after them. A `Responsive` order moves it at some widths only, as `Responsive::new(-1).at(ContainerSize::Xl2, 0)` puts a field first in a narrow column and back in its place in a wide one.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{ContainerSize, Responsive, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::total).column_order(Responsive::new(-1).at(ContainerSize::Xl2, 0))
# ; }
```

The order moves what the eye sees. The keyboard and screen readers follow the form's own order.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_order)

## Actions beside a field

A field can carry [form actions](form-actions.md), which work on the form's current values before anything is saved. An action shows whenever its field shows. `TextInput` also places actions inside its box, with `prefix_action` and `suffix_action` (see [`TextInput`](text-input.md#suffix_action)).

### `hint_action`

Shows a form action that runs on the server at the end of the label's row, as a link. It takes the action's type.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::action::FormAction;
use halogen::form::{FormState, TextInput};
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;

use crate::models::{Customer, Order, User};

#[derive(Action)]
struct UseCustomerCountry;

impl FormAction<Order> for UseCustomerCountry {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(_user: &User, _order: Option<&Order>) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        state: &mut FormState<Order>,
        _user: &User,
    ) -> laravel::Result<ActionResult> {
        if let Some(customer_id) = state.get(Order::customer_id)
            && let Some(customer) = Customer::find(customer_id).await?
        {
            state.set(Order::shipping_country, customer.country);
        }
        Ok(ActionResult::none())
    }
}

# fn main() { let _ =
TextInput::new(Order::shipping_country).hint_action::<UseCustomerCountry>()
# ; }
```

This action fills the shipping country from the chosen customer. The user saves the form to store it. [Form actions](form-actions.md) covers authorization and action results.

[`hint_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_action)

### `hint_client_action`

Shows an action that the browser runs alone, without a request, at the end of the label's row. `ClientAction::set` fills one field from another, as a slug is filled again from a renamed product's name, and `ClientAction::copy` copies a field's value to the clipboard.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::ClientAction;
use halogen::form::{Derive, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::slug).hint_client_action(ClientAction::set(
    "Generate from name",
    Product::slug,
    Product::name,
    Derive::Slug,
))
# ; }
```

Nothing the action sets reaches the server until the user saves, which validates it as any other value.

[`hint_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_client_action)

## The panel's form defaults

Three behaviours hold for every field of a panel's forms unless the panel or the field changes them. `Panel::form_defaults(FormDefaults::new()..)` changes them for every form of the panel, and a field's own option wins over the panel's:

| By default | For the whole panel | For one field |
|---|---|---|
| A text field [trims](text-input.md#trim) its value | `FormDefaults::new().without_trim()` | `trim()`, `without_trim()` |
| A date and time picker shows the seconds | `FormDefaults::new().without_seconds()` | `seconds()`, `without_seconds()` |
| A field is validated when the form is saved | `FormDefaults::new().live_validation()` | `live_validation()`, `without_live_validation()` |

Shop sets its times to the minute:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen::form::FormDefaults;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .form_defaults(FormDefaults::new().without_seconds())
}
# fn main() {}
```

The defaults apply to every form a logged-in user opens: resources and relation managers, schema pages, record pages and the profile, action modals and the dashboards' filters. A form built outside a request, such as one a test or a console command builds, takes `FormDefaults::new()`.

## Testing

A test reads what a page tells the browser about a field from the page's props, and checks what a save writes with [`FormData`](../testing/forms.md). This one checks that a create without a SKU fails on that field:

```rust,no_run,test_harness {title="tests/products.rs"}
use app::admin::resources::ProductResource;
use app::models::{Category, Product, User};
use halogen::testing::prelude::*;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let category = Category::factory().create().await?;

    app.halogen()
        .store::<ProductResource>(
            FormData::new()
                .set(Product::name, "Aria headphones")
                .set(Product::slug, "aria-headphones")
                .set(Product::price, "129.00".parse::<Decimal>().unwrap())
                .set(Product::category_id, category.id),
        )
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["sku"]);
    Ok(())
}
```

[Test forms](../testing/forms.md) covers the page's field states, live fields and uploads.

## See also

- How-to: [Validate input](validation.md)
- How-to: [Show, hide and disable fields](conditions.md)
- How-to: [Lay out a form](layout.md)
- Reference: [`TextInput`](text-input.md)
- Testing: [Test forms](../testing/forms.md)
