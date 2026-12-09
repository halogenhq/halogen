---
title: OneTimeCodeInput
description: Enter a code of digits in separate boxes, with paste, autofill and optional submission on completion.
type: reference
related:
  - forms/field-basics
  - actions/modals
  - users-and-access/mfa
  - forms/text-input
prerequisites:
  - forms
filament: OneTimeCodeInput
---

`OneTimeCodeInput` is a field that asks for a one-time code of digits, with one box per digit.

## Usage

Use an action to check a code sent to a customer. This **Confirm phone** action reads the code from the cache and consumes it on the first attempt. Your application sends the code and stores it under `customers:{id}:phone-code` before the team opens the modal:

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs"}
# use app::*;
use halogen::form::OneTimeCodeInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::cache;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::admin::resources::CustomerResource;
use crate::models::{Customer, User};

#[derive(Action)]
pub struct ConfirmPhone;

#[derive(Input, Serialize, Deserialize)]
pub struct ConfirmPhoneInput {
    pub code: String,
}

impl Action<CustomerResource> for ConfirmPhone {
    type Input = ConfirmPhoneInput;

    fn definition(
        definition: ActionDefinition<Customer, ConfirmPhoneInput>,
    ) -> ActionDefinition<Customer, ConfirmPhoneInput> {
        definition
            .icon(Icon::Smartphone)
            .schema((OneTimeCodeInput::new(ConfirmPhoneInput::code)
                .label("Code")
                .required()
                .submit_on_completion(),))
            .modal_heading("Confirm the phone number")
            .modal_description("Ask the customer for the code we texted them.")
    }

    async fn authorize(_user: &User, customer: &Customer) -> laravel::Result<Access> {
        Ok(match customer.phone {
            Some(_) => Access::allow(),
            None => Access::deny("The customer has no phone number."),
        })
    }

    async fn handle(
        customer: &mut Customer,
        _user: &User,
        input: ConfirmPhoneInput,
    ) -> laravel::Result<ActionResult> {
        let key = format!("customers:{}:phone-code", customer.id);
        let sent: Option<String> = cache::pull(&key).await?;
        if sent.as_deref() != Some(input.code.as_str()) {
            let mut errors = InvalidInput::new();
            errors.add("code", "The code doesn't match. Text the customer a new one.");
            return Err(errors.into());
        }
        Ok(ActionResult::success("Phone number confirmed."))
    }
}
# fn main() {}
```

`CustomerResource`'s `record_actions` lists it with `actions.add::<ConfirmPhone>()`, which puts it on each row (see [Ask for input in a modal](../actions/modals.md)).

The boxes take digits only. A pasted code fills every box at once, and so does a phone that offers the code from a text message. A nonempty code must contain exactly as many digits as there are boxes, leading zeros kept, so `012345` is a code and `12345` isn't.

**Binds to:** text columns (`String`, `Option<String>` or `PasswordHash`), action inputs and schema page data. Use `String` so leading zeros survive. A numeric column fails to compile with "a text field can't edit a column of type …".

The panel's own [multi-factor challenge](../users-and-access/mfa.md) and its set-up ask for their codes with this field.

## Options

| Method | Takes | Does |
|---|---|---|
| [`length`](#length) | `u8` | How many digits the code has, 6 unless set |
| [`submit_on_completion`](#submit_on_completion) | | Submits the form once the last digit is in |

`OneTimeCodeInput` also takes every [field option](field-basics.md#options), such as `label`, `required` and `helper_text`. It takes no text rules, no trimming and no default: the code is digits, and the user types it each time.

## The code

### `length`

Asks for that many digits, one box each, rather than 6.

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs"}
# use app::*;
use halogen::form::OneTimeCodeInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).length(8)
# ; }
```

A nonempty code that isn't that long, or holds anything but digits, fails with "The code field must be 8 digits." Add `required()` to reject an empty code. A length of 0 panics as the panel builds the form, so the panel fails to boot.

[`length` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.length)

### `submit_on_completion`

Submits the form as soon as the last digit is in, which suits a form that holds the code alone, as the modal above does. The user can still press the submit button.

```rust,standalone_crate {title="src/admin/actions/confirm_phone.rs"}
# use app::*;
use halogen::form::OneTimeCodeInput;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).submit_on_completion()
# ; }
```

[`submit_on_completion` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.submit_on_completion)

## Testing

Check the field's rules with a short code and a code whose first digit is zero:

```rust,no_run,test_harness {title="tests/phone_codes.rs"}
use halogen::form::{Form, OneTimeCodeInput};
use laravel::validation::Rules;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ConfirmPhoneInput {
    code: String,
}

#[laravel::test]
async fn a_code_keeps_its_leading_zero() {
    let form = Form::<ConfirmPhoneInput>::new()
        .components((OneTimeCodeInput::new(ConfirmPhoneInput::code).required(),));
    let field = form.fields().next().expect("the code field");
    let rules = Rules::new().field(field.name(), field.rules());

    let short = [("code".into(), "12345".into())].into_iter().collect();
    let complete = [("code".into(), "012345".into())].into_iter().collect();
    assert!(rules.validate(&short).await.is_err());
    assert!(rules.validate(&complete).await.is_ok());
}
```

[Test actions](../testing/actions.md) covers an action's runs and their results.

## See also

- How-to: [Ask for input in a modal](../actions/modals.md)
- How-to: [Multi-factor authentication](../users-and-access/mfa.md)
- Reference: [Field basics](field-basics.md)
- [`OneTimeCodeInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html)
