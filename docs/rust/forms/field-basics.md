---
title: Field basics
description: Shared field options define labels, initial values, editing access and placement around a typed control.
type: reference
related:
  - forms/form-state
  - forms/validation-rules
  - forms/form-actions
  - testing/forms
prerequisites:
  - forms/form-state
filament: Field
---

Shared field options define labels, initial values, editing access and placement around a typed control.

## Usage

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

**Binds to:** the typed column or input member accepted by the chosen field constructor.

**Compiles only on:** that constructor’s declared bounds. These options do not widen the types a field can write. The resource’s `form` supplies them wherever its fields appear, including simple-resource and relation-manager forms.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Field label](#label) | `label` | text or a catalog key | Replace the column-derived label with text or a catalog key. |
| [Accessible-only label](#hidden_label) | `hidden_label` |  | Hide the visible label while preserving the control’s accessible name. |
| [Label beside the input](#inline_label) | `inline_label` |  | Place the label beside the input when its container reaches 24 rem. |
| [Empty input hint](#placeholder) | `placeholder` | `impl Into<String>` | Display example text while a control is empty. |
| [Supporting text](#helper_text) | `helper_text` | text or `Text::markdown` | Associate a description below the field with its control. |
| [Label-row hint](#hint) | `hint` | text or `Text::markdown` | Place a short description at the end of the label row. |
| [Hint icon](#hint_icon) | `hint_icon` | `Icon` | Place an `Icon` beside the hint, or alone when there is no hint text. |
| [Hint color](#hint_color) | `hint_color` | `Color` | Apply a semantic `Color` to the hint and its icon. |
| [Hint explanation](#hint_icon_tooltip) | `hint_icon_tooltip` | `impl Into<String>` | Provide hover and focus text for the hint icon, also exposed as its accessible description. |
| [Content after the label](#after_label) | `after_label` | `Slot` | Insert a text or icon `Slot` between the label and hint. |
| [Content below the input](#below_content) | `below_content` | `Slot` | Insert a `Slot` after helper text. |
| [Required value](#required) | `required` | — | Require a value on Create and Edit. |
| [Operation-specific requirement](#required_on) | `required_on` | `Operation` | Require a value on the supplied `Operation`. |
| [Hidden required mark](#without_required_mark) | `without_required_mark` | — | Remove the label’s visible and accessible required mark while retaining the rule and control’s required state. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Excluded operation](#hidden_on) | `hidden_on` | `Operation` | Omit a field on the supplied Create, Edit or View operation. |
| [Included operations](#visible_on) | `visible_on` | `Operation` | Limit a field to the supplied operation. |
| [Disabled control](#disabled) | `disabled` | — | Show the field as inactive and exclude it from validation and writes. |
| [Operation-specific disabling](#disabled_on) | `disabled_on` | `Operation` for `disabled_on` | Disable the field on the supplied operation and exclude it from that operation’s validation and writes. |
| [Read-only value](#read_only) | `read_only` | — | Show the value without accepting changes. |
| [Initial focus](#autofocus) | `autofocus` | — | Request focus when the page opens. |
| [Grid span](#column_span) | `column_span` | a number or `Responsive` | Choose a fixed or responsive number of parent-grid columns for the component. |
| [Full grid row](#column_span_full) | `column_span_full` | — | Span every column of the parent grid at every container size. |
| [Starting grid column](#column_start) | `column_start` | a number or `Responsive` | Choose a one-based starting column, optionally with responsive values. |
| [Visual grid order](#column_order) | `column_order` | a number or `Responsive` | Place negative orders before unordered components and positive orders after them. |
| [Server action beside the hint](#hint_action) | `hint_action` | Action type parameter | Place a typed form action beside the label-row hint. |
| [Browser action beside the hint](#hint_client_action) | `hint_client_action` | `ClientAction` | Place a `ClientAction` beside the hint, such as filling a slug or copying a value. |

[Validation rules](validation-rules.md) lists constraints. [Expressions](expressions.md), [field abilities](field-authorization.md), [transformation hooks](transforming-values.md) and [live hooks](live-fields.md) each have their own guide.

## Label and help

A sentence-case column name supplies the default label. Labels identify controls; helper text and hints add their accessible descriptions. A placeholder alone cannot replace a label.

### Field label [#label]

Replace the column-derived label with text or a catalog key. The request locale resolves application catalog keys.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A text input labelled Order number in place of the column’s name, holding the order’s number 10263."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).label("Order number")
# ; }
```

[`label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.label)

### Accessible-only label [#hidden_label]

Hide the visible label while preserving the control’s accessible name. Give surrounding content enough context to identify the field visually.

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

### Label beside the input [#inline_label]

Place the label beside the input when its container reaches 24 rem. Narrower containers keep the label above it.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Phone input with its label set to the left of the box, holding Ethan Carter’s number +1 415 555 0142."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().inline_label()
# ; }
```

[`inline_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.inline_label)

### Empty input hint [#placeholder]

Display example text while a control is empty. Use helper text for instructions users still need after typing.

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

### Supporting text [#helper_text]

Associate a description below the field with its control. Plain text and `Text::markdown` are supported; Markdown is sanitized before display.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock input holding 25 with the helper text Reordered below 10 units under the box."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).helper_text("Reordered below 10 units.")
# ; }
```

[`helper_text` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.helper_text)

### Label-row hint [#hint]

Place a short description at the end of the label row. Plain text and sanitized Markdown contribute to the accessible description.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Shipping country input holding United States, with the hint Where the parcel goes at the end of its label row."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::shipping_country).hint("Where the parcel goes")
# ; }
```

[`hint` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint)

### Hint icon [#hint_icon]

Place an `Icon` beside the hint, or alone when there is no hint text.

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

### Hint color [#hint_color]

Apply a semantic `Color` to the hint and its icon.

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

### Hint explanation [#hint_icon_tooltip]

Provide hover and focus text for the hint icon, also exposed as its accessible description.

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

### Content after the label [#after_label]

Insert a text or icon `Slot` between the label and hint. A character-count slot is invalid here and panics during construction.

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

### Content below the input [#below_content]

Insert a `Slot` after helper text. `Slot::character_count()` shows the current length and maximum, turning red above the limit.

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

Required fields display an asterisk and expose their requirement to assistive technology. Expressions can update that requirement while users edit. Server rules still decide whether a submission is valid.

### Required value [#required]

Require a value on Create and Edit. Trimming makes whitespace-only text empty before this rule runs.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Name input with a required asterisk after its label, holding Ethan Carter."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).required()
# ; }
```

[`required` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required)

### Operation-specific requirement [#required_on]

Require a value on the supplied `Operation`. A password can be required on Create while an empty Edit input preserves its value.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A disabled Number input holding 10263 on the order’s edit page, with no required mark on its label."}
# use app::*;
use halogen::form::{Operation, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).required_on(Operation::Create).disabled_on(Operation::Edit)
# ; }
```

[`required_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.required_on)

### Hidden required mark [#without_required_mark]

Remove the label’s visible and accessible required mark while retaining the rule and control’s required state.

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

Create starts from writable defaults or URL prefill. Edit loads stored values. At boot, required model columns need unconditional Create requirements, defaults or server assignments; nullable columns, keys, timestamps and model-defaulted columns do not need that coverage. A potentially hidden or locked requirement does not count as unconditional.

```text
a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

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

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::DateTimePicker;
use laravel::time::Timestamp;
use crate::models::{Order, User};
# fn main() { let _ =
DateTimePicker::new(Order::placed_at).default_with(|_: &User| laravel::now().timestamp())
# ; }
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Hide and disable

Operation-hidden, disabled and read-only fields skip validation and writes. Edit retains their stored values. A Create default does not supply an excluded field; use a model default, resource hook or server assignment where needed. Access-sensitive values belong behind policy abilities, not form-value expressions.

### Excluded operation [#hidden_on]

Omit a field on the supplied Create, Edit or View operation. The server excludes that operation’s hidden field from validation and writes.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Operation};
use crate::models::Order;
# fn main() { let _ =
DateTimePicker::new(Order::shipped_at).hidden_on(Operation::Create)
# ; }
```

[`hidden_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hidden_on)

### Included operations [#visible_on]

Limit a field to the supplied operation. Repeated calls allow more than one operation.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Operation, TextInput};
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).visible_on(Operation::Create).visible_on(Operation::View)
# ; }
```

[`visible_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.visible_on)

### Disabled control [#disabled]

Show the field as inactive and exclude it from validation and writes. Create defaults can still affect its display.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A disabled SKU input holding AUD-1001, its text muted on an inset surface."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::sku).disabled()
# ; }
```

[`disabled` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled)

### Operation-specific disabling [#disabled_on]

Disable the field on the supplied operation and exclude it from that operation’s validation and writes.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A disabled Customer id select showing Ethan Carter on the order’s edit page."}
# use app::*;
use halogen::form::{Operation, Select};
use crate::models::{Customer, Order};
# fn main() { let _ =
Select::relationship(Order::customer_id, Customer::name).disabled_on(Operation::Edit)
# ; }
```

[`disabled_on` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.disabled_on)

### Read-only value [#read_only]

Show the value without accepting changes. The server excludes it from validation and writes, including a forged submission.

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

Choose initial focus only when it helps the user’s first task. Errors can subsequently move focus to the first invalid control.

### Initial focus [#autofocus]

Request focus when the page opens. The first visible requesting field receives it.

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

Fields occupy their parent’s grid. Fixed placement applies at all sizes; `Responsive` values adapt to container width. [Layout composition](../layouts/compose.md) covers parent columns.

### Grid span [#column_span]

Choose a fixed or responsive number of parent-grid columns for the component.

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

### Full grid row [#column_span_full]

Span every column of the parent grid at every container size.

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

### Starting grid column [#column_start]

Choose a one-based starting column, optionally with responsive values. Set a span that leaves room for other fields.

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

### Visual grid order [#column_order]

Place negative orders before unordered components and positive orders after them. Keyboard and screen-reader order still follows declarations.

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

Form actions operate on unsaved values. Text inputs can also place actions inside the input box; other controls place them beside the hint.

### Server action beside the hint [#hint_action]

Place a typed form action beside the label-row hint. It changes unsaved form state and is authorized on the server.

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

[`hint_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_action)

### Browser action beside the hint [#hint_client_action]

Place a `ClientAction` beside the hint, such as filling a slug or copying a value. Saving still validates values it sets.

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

[`hint_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.hint_client_action)

## The panel's form defaults

`Panel::form_defaults` supplies request-wide defaults. Text trims and time pickers show seconds unless overridden. `FormDefaults::new().without_trim()`, `.without_seconds()` and `.live_validation()` change those defaults. Explicit field options win. Outside a request, forms use `FormDefaults::new()`.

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

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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
- Reference: [Form actions](form-actions.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
