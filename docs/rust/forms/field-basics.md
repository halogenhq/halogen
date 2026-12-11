---
title: Field basics
description: Set labels, hints, required marks, defaults, grid placement and actions beside form fields.
type: reference
related:
  - forms/validation
  - forms/conditions
  - forms/field-authorization
  - layouts/compose
  - forms/text-input
prerequisites:
  - forms
filament: Field
---

Field options supply the text around a control, its initial value, its editing restrictions and its position in the form.

## Usage

Configure a field by chaining options in the resource’s `form`:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product form: Name with a blue Shown on the store hint, SKU AUD-1001 with helper text and an 8 / 32 count, Stock 25 units."}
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

The column supplies a sentence-case label, such as **Name** or **Placed at**. The field definition also supplies its labels and help in [simple-resource](../resources/simple-resources.md) modals and relation-manager forms.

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

Other shared options are grouped by task:

| Job | Options | Page |
|---|---|---|
| Check the value | `unique`, `confirmed`, `required_if`, `rule`, `validation_message`, `live_validation`… | [Validate input](validation.md) |
| Follow the form's values | `visible_when`, `hidden_when`, `required_when`, `disabled_when`, `dehydrated_when_hidden` | [Show, hide and disable fields](conditions.md) |
| Decide who sees and changes it | `visible_for`, `editable_for` | [Control who sees and changes a field](field-authorization.md) |
| Shape the value | `format_state_with`, `dehydrate_state_with`, `after_state_hydrated`, `mutate_dehydrated_state_with` | [Transform values on the way in and out](transforming-values.md) |
| Run code as the user types | `after_state_updated`, `live`, `live_on_blur`, `live_debounced` | [React to input on the server](live-fields.md) |

Field-specific methods belong to each component's reference, starting with [`TextInput`](text-input.md).

## Label and help



### `label`

`label` replaces the name derived from the column with text or an application catalog key. The request locale resolves catalog keys; see [Translate a panel](../panels/languages.md).

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A text input labelled Order number in place of the column’s name, holding the order’s number 10263."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).label("Order number")
# ; }
```

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.label)

### `hidden_label`

`hidden_label` keeps the accessible name while removing the visible label and required mark. Identify the field with its surrounding section:

```rust,standalone_crate {preview="A Product name section containing Aria Wireless Headphones in an input without a visible field label."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
fn form(form: Form<Product>) -> Form<Product> {
    form.components((Section::new("Product name")
        .schema((TextInput::new(Product::name).hidden_label(),)),))
}
# fn main() {}
```

[`hidden_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_label)

### `inline_label`

`inline_label` gives the label one third of the row once the field container reaches 24 rem, the `Sm` [container size](../layouts/compose.md#container-sizes). In narrower containers the label stays above the input.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Phone input with its label set to the left of the box, holding Ethan Carter’s number +1 415 555 0142."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().inline_label()
# ; }
```

Layouts can apply this to their fields together; see [Lay out a form](../layouts/compose.md#set-labels-beside-their-inputs).

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.inline_label)

### `placeholder`

`placeholder` supplies example text for an empty control. Put lasting instructions in helper text. This input struct starts without a stored phone number:

```rust,standalone_crate {preview="An empty Phone input showing the placeholder +1 555 0100."}
# use app::*;
use halogen::form::*;
#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
struct ContactInput {
    phone: Option<String>,
}

fn form(form: Form<ContactInput>) -> Form<ContactInput> {
    form.components((
        TextInput::new(ContactInput::phone).tel().placeholder("+1 555 0100"),
    ))
}
# fn main() {}
```

[`placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.placeholder)

### `helper_text`

`helper_text` draws a description beneath the input and associates it with the control for screen readers.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock input holding 25 with the helper text Reordered below 10 units under the box."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).helper_text("Reordered below 10 units.")
# ; }
```

Pass plain text or `Text::markdown`. Markdown renders on the server and uses the [`RichEditor`](rich-editor.md) sanitizer before reaching the page. Unsafe scripts and link schemes are removed. A single paragraph displays as a line.

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.helper_text)

### `hint`

`hint` adds a short note at the end of the label row. It forms part of the accessible description and accepts plain text or Markdown, like `helper_text`.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Shipping country input holding United States, with the hint Where the parcel goes at the end of its label row."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::shipping_country).hint("Where the parcel goes")
# ; }
```

[`hint` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint)

### `hint_icon`

`hint_icon` draws an icon beside hint text, or on its own when no hint is set. Choose a built-in `Icon` or an asset-module icon; see [Icons](../panels/icons.md).

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Number input holding 10263, with a lock icon and the hint Set by the store at the end of its label row."}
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

