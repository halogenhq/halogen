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
---

`TextInput` edits a single line of text, a number or a monetary amount.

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

The column supplies the label: `Customer::email` becomes **Email**. Saving validates the input on the server and writes it through the model's setter.

**Binds to:** `String`, `i8`, `i16`, `i32`, `i64`, `u8`, `u16`, `u32`, `u64`, `usize`, `f32`, `f64`, `Decimal`, `IpAddr`, `Ipv4Addr`, `Ipv6Addr`, `PasswordHash`, and their `Option` equivalents except `Option<PasswordHash>`.

**Compiles only on:** supported text and number columns. Text-specific methods require text; numeric bounds and comparisons require numbers. `revealable` and `current_password` require `password()` first, after which `copyable` is unavailable.

<details>
<summary>A numeric bound on a text column</summary>

The compiler identifies the unsupported modifier and column type:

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
| [`default`](#default), [`default_using`](#default_using) | text or a number, or `Fn(&User) -> V` | The value a create page starts with |

`TextInput` also takes every [field option](field-basics.md#options) and, on text columns, the [text rules](validation.md#text-rules).

## Kinds of input

### `email`

Requests an email keyboard and validates email syntax on the server. Available on text columns.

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

Requests a phone keypad and validates phone-number shape. The server accepts an optional leading `+`, an initial group of one to four digits with optional parentheses, then digits, whitespace, dots, slashes or dashes. For example, `+1 555 010-0199` passes. Available on text columns.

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

Requests URL entry and requires an `http` or `https` URL on the server. Available on text columns.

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

Masks entered text and opens edit forms blank. Leaving it blank preserves the stored password. Passwords are excluded from [drafts](drafts-and-autosave.md) and are never [trimmed](#trim).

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

A `PasswordHash` column automatically uses password entry; its setter hashes the submitted plaintext. The browser receives `new-password` as its autocomplete token unless [`autocomplete`](#autocomplete) overrides it.

[`password` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.password)

### `revealable`

Adds a button to show or hide entered password text. Call `password()` first.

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

### `current_password`

Checks nonempty input against the acting user's password. It shares the panel password-change budget of five guesses per minute and requests the browser's saved password. A wrong value produces a field error. Add `required` wherever an empty value must fail. Call `password()` first.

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

Numeric columns receive numeric input automatically. Integer columns require whole numbers and take bounds in their own type. Decimal columns preserve decimal text without a floating-point conversion; their bound and step arguments use `f64`.

An empty numeric input has no value. A non-nullable numeric column therefore needs a requirement or [`default`](#default) wherever the form writes it. Integers beyond JavaScript's exact range travel as text; the server accepts either representation.

### `numeric`

Requires numeric text on a text column and requests a numeric keyboard. Numeric columns already have this behavior.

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

Requires whole numbers and sets the default arrow increment to 1. On text columns, the stored value remains text. Use text for identifiers such as postal codes with leading zeros.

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

Sets the inclusive lower bound using the column's number type.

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

Sets the inclusive upper bound.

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

Sets the browser's arrow increment. It does not impose a server constraint; use `multiple_of` for that.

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

Requires a multiple of the supplied value on the server. It also sets the arrow increment unless `step` overrides it.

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

Requires a number strictly greater than another numeric field, identified by its typed column.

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

Allows a number equal to or greater than the referenced field.

[`gte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.gte)

### `lt`

Requires a number strictly less than the referenced field, such as a sale price below the regular price.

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

Allows a number equal to or less than the referenced field.

[`lte` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.lte)

## Look

### `prefix`

Places text outside the value, in an add-on before the input.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Number input with a # add-on before it, holding order 10263."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Order;
# fn main() { let _ =
TextInput::new(Order::number).prefix("#")
# ; }
```

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix)

### `suffix`

Places text outside the value, in an add-on after the input.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Stock input holding 25 with a units add-on after it, for the Aria Wireless Headphones."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::stock).suffix("units")
# ; }
```

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.suffix)

### `prefix_icon`

Places an icon inside the input box, before its text and after any prefix add-on.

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

### `suffix_icon`

Places an icon inside the box, after its text and before any suffix add-on.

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

### `copyable`

Adds a clipboard button and confirms a successful copy with a toast. Password inputs cannot use this method and never display a copy button.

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

[Form actions](form-actions.md) can accompany the input inside its box. Other field types place actions beside the hint through [`hint_action`](field-basics.md#hint_action). An input action is visible whenever its field is visible.

### `prefix_action`

Places a typed server form action before the input.

[`prefix_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_action)

### `suffix_action`

Places a typed server form action after the input. This action capitalizes the SKU in form state; saving persists the result.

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

Places a browser-only action before the input.

[`prefix_client_action` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.prefix_client_action)

### `suffix_client_action`

Places a browser-only action after the input. This example regenerates the slug from the product name:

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

### `money`

Formats a numeric column as currency in the request's [formatting locale](../panels/time-zones.md#write-numbers-in-the-readers-locale). Pass an ISO 4217 code such as `USD`. A code other than three ASCII letters stops boot. The locale determines currency-symbol placement.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Price input showing $249.00 as US dollars for the Aria Wireless Headphones."}
# use app::*;
use halogen::form::TextInput;
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::price).money("USD").min_value(0.0)
# ; }
```

For example, `2.500,50` in Spanish and `2,500.50` in English submit the same amount. Blur applies grouping. Unparseable text reaches validation unchanged and fails rather than becoming zero. Numeric inputs also read locale separators without `money`; this method adds currency presentation. Exports retain numeric values.

[`money` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.money)

### `mask`

Controls entry using a typed mask. Choose `Money` for explicit numeric separators or `Pattern` for a text shape:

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

`Money { thousands: ',', decimal: '.', precision: 2 }` displays amounts such as `1,250.00`. Its configuration defines grouping, decimal separation and precision. The form keeps the underlying number for validation.

`Pattern::new("99999-9999")` inserts literal characters and accepts a digit at `9`, a letter at `a`, or either at `*`. The server requires the complete pattern. Supplying a mask for the wrong column type fails compilation.

[`mask` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.mask)

### `datalist`

Offers suggestions without restricting the user to them. Available on text columns.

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

Requests touch-keyboard capitalization using `Autocapitalize::Words`, `Sentences`, `Characters` or `None`. Available on text columns.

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

Identifies the value the browser may autofill through typed HTML tokens such as `Autocomplete::Name`, `Email`, `Country` and `Url`. `Autocomplete::Off` requests no autofill.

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

Character removal and trimming precede `dehydrate_state_using` and validation. [Transform values on the way in and out](transforming-values.md) explains the full sequence.

### `trim`

Removes surrounding whitespace on the server. Whitespace-only text fails `required` and becomes `None` on a nullable column. Trimming follows the panel's [form defaults](field-basics.md#the-panels-form-defaults); this method enables it for one field. Passwords retain their spaces.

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

Preserves surrounding whitespace on this field.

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

Removes every occurrence of the supplied characters before trimming. Repeated calls accumulate characters.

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

Derives text from a source field until the user edits the destination manually. Choose `Derive::Slug`, `Copy`, `Lowercase`, `Uppercase` or `Trim`; the source must be text.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Derive, TextInput};
use crate::models::Product;
# fn main() { let _ =
TextInput::new(Product::slug).derive_from(Product::name, Derive::Slug).required().unique()
# ; }
```

[Fill a field from others](transforming-values.md#fill-a-field-from-others) explains how the browser and server apply derivations.

[`derive_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.derive_from)

### `derive_from_template`

Combines source fields in a template. Each `{}` consumes the next column; `{{` and `}}` produce literal braces. A mismatch between placeholders and columns stops boot.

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

### `default`

Supplies the initial create value as text or the column's number type. [Defaults](field-basics.md#defaults) explains when omitted input uses it.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::Customer;
# fn main() { let _ =
TextInput::new(Customer::country).default("United States")
# ; }
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default)

### `default_using`

Computes the create value from the panel user when the page opens.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::TextInput;
use crate::models::{Order, User};
# fn main() { let _ =
TextInput::new(Order::notes).default_using(|user: &User| format!("Taken by {}", user.name))
# ; }
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html#method.default_using)

## Testing

Submit values with `FormData`, reload the record and compare the stored text. This test checks that surrounding name whitespace is removed. [Test forms](../testing/forms.md) covers values and errors.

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

- Reference: [`Textarea`](textarea.md), for several lines
- Reference: [Field basics](field-basics.md)
- How-to: [Validate input](validation.md)
- How-to: [Transform values on the way in and out](transforming-values.md)
- [`TextInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.TextInput.html)
