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

Shared field options control labels, help, requirements, placement and actions around an input.

## Usage

Chain options onto a field in the resource's `form`:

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
| Decide who sees and changes it | `visible_to`, `editable_by` | [Control who sees and changes a field](field-authorization.md) |
| Shape the value | `format_state`, `dehydrate_state`, `after_state_hydrated`, `mutate_dehydrated_state` | [Transform values on the way in and out](transforming-values.md) |
| Run code as the user types | `after_state_updated`, `live`, `live_on_blur`, `live_debounced` | [React to input on the server](live-fields.md) |

Field-specific methods belong to each component's reference, starting with [`TextInput`](text-input.md).

## Label and help

### `label`

Overrides the column-derived label with text or an application catalog key. The panel resolves keys in the request locale; see [Translate a panel](../panels/languages.md).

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

Hides the visible label while retaining its accessible name. Hidden labels also omit the [required mark](#required).

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::FileUpload;
use crate::models::Product;
# fn main() { let _ =
FileUpload::new(Product::images).image().hidden_label()
# ; }
```

This suits an images field already identified by its section heading.

[`hidden_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_label)

### `inline_label`

Places the label in a third of the row when the field's container reaches 24 rem, the `Sm` [container size](layout.md#container-sizes). Narrower fields put the label above the input.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Phone input with its label set to the left of the box, holding Ethan Carter’s number +1 415 555 0142."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().inline_label()
# ; }
```

Layouts can apply this to their fields together; see [Lay out a form](layout.md#set-labels-beside-their-inputs).

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.inline_label)

### `placeholder`

Shows example text while the input is empty. Use helper text for instructions users need after typing starts.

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

Places a description under the input and associates it with the control for screen readers.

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

Places short text at the end of the label row and includes it in the accessible description. It accepts the same plain-text or Markdown values as `helper_text`.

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

Adds an icon beside the hint, or alone when no hint text is supplied. Use a built-in `Icon` or one registered by an asset module; see [Icons](../panels/icons.md).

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

Colors the hint and its icon with a semantic `Color`.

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

Adds a tooltip available on hover and keyboard focus. Screen readers receive it as the icon's description.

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

Appends a `Slot` between the label and hint. `Slot::text` accepts plain text or Markdown; `Slot::icon` supplies an icon. Both accept `color`, and text accepts `with_icon`.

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

`Slot::character_count()` belongs below the input. Passing it to `after_label` panics during form construction and stops boot.

[`after_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.after_label)

### `below_content`

Appends a slot after the helper text. A character-count slot shows the current length and, when set, the `max_length` limit. It turns red beyond that limit.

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

Required labels show an asterisk and an accessible "required" description. The mark follows [conditions](conditions.md#require-a-field-under-a-condition) and [live patches](live-fields.md). The control carries its required state for assistive technology; the server validates it.

### `required`

Requires a value on Create and Edit. Default [trimming](text-input.md#trim) makes whitespace-only text empty.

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

Requires a value only for `Operation::Create` or `Operation::Edit`. This suits a password that must be supplied on create but can remain blank on edit.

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

Removes the visible and label-associated mark without removing the requirement.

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

Create forms start with field defaults unless [URL prefill](../resources/linking.md) supplies a value. Users can edit defaults. An omitted create value uses the default only while the field is writable. [`after_state_hydrated`](transforming-values.md#change-the-value-a-page-shows) runs on defaults when the page opens.

Required model columns exclude nullable columns, model defaults, keys and timestamps. At boot, their fields need a create requirement, field default or [`Hidden::fill_on_create`](field-authorization.md#set-a-value-the-user-never-chooses) assignment. A field that can be hidden or locked does not count as an unconditional requirement. Missing coverage produces an error naming the column:

```text
a create could leave out `sku`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

### `default`

Sets a fixed create value compatible with the column. Text inputs, textareas, selects, checkbox lists, radios, toggle buttons, toggles, checkboxes, date and time pickers, color pickers, hidden inputs, Markdown editors and code editors support it. All except `CodeEditor` also support `default_with`.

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

Computes a create default from the panel user when the page opens. The result must fit the column; `None` can leave a nullable column empty.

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

Page-hidden, disabled and read-only fields are excluded from validation and writes. Updates retain their stored values. Create defaults do not fill excluded fields; use model defaults, resource hooks or server assignments.

Use [`visible_to`](field-authorization.md#show-a-field-to-some-users) for access restrictions and [`visible_when`](conditions.md#show-a-field-while-another-holds-a-value) for form-value conditions.

### `hidden_on`

Omits a field for `Operation::Create`, `Edit` or `View`.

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

Shows a field only for the specified operations. Repeated calls add allowed operations.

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

Displays an inactive field on every page. Its default controls create-page display only. The renderer uses muted text on an inset surface.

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

Disables the field for one operation.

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

Displays a value without editing, using a clear surface and dashed border to distinguish it from disabled controls.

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

Requests focus when the page opens. If several visible fields request it, the first receives focus.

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

[Lay out a form](layout.md) describes the parent grid. Placement methods accept fixed numbers or `Responsive` values keyed to container width.

### `column_span`

Sets how many columns a field occupies. Fields span the form grid by default, but occupy one column in layouts declaring their own columns.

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

Spans every parent-grid column at every width.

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

Chooses the starting column, counted from one.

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

Changes visual order: negative values precede unordered components; positive values follow them. Responsive values can change that position at selected widths.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{ContainerSize, Responsive, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::total).column_order(Responsive::new(-1).at(ContainerSize::Xl2, 0))
# ; }
```

Keyboard and screen-reader order still follow declaration order.

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.column_order)

## Actions beside a field

[Form actions](form-actions.md) use unsaved form state. A field's actions appear with the field. [`TextInput`](text-input.md#suffix_action) can also place actions inside its box.

### `hint_action`

Places a typed server action beside the hint as a link:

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

Places a browser action beside the hint. `ClientAction::set` fills a field from another value or derivation; `ClientAction::copy` copies to the clipboard.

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

`Panel::form_defaults` sets panel-wide behavior. A field's explicit option overrides it:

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

Inspect page props for field presentation and use [`FormData`](../testing/forms.md) to check writes and validation. This request omits a required SKU:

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
- How-to: [Lay out a form](layout.md)
- Reference: [`TextInput`](text-input.md)
- Testing: [Test forms](../testing/forms.md)