`hint_color` applies a semantic `Color` to both the hint text and its icon.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Price input holding 249.00, with an amber Includes tax hint at the end of its label row."}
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

`hint_icon_tooltip` supplies text on hover and keyboard focus. Screen readers receive that text as the icon’s description.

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

`after_label` places a `Slot` between the label and hint. Text slots accept plain text or Markdown, `color` and `prefix_icon`; icon slots accept `color`. A character count belongs in `below_content`; passing it here panics during form construction and stops boot.

```rust,standalone_crate {preview="A Name input holding Aria Wireless Headphones with a gray globe icon and Public after its label."}
# use app::*;
use crate::models::Product;
use halogen::form::*;
use halogen::{Color, Icon};
fn form(form: Form<Product>) -> Form<Product> {
    form.components((TextInput::new(Product::name).after_label(
        Slot::text("Public")
            .prefix_icon(Icon::Globe)
            .color(Color::Gray),
    ),))
}
# fn main() {}
```

[`after_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.after_label)

### `below_content`

`below_content` places a slot after the helper text. `Slot::character_count()` shows the current length, includes a configured `max_length`, and turns red when the value exceeds it.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A SKU input holding AUD-1001 with a character count of 8 / 32 under the box."}
# use app::*;
use halogen::form::{Slot, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).max_length(32).below_content(Slot::character_count())
# ; }
```

[`below_content` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.below_content)

## The required mark

A required label shows an asterisk and an accessible required description. The control also exposes its required state. [Expressions](conditions.md#require-a-field-while-an-expression-holds) and [live patches](live-fields.md) update the mark; server rules validate the value.

### `required`

`required` requires a value on both Create and Edit. [Trimming](text-input.md#trim) makes whitespace-only text empty.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Name input with a required asterisk after its label, holding Ethan Carter."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).required()
# ; }
```

Non-nullable numeric inputs are required wherever writable unless a [default](#default) supplies the missing value.

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required)

### `required_on`

`required_on` limits the requirement to `Operation::Create` or `Operation::Edit`. For example, a password can be required during creation and left blank during editing.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 on the order’s edit page, with no required mark on its label."}
# use app::*;
use halogen::form::{Operation, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).required_on(Operation::Create).disabled_on(Operation::Edit)
# ; }
```

[`required_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required_on)

### `without_required_mark`

`without_required_mark` removes the label’s visible and accessible required mark while retaining the requirement.

```rust,standalone_crate {title="src/admin/resources/categories.rs" preview="A Name input holding Headphones, with no asterisk on its label although the category’s name is required."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Category;
# fn main() { let _ =
TextInput::new(Category::name).required().without_required_mark()
# ; }
```

[`without_required_mark` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_required_mark)

## Defaults

A Create form starts with field defaults unless [URL prefill](../resources/linking.md) supplies values. Defaults remain editable and fill omitted create values only for writable fields. [`after_state_hydrated`](transforming-values.md#change-the-value-a-page-shows) runs when the page loads them.

Required model columns exclude nullable columns, model defaults, keys and timestamps. At boot, their fields need a create requirement, field default or [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses) assignment. A field that can be hidden or locked does not count as an unconditional requirement. Missing coverage produces an error naming the column:

```text
a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

### `default`

`default` accepts a fixed value compatible with the column. Text inputs, textareas, selects, checkbox lists, radios, toggle buttons, toggles, checkboxes, date and time pickers, color pickers, hidden inputs, Markdown editors and code editors support it. All of these except `CodeEditor` also support `default_with`.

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

A default rejected by runtime decoding stops boot; typed default methods reject incompatible types during compilation.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### `default_with`

`default_with` calculates a Create value from the panel user opening the form. The result must fit the column; `None` leaves a nullable field empty.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use laravel::time::Timestamp;
use crate::models::{Order, User};
# fn main() { let _ =
DateTimePicker::new(Order::placed_at).default_with(|_: &User| laravel::now().timestamp())
# ; }
```

A wrong user type or incompatible result causes a server error. Use server assignment rather than a browser-visible default for values users must not choose.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Hide and disable

Page-hidden, disabled and read-only fields skip validation and writes. Edit retains their stored values. A Create default does not fill an excluded field; use model defaults, resource hooks or server assignments.

Use [`visible_for`](field-authorization.md#show-a-field-to-some-users) for access restrictions and [`visible_when`](conditions.md#show-a-field-while-another-holds-a-value) for form-value expressions.

### `hidden_on`

`hidden_on` excludes a field from `Operation::Create`, `Edit` or `View`.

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

`visible_on` limits a field to named operations. Repeat the method to allow several operations.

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

`disabled` shows an inactive control with muted text on an inset surface. A default affects its Create display only.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A disabled SKU input holding AUD-1001, its text muted on an inset surface."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).disabled()
# ; }
```

[`disabled` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled)

### `disabled_on`

`disabled_on` makes a control inactive for the named operation.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A disabled Customer id select showing Ethan Carter on the order’s edit page."}
# use app::*;
use halogen::form::{Operation, Select};
use crate::models::{Customer, Order};
# fn main() { let _ =
Select::relationship(Order::customer_id, Customer::name).disabled_on(Operation::Edit)
# ; }
```

[`disabled_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled_on)

### `read_only`

`read_only` displays the value without accepting edits. A clear surface and dashed border distinguish it from a disabled control.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A read-only Total input with a $ prefix holding 378.00, on a clear surface with a dashed border."}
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

`autofocus` requests focus when the page opens. The first visible field requesting it receives focus.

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

[Lay out a form](../layouts/compose.md) describes the parent grid. Placement methods accept fixed numbers or `Responsive` values keyed to container width.

### `column_span`

`column_span` sets a fixed or responsive span. Fields fill a form row unless they specify a span; children of layouts with their own columns occupy one column by default.

```rust,standalone_crate {preview="Number 10263 and Total $378.00 share a row, with Notes spanning both columns below."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::total).prefix("$").column_span(1),
        Textarea::new(Order::notes).rows(3).column_span(2),
    ))
}
# fn main() {}
```

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span)

### `column_span_full`

`column_span_full` fills every column at every container width. Other fields can share the preceding row.

```rust,standalone_crate {preview="Number and Shipping country share a row above a Notes textarea spanning the full grid."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::shipping_country).column_span(1),
        Textarea::new(Order::notes).rows(3).column_span_full(),
    ))
}
# fn main() {}
```

[`column_span_full` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_span_full)

### `column_start`

`column_start` sets a one-based starting column. Give the field a span too so that it leaves room for the other columns.

```rust,standalone_crate {preview="Number 10263 starts in column one and Total $378.00 in column three, with a gap between them."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.columns(3).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::total)
            .prefix("$")
            .column_span(1)
            .column_start(3),
        TextInput::new(Order::shipping_country).column_span_full(),
    ))
}
# fn main() {}
```

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_start)

### `column_order`

`column_order` puts negative orders before unordered components and positive orders after them. It accepts `Responsive` values too. Keyboard and screen-reader order follow declaration order.

```rust,standalone_crate {preview="Total $378.00 appears before Number 10263, followed by Shipping country on the next row."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.columns(2).components((
        TextInput::new(Order::number).column_span(1),
        TextInput::new(Order::total)
            .prefix("$")
            .column_span(1)
            .column_order(-1),
        TextInput::new(Order::shipping_country).column_span(1),
    ))
}
# fn main() {}
```

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_order)

## Actions beside a field

[Form actions](form-actions.md) use unsaved form state. A field's actions appear with the field. [`TextInput`](text-input.md#suffix_action) can also place actions inside its box.

### `hint_action`

`hint_action` adds a typed server action beside the hint as a link:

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

This action fills shipping country from the customer. The user's save persists the changed value.

[`hint_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_action)

### `hint_client_action`

`hint_client_action` adds a browser action beside the hint. Use `ClientAction::set` to fill from another value or derivation, or `ClientAction::copy` to copy to the clipboard.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones, with a Generate from name link at the end of its label row."}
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

Set values pass normal server validation when the user saves.

[`hint_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_client_action)

## The panel's form defaults

Set shared behavior with `Panel::form_defaults`. An explicit field option takes precedence:

| By default | For the whole panel | For one field |
|---|---|---|
| A text field [trims](text-input.md#trim) its value | `FormDefaults::new().without_trim()` | `trim()`, `without_trim()` |
| A date and time picker shows the seconds | `FormDefaults::new().without_seconds()` | `seconds()`, `without_seconds()` |
| A field is validated when the form is saved | `FormDefaults::new().live_validation()` | `live_validation()`, `without_live_validation()` |

Shop omits seconds in its time controls:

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

Request defaults reach resource and relation-manager forms, schema and record pages, profile forms, action modals and dashboard filters. Forms built outside requests use `FormDefaults::new()`.

## Testing

Inspect page props to check presentation. Use [`FormData`](../testing/forms.md) for write and validation assertions, such as rejecting a product without a required SKU:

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

## See also

- How-to: [Validate input](validation.md)
- How-to: [Show, hide and disable fields](conditions.md)
- How-to: [Lay out a form](../layouts/compose.md)
- Reference: [`TextInput`](text-input.md)
- Testing: [Test forms](../testing/forms.md)
