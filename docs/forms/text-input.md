---
title: TextInput
description: A field for one line of text, a number, a price, an email address, a URL, a phone number or a password.
type: reference
related:
  - forms/field-basics
  - forms/validation
  - forms/textarea
  - forms/transforming-values
  - testing/forms
prerequisites:
  - forms
filament: TextInput
preview: A customer's form with name, email, phone and country inputs, filled in for Ethan Carter.
---

`TextInput` is a field that edits one line of text, a number or a price.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

The field takes its label from the column, so `Customer::email` reads **Email**. When the form saves, the field's rules check the value on the server, and the model's setter writes it.

**Binds to:** `String`, `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `usize`, `f32`, `f64`, `Decimal`, `IpAddr`, `Ipv4Addr`, `Ipv6Addr`, `PasswordHash`, or an `Option` of any of them but `PasswordHash`.

**Compiles only where it makes sense.** The column's type decides which options exist: `email`, `tel`, `url`, `datalist` and `autocapitalize` need a text column; `min_value`, `step` and the comparisons need a number or a `Decimal`; `revealable` and `current_password` require calling `password()`. `copyable` is unavailable after that call, and the renderer never draws a copy button on a password input. A column of any other type, such as a `bool`, fails to compile with the note "use `Toggle` for `bool` and `DateTimePicker` for `Timestamp`".

<details>
<summary><code>min_value</code> on a text column</summary>

The compiler reports "a number modifier or constraint can't apply to a column of type `String`" and labels the call "this column isn't a number".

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

| Method | Takes | Does |
|---|---|---|
| [`email`](#email) | | Asks for an email address and checks it |
| [`tel`](#tel) | | Asks for a phone number and checks its shape |
| [`url`](#url) | | Asks for an `http` or `https` URL and checks it |
| [`password`](#password) | | Hides what's typed and never shows the stored value |
| [`revealable`](#revealable) | | Adds a button that shows the password |
| [`current_password`](#current_password) | | Checks the user's current password |
| [`money`](#money) | ISO 4217 code | Reads and displays money in the request's formatting locale |
| [`numeric`](#numeric), [`integer`](#integer) | | Asks for a number that a text column keeps as text |
| [`min_value`](#min_value), [`max_value`](#max_value) | the column's number | Bounds a number |
| [`step`](#step) | the column's number | Sets what the input's arrows add |
| [`multiple_of`](#multiple_of) | the column's number | Requires a multiple, and steps by it |
| [`gt`](#gt), [`gte`](#gte), [`lt`](#lt), [`lte`](#lte) | another number column | Compares with another field's number |
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text outside the input, such as `$` |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon inside the input's box |
| [`copyable`](#copyable) | | Adds a button that copies the value |
| [`prefix_action`](#prefix_action), [`suffix_action`](#suffix_action) | a form action type | A server action inside the input's box |
| [`prefix_client_action`](#prefix_client_action), [`suffix_client_action`](#suffix_client_action) | `ClientAction` | A browser action inside the input's box |
| [`mask`](#mask) | `Money` or `Pattern` | Shapes the text while it's typed |
| [`datalist`](#datalist) | values | Suggests values, any other still allowed |
| [`autocapitalize`](#autocapitalize) | `Autocapitalize` | Tells a phone's keyboard what to capitalize |
| [`autocomplete`](#autocomplete) | `Autocomplete` | Tells the browser what it may fill in |
| [`trim`](#trim), [`without_trim`](#without_trim) | | Turns trimming on or off for this field |
| [`strip_characters`](#strip_characters) | characters | Removes characters before the rules run |
| [`derive_from`](#derive_from), [`derive_from_template`](#derive_from_template) | columns and a `Derive` or a template | Fills the field from others as the user types |
| [`default`](#default), [`default_with`](#default_with) | text or a number, or `Fn(&User) -> V` | The value a create page starts with |

`TextInput` also takes every [field option](field-basics.md#options), and on a text column the [text rules](validation.md#text-rules), such as `max_length`, `regex` and `starts_with`.

## Kinds of input

### `email`

Asks for an email address. The browser offers its email keyboard, and the server rejects text that isn't an address. Only on a text column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::email).email().required().unique()
# ; }
```

[`email` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.email)

### `tel`

