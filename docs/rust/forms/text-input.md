---
title: TextInput
description: TextInput edits one line of text, a number, an address or a password.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: TextInput
---

`TextInput` edits one line of text, a number, an address or a password.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with name, email, phone and country inputs, filled in for Ethan Carter."}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::phone).tel().max_length(32).copyable(),
            TextInput::new(Customer::country).required().max_length(100),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

**Binds to:** text, supported integers, `f32`, `f64`, `Decimal`, IP address types and nullable equivalents; `PasswordHash` uses password entry.

**Compiles only on:** the input’s supported column type. Text modifiers require `Text`; numeric bounds require `Numeric`. Call `password()` before `revealable` or `current_password`; copying is unavailable on that typestate. The server decodes input before model setters run.

<details>
<summary>Compiler rejection</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;

fn main() {
    let _ = TextInput::new(Customer::name).min_value(1);
}
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Email addresses](#email) | `email` |  | Request email entry and validate its syntax on the server. |
| [Telephone numbers](#tel) | `tel` |  | Request a telephone keypad and validate number shape. |
| [Web addresses](#url) | `url` |  | Request URL entry and require an `http` or `https` address on the server. |
| [Password entry](#password) | `password` |  | Mask entered text and omit the stored value from Edit. |
| [Password visibility](#revealable) | `revealable` | — | Add a button to show and hide the entered password. |
| [Current password verification](#current_password) | `current_password` | — | Check nonempty input against the acting user’s hash. |
| [Locale-aware currency](#money) | `money` | ISO 4217 code | Display a number as currency in the request’s formatting locale and submit the underlying amount. |
| [Numeric text](#numeric) | `numeric` |  | Request a numeric keyboard and require numeric text. |
| [Whole numbers](#integer) | `integer` |  | Require integer input and use a default increment of one. |
| [Minimum value](#min_value) | `min_value` | the column's number | Set an inclusive lower numeric bound, checked by the server as well as the control. |
| [Maximum value](#max_value) | `max_value` | the column's number | Set an inclusive upper numeric bound, checked by the server as well as the control. |
| [Movement increment](#step) | `step` | the column's number | Set the amount added by a control movement. |
| [Required multiples](#multiple_of) | `multiple_of` | the column's number | Require a multiple of the supplied divisor on the server. |
| [Greater than another field](#gt) | `gt` | another number column | Require a number strictly greater than the referenced numeric field, using typed columns of the same form. |
| [At least another field](#gte) | `gte` | another number column | Require a number greater than or equal to the referenced numeric field. |
| [Less than another field](#lt) | `lt` | another number column | Require a number strictly less than the referenced numeric field. |
| [At most another field](#lte) | `lte` | another number column | Require a number less than or equal to the referenced numeric field. |
| [Leading text](#prefix) | `prefix` | `impl Into<String>` | Display text before the control without including that text in the submitted value. |
| [Trailing text](#suffix) | `suffix` | `impl Into<String>` | Display text after the control without including that text in the submitted value. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Draw an `Icon` before the input value, after any leading text. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Draw an `Icon` after the input value, before any trailing text. |
| [Copy button](#copyable) | `copyable` | — | Add a clipboard button for the value. |
| [Leading server action](#prefix_action) | `prefix_action` | Action type parameter | Place a typed form action inside the box before the input. |
| [Trailing server action](#suffix_action) | `suffix_action` | Action type parameter | Place a typed form action inside the box after the input. |
| [Leading browser action](#prefix_client_action) | `prefix_client_action` | `ClientAction` | Place a `ClientAction` inside the box before the input. |
| [Trailing browser action](#suffix_client_action) | `suffix_client_action` | `ClientAction` | Place a `ClientAction` inside the box after the input, such as regenerating a slug from a name. |
| [Input masks](#mask) | `mask` | `Money` or `Pattern` | Use `Money` for fixed numeric separators or `Pattern` for text. |
| [Suggested text](#datalist) | `datalist` | values | Offer text suggestions while accepting values outside the suggestion list. |
| [Touch-keyboard capitalization](#autocapitalize) | `autocapitalize` | `Autocapitalize` | Request `Autocapitalize::Words`, `Sentences`, `Characters` or `None`. |
| [Browser autofill](#autocomplete) | `autocomplete` | `Autocomplete` | Identify the value with typed HTML autocomplete tokens. |
| [Whitespace removal](#trim) | `trim` |  | Remove surrounding whitespace before validation. |
| [Preserved whitespace](#without_trim) | `without_trim` | — | Keep leading and trailing whitespace for this field, overriding the panel’s trimming default. |
| [Character removal](#strip_characters) | `strip_characters` | characters | Remove every occurrence of the supplied characters before trimming and validation. |
| [Derived text](#derive_from) | `derive_from` | columns and a `Derive` or a template | Fill text from another typed column with `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`. |
| [Text from a template](#derive_from_template) | `derive_from_template` | columns and a `Derive` or a template | Combine typed source columns in a template. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Kinds of input

The column selects numeric or text entry. These modifiers refine keyboard behaviour and add validation for particular values.

### Email addresses [#email]

Request email entry and validate its syntax on the server. This modifier requires a text column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::email).email().required().unique()
# ; }
```

[`email` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.email)

### Telephone numbers [#tel]

Request a telephone keypad and validate number shape. The accepted shape permits a leading plus, digit groups, parentheses, spaces, dots, slashes and dashes.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().max_length(32)
# ; }
```

[`tel` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.tel)

### Web addresses [#url]

Request URL entry and require an `http` or `https` address on the server.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct SupplierInput {
    website: Option<String>,
}
# fn main() { let _ =
TextInput::new(SupplierInput::website).url().max_length(255)
# ; }
```

[`url` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.url)

### Password entry [#password]

Mask entered text and omit the stored value from Edit. A blank submission preserves the password. Passwords retain whitespace and stay out of drafts.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Operation, TextInput};
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct TeamMember {
    password: String,
}
# fn main() { let _ =
TextInput::new(TeamMember::password)
    .password()
    .revealable()
    .required_on(Operation::Create)
    .min_length(12)
# ; }
```

[`password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.password)

### Password visibility [#revealable]

Add a button to show and hide the entered password. Call `password()` first to obtain the required typestate.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="An empty Password input with a show-password button, on a new team member form."}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct TeamMember {
    password: String,
}
# fn main() { let _ =
TextInput::new(TeamMember::password).password().revealable()
# ; }
```

[`revealable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.revealable)

### Current password verification [#current_password]

Check nonempty input against the acting user’s hash. The budget is five guesses per minute; add `required` to refuse an empty value. Call `password()` first.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct Account {
    current_password: String,
}
# fn main() { let _ =
TextInput::new(Account::current_password).password().current_password()
# ; }
```

[`current_password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.current_password)

## Numbers

Numeric columns use numeric entry automatically. Integer bounds take the column’s integer type; decimal bounds take `f64`. Decimal values retain decimal text, and large integers can travel as text. Empty numeric values need a requirement or a default when the column is non-nullable.

### Numeric text [#numeric]

Request a numeric keyboard and require numeric text. A text column keeps text; numeric columns already use numeric entry.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ShippingInput {
    weight_kg: String,
}
# fn main() { let _ =
TextInput::new(ShippingInput::weight_kg).numeric()
# ; }
```

[`numeric` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.numeric)

### Whole numbers [#integer]

Require integer input and use a default increment of one. A text column still stores text, preserving identifiers with leading zeros.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct AddressInput {
    postal_code: String,
}
# fn main() { let _ =
TextInput::new(AddressInput::postal_code).integer().length(5)
# ; }
```

[`integer` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.integer)

### Minimum value [#min_value]

Set an inclusive lower numeric bound, checked by the server as well as the control.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).min_value(0).suffix("units")
# ; }
```

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.min_value)

### Maximum value [#max_value]

Set an inclusive upper numeric bound, checked by the server as well as the control.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).prefix("$").min_value(0.0).max_value(10_000.0)
# ; }
```

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_value)

### Movement increment [#step]

Set the amount added by a control movement. This is a browser affordance; use a validation rule to require multiples on the server.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).step(0.01)
# ; }
```

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.step)

### Required multiples [#multiple_of]

Require a multiple of the supplied divisor on the server. The browser also uses that increment unless `step` overrides it.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).min_value(0).multiple_of(6)
# ; }
```

[`multiple_of` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.multiple_of)

### Greater than another field [#gt]

Require a number strictly greater than the referenced numeric field, using typed columns of the same form.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct SaleInput {
    regular_price: Decimal,
    sale_price: Decimal,
}
# fn main() { let _ =
TextInput::new(SaleInput::regular_price).gt(SaleInput::sale_price)
# ; }
```

[`gt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gt)

### At least another field [#gte]

Require a number greater than or equal to the referenced numeric field.

[`gte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gte)

### Less than another field [#lt]

Require a number strictly less than the referenced numeric field.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct SaleInput {
    regular_price: Decimal,
    sale_price: Decimal,
}
# fn main() { let _ =
TextInput::new(SaleInput::sale_price).lt(SaleInput::regular_price)
# ; }
```

[`lt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lt)

### At most another field [#lte]

Require a number less than or equal to the referenced numeric field.

[`lte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lte)

## Look

These options change the control’s presentation. They do not change the value stored by the model.

### Leading text [#prefix]

Display text before the control without including that text in the submitted value.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Number input with a # add-on before it, holding order 10263."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).prefix("#")
# ; }
```

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix)

### Trailing text [#suffix]

Display text after the control without including that text in the submitted value.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock input holding 25 with a units add-on after it, for the Aria Wireless Headphones."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).suffix("units")
# ; }
```

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix)

### Leading icon [#prefix_icon]

Draw an `Icon` before the input value, after any leading text.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="An Email input with an envelope icon before ethan.carter@example.com inside its box."}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::email).email().prefix_icon(Icon::Mail)
# ; }
```

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_icon)

### Trailing icon [#suffix_icon]

Draw an `Icon` after the input value, before any trailing text.

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A Country input holding United States with a globe icon at the end of its box."}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).suffix_icon(Icon::Globe)
# ; }
```

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_icon)

### Copy button [#copyable]

Add a clipboard button for the value. Password typestates do not expose this method.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().copyable()
# ; }
```

[`copyable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.copyable)

## Actions in the box

Input actions use the containing form’s unsaved values. [Form actions](form-actions.md) explains server authorization and browser-only alternatives.

### Leading server action [#prefix_action]

Place a typed form action inside the box before the input. It changes unsaved state; the resource save persists changes.

[`prefix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_action)

### Trailing server action [#suffix_action]

Place a typed form action inside the box after the input. Its authorization runs before its handler.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::action::FormAction;
use halogen::form::{FormState, TextInput};
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;

use crate::models::{Product, User};

#[derive(Action)]
struct NormalizeSku;

impl FormAction<Product> for NormalizeSku {
    type User = User;

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
    }

    async fn authorize(user: &User, _product: Option<&Product>) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        })
    }

    async fn handle(
        state: &mut FormState<Product>,
        _user: &User,
    ) -> laravel::Result<ActionResult> {
        if let Some(sku) = state.get(Product::sku) {
            state.set(Product::sku, sku.to_uppercase());
        }
        Ok(ActionResult::none())
    }
}

# fn main() { let _ =
TextInput::new(Product::sku).suffix_action::<NormalizeSku>()
# ; }
```

[`suffix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_action)

### Leading browser action [#prefix_client_action]

Place a `ClientAction` inside the box before the input. Values it sets still pass validation on save.

[`prefix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_client_action)

### Trailing browser action [#suffix_client_action]

Place a `ClientAction` inside the box after the input, such as regenerating a slug from a name.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Slug input holding aria-wireless-headphones with a wand button inside its box that fills it from the name."}
# use app::*;
use halogen::Icon;
use halogen::action::ClientAction;
use halogen::form::{Derive, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::slug).suffix_client_action(
    ClientAction::set("Generate from name", Product::slug, Product::name, Derive::Slug)
        .icon(Icon::WandSparkles),
)
# ; }
```

[`suffix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_client_action)

## Typing

Input affordances help entry; server validation decides whether the value is accepted.

### Locale-aware currency [#money]

Display a number as currency in the request’s formatting locale and submit the underlying amount. The currency must be three ASCII letters or boot fails. Unparseable input fails validation rather than becoming zero.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Price input showing $249.00 as US dollars for the Aria Wireless Headphones."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).money("USD").min_value(0.0)
# ; }
```

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.money)

### Input masks [#mask]

Use `Money` for fixed numeric separators or `Pattern` for text. Pattern slots use `9` for a digit, `a` for a letter and `*` for either; the server requires a complete pattern.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Money, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).prefix("$").min_value(0.0).mask(Money {
    thousands: ',',
    decimal: '.',
    precision: 2,
})
# ; }
```

[`mask` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.mask)

### Suggested text [#datalist]

Offer text suggestions while accepting values outside the suggestion list. Use select options when the choice must be restricted.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).datalist(["United States", "Canada", "Mexico"])
# ; }
```

[`datalist` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.datalist)

### Touch-keyboard capitalization [#autocapitalize]

Request `Autocapitalize::Words`, `Sentences`, `Characters` or `None`. This guides entry without changing the server’s stored text.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Autocapitalize, TextInput};
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).autocapitalize(Autocapitalize::Words)
# ; }
```

[`autocapitalize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocapitalize)

### Browser autofill [#autocomplete]

Identify the value with typed HTML autocomplete tokens. Password entry defaults to `new-password`; use `Autocomplete::Off` to request no autofill.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Autocomplete, TextInput};
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).autocomplete(Autocomplete::CountryName)
# ; }
```

[`autocomplete` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocomplete)

## Cleaning the value

Cleaning runs before validation. The [value lifecycle](form-state.md) distinguishes cleaning, decoding and persistence.

### Whitespace removal [#trim]

Remove surrounding whitespace before validation. Whitespace-only nullable text becomes `None`; passwords preserve their spaces.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).trim()
# ; }
```

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.trim)

### Preserved whitespace [#without_trim]

Keep leading and trailing whitespace for this field, overriding the panel’s trimming default.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct GiftInput {
    engraving: String,
}
# fn main() { let _ =
TextInput::new(GiftInput::engraving).without_trim()
# ; }
```

[`without_trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.without_trim)

### Character removal [#strip_characters]

Remove every occurrence of the supplied characters before trimming and validation. Repeated calls add characters to remove.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().strip_characters(["(", ")", "-", " "])
# ; }
```

[`strip_characters` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.strip_characters)

## Filling from other fields

Derivation follows source values until the user edits the destination. The [transformation guide](transforming-values.md) covers save-time behaviour.

### Derived text [#derive_from]

Fill text from another typed column with `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`. A manual destination edit stops browser derivation.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::slug).derive_from(Product::name, Derive::Slug).required().unique()
# ; }
```

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from)

### Text from a template [#derive_from_template]

Combine typed source columns in a template. Each `{}` consumes one source; `{{` and `}}` escape braces. Mismatched placeholders stop boot.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ListingInput {
    name: String,
    brand: String,
    title: String,
}
# fn main() { let _ =
TextInput::new(ListingInput::title)
    .derive_from_template((ListingInput::brand, ListingInput::name), "{} {}")
# ; }
```

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from_template)

## Defaults

Defaults initialize a Create form and supply omitted writable values. They do not replace an existing Edit value.

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).default("United States")
# ; }
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::{Order, User};
# fn main() { let _ =
TextInput::new(Order::notes).default_with(|user: &User| format!("Taken by {}", user.name))
# ; }
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_with)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_name_is_saved_without_its_spaces(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .store::<CustomerResource>(
            FormData::new()
                .set(Customer::name, "  Ada Lovelace  ")
                .set(Customer::email, "ada@example.com")
                .set(Customer::country, "United Kingdom"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect_contains("/edit");
    app.assert_database_has("customers", json!({ "name": "Ada Lovelace" })).await;
    Ok(())
}
```

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