Asks for a phone number. A phone shows its number pad. The server accepts leading `+` signs, an initial group of one to four digits with optional parentheses, then digits, whitespace, dots, slashes or dashes, as in `+1 555 010-0199`. Only on a text column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::phone).tel().max_length(32)
# ; }
```

[`tel` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.tel)

### `url`

Asks for a URL, with the keyboard for one, and the server requires an `http` or `https` URL. Only on a text column.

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

### `password`

Hides what the user types. The input never shows the stored value: an edit page opens it blank, and a blank password isn't written, so a user who leaves it empty keeps the one they have. A password is never [trimmed](#trim), and the form's [draft](drafts-and-autosave.md) never holds it. Only on a text column.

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

On a `laravel::hash::PasswordHash` column the input is always a password: the column's setter hashes the text, so the database holds the hash. A password input fills the browser's `new-password` unless [`autocomplete`](#autocomplete) says otherwise.

[`password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.password)

### `revealable`

Adds a button that shows the password while the user checks what they typed. Only after `password()`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### `current_password`

Asks for the user's own current password, as a profile page does before the email address changes. The browser offers the saved password, and once the user has typed something, the server checks it against their hash, within the budget of 5 guesses a minute that the panel's password change also spends. A wrong password is an error on the field. An empty one passes, so a page that needs it in some cases adds `required` for those cases. Only after `password()`.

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

On a number column the field is a number input. Every integer column takes whole numbers only, and the bounds use the column's own number type: `min_value(0)` on an `i32` column, `min_value(0.5)` on an `f64` one. A `Decimal` column, such as a price, takes text that reads as a number and keeps its digits as typed, so no float rounds them on the way; its bounds and step are `f64`, as in `min_value(0.01)`.

An empty number input sends no number. Over a column that isn't an `Option`, the field is therefore required wherever its page writes it, unless it has a [`default`](#default). JavaScript holds integers exactly up to 2<sup>53</sup>, so a larger one, such as a big `u64` key, reaches the browser as text, and the field reads it back in either form.

### `numeric`

Asks for a number that a text column keeps as text, with a keyboard for numbers, and the server requires one. A number column does this without the option.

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

### `integer`

Asks for a whole number. On a text column the text keeps it, as a postal code of digits does; an integer column does this without the option, and its input steps by 1. Use a text column for postal codes whose leading zeros matter.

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

### `min_value`

The smallest number the field accepts, in the column's number type.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).min_value(0).suffix("units")
# ; }
```

[`min_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.min_value)

### `max_value`

The largest number the field accepts.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).prefix("$").min_value(0.0).max_value(10_000.0)
# ; }
```

[`max_value` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.max_value)

### `step`

Sets what the input's arrows add or take away, such as `0.01` for cents. Only the browser uses it; [`multiple_of`](#multiple_of) is the step the server checks.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).step(0.01)
# ; }
```

[`step` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.step)

### `multiple_of`

Requires a multiple of the number, as a product sold in packs of 6 needs. The arrows then step by it, unless `step` sets another interval.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).min_value(0).multiple_of(6)
# ; }
```

[`multiple_of` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.multiple_of)

### `gt`

Requires a number greater than another number field's value, named by its column.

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

### `gte`

Requires a number greater than or equal to another field's.

[`gte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gte)

### `lt`

Requires a number less than another field's, as a sale price stays under the regular one.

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

### `lte`

Requires a number less than or equal to another field's.

[`lte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lte)

## Look

### `prefix`

Text on a muted add-on before the input, outside the value, such as a currency sign or the start of a URL.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).prefix("#")
# ; }
```

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix)

### `suffix`

Text on a muted add-on after the input, such as a unit.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).suffix("units")
# ; }
```

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix)

### `prefix_icon`

An icon inside the input's box, before the text and after any `prefix`.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::email).email().prefix_icon(Icon::Mail)
# ; }
```

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_icon)

### `suffix_icon`

An icon inside the input's box, after the text and before any `suffix`.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::Icon;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).suffix_icon(Icon::Globe)
# ; }
```

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix_icon)

### `copyable`

Adds a button after the input that copies the value and confirms the copy with a toast, for a value the user pastes elsewhere. Not on a password, which gets no copy button.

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

Beside the hint, any field takes actions with [`hint_action`](field-basics.md#hint_action). A `TextInput` also sets them inside its box, where they read as part of the input. An action shows whenever its field shows, and [Form actions](form-actions.md) explains how to write one.

### `prefix_action`

Shows a form action that runs on the server before the input. It takes the action's type.

[`prefix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_action)

### `suffix_action`

Shows a form action that runs on the server after the input. This action puts the SKU in capitals; the user saves the form to store it.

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

### `prefix_client_action`

Shows an action that the browser runs alone, before the input.

[`prefix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_client_action)

### `suffix_client_action`

Shows an action that the browser runs alone, after the input, such as filling the slug again from a renamed product.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### `money`

Reads and displays an amount in the request's [formatting locale](../panels/time-zones.md#write-numbers-in-the-readers-locale). It takes an ISO 4217 currency code, such as `USD`, and a numeric column. A code that isn't three ASCII letters fails at boot. The currency symbol appears on the side the locale uses.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).money("USD").min_value(0.0)
# ; }
```

A Spanish reader types `2.500,50` and an English reader types `2,500.50`; both submit the JSON number 2500.50. Blur groups the amount. Text that can't be parsed reaches validation as text and fails, rather than becoming zero. Every number column's input reads locale separators this way; `money` adds the currency's presentation. Exports keep the number as a value.

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.money)

### `mask`

Shapes the text while the user types it. The server validates whatever arrives either way.

- `Money { thousands: ',', decimal: '.', precision: 2 }`, on a number or `Decimal` column, uses its fixed separators regardless of the request's locale, groups the thousands once the input loses focus, as in `1,250.00`, keeps `precision` digits after the separator, and opens a phone's number keyboard. The form keeps the number behind the text, so the rules check a number.
- `Pattern::new("99999-9999")`, on a text column, types the pattern's fixed characters for the user and refuses a character that doesn't fit its place: `9` stands for a digit, `a` for a letter and `*` for either. The server requires the whole text to match.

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

A mask of the wrong kind fails to compile: `Money` takes a number column, `Pattern` a text one.

[`mask` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.mask)

### `datalist`

Suggests values as the user types. Any other value can still be typed. Only on a text column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).datalist(["United States", "Canada", "Mexico"])
# ; }
```

[`datalist` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.datalist)

### `autocapitalize`

Tells a phone's keyboard what to capitalize: `Autocapitalize::Words` for each word of a name, `Sentences`, `Characters`, or `None` for a code or a handle. Only on a text column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Autocapitalize, TextInput};
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).autocapitalize(Autocapitalize::Words)
# ; }
```

[`autocapitalize` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.autocapitalize)

### `autocomplete`

Names what the browser may fill in from what it knows, with the HTML standard's tokens as a typed enum, from `Autocomplete::Name` and `Autocomplete::Email` to `Autocomplete::Country` and `Autocomplete::Url`. `Autocomplete::Off` asks it to fill nothing.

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

Cleaning runs first on the value's way to the database, before the field's `dehydrate_state` and its rules, so the rules see the cleaned text (see [Transform values on the way in and out](transforming-values.md)).

### `trim`

A text input trims the whitespace at both ends of its text on the server before the form validates it. A name of spaces alone has no value, so `required` fails on it, and on an `Option` column it's stored as `None`, like an empty input. Trimming is on unless the panel's [form defaults](field-basics.md#the-panels-form-defaults) turn it off; `trim()` turns it back on for one field. A password is never trimmed, since its spaces belong to it.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::name).trim()
# ; }
```

[`trim` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.trim)

### `without_trim`

Keeps the field's whitespace, for text where it counts.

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

### `strip_characters`

Removes each listed character wherever it appears, before the trim and the rules. Each call adds to the characters of the calls before it.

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

### `derive_from`

Fills the field from another text field as the user types, until the user edits it by hand: `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`. Only from a text column.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::slug).derive_from(Product::name, Derive::Slug).required().unique()
# ; }
```

[Fill a field from others](transforming-values.md#fill-a-field-from-others) covers what the browser and the server do with it.

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from)

### `derive_from_template`

Fills the field from a template of several fields: each `{}` takes the next column's value, and `{{` and `}}` write braces.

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

A template whose `{}` don't match its columns one for one stops the panel's boot.

[`derive_from_template` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from_template)

## Defaults

### `default`

The value every create page starts with: text on a text column, a number in the column's own type on a number column.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).default("United States")
# ; }
```

[Defaults](field-basics.md#defaults) explains when a create writes it.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### `default_with`

The value a create page starts with for the user who opens it.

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

Send the form's values with `FormData` and check what the database holds. A customer's name is saved without the spaces the team pasted around it:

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

[Test forms](../testing/forms.md) covers the field states a page sends and the errors a save returns.

## See also

- Reference: [`Textarea`](textarea.md), for several lines
- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- [`TextInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html)
