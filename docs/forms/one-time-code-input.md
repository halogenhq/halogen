---
title: OneTimeCodeInput
description: A field for a one-time code of digits, one box per digit, that fills from a paste or the phone's autofill.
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

![A modal headed "Confirm the phone number" with six empty boxes for the code](/previews/forms/one-time-code-input.png)

## Usage

Shop texts a customer a code when the team changes their phone number, and keeps it in the cache for ten minutes. The customer reads it out on the phone, and the team types it into the **Confirm phone** action's modal on the customer's row:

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

The boxes take digits only. A pasted code fills every box at once, and so does a phone that offers the code from a text message. The server requires exactly as many digits as there are boxes, leading zeros kept, so `012345` is a code and `12345` isn't.

**Binds to:** `String` or `Option<String>`: a model's text column, an action's input or a schema page's data.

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

```rust,standalone_crate
# use app::*;
# use halogen::form::OneTimeCodeInput;
# use serde::{Deserialize, Serialize};
# #[derive(halogen::Input, Serialize, Deserialize)]
# struct ConfirmPhoneInput { code: String }
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).length(8)
# ; }
```

A code that isn't that long, or holds anything but digits, fails with "The code field must be 8 digits." A length of 0 panics as the panel builds the form, so the panel fails to boot.

[`length` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.length)

### `submit_on_completion`

Submits the form as soon as the last digit is in, which suits a form that holds the code alone, as the modal above does. The user can still press the submit button.

```rust,standalone_crate
# use app::*;
# use halogen::form::OneTimeCodeInput;
# use serde::{Deserialize, Serialize};
# #[derive(halogen::Input, Serialize, Deserialize)]
# struct ConfirmPhoneInput { code: String }
# fn main() { let _ =
OneTimeCodeInput::new(ConfirmPhoneInput::code).submit_on_completion()
# ; }
```

[`submit_on_completion` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html#method.submit_on_completion)

## Testing

Run the action with its input and check the error on the field when the code is wrong:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
# use halogen::form::OneTimeCodeInput;
# use halogen::{Action, ActionDefinition, ActionResult, Input};
# use laravel::auth::Access;
# use serde::{Deserialize, Serialize};
# #[derive(Action)]
# pub struct ConfirmPhone;
# #[derive(Input, Serialize, Deserialize)]
# pub struct ConfirmPhoneInput { pub code: String }
# impl Action<CustomerResource> for ConfirmPhone {
#     type Input = ConfirmPhoneInput;
#     fn definition(
#         definition: ActionDefinition<Customer, ConfirmPhoneInput>,
#     ) -> ActionDefinition<Customer, ConfirmPhoneInput> {
#         definition.schema((OneTimeCodeInput::new(ConfirmPhoneInput::code).required(),))
#     }
#     async fn authorize(_: &User, _: &Customer) -> laravel::Result<Access> { Ok(Access::allow()) }
#     async fn handle(_: &mut Customer, _: &User, _: ConfirmPhoneInput) -> laravel::Result<ActionResult> {
#         Ok(ActionResult::none())
#     }
# }

#[laravel::test]
async fn a_short_code_is_refused(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    app.halogen()
        .call_action::<CustomerResource, ConfirmPhone>(
            customer.id,
            ConfirmPhoneInput { code: "12345".into() },
        )
        .acting_as(&staff)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["code"]);
    Ok(())
}
```

[Test actions](../testing/actions.md) covers an action's runs and their results.

## See also

- How-to: [Ask for input in a modal](../actions/modals.md)
- How-to: [Multi-factor authentication](../users-and-access/mfa.md)
- Reference: [Field basics](field-basics.md)
- [`OneTimeCodeInput` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.OneTimeCodeInput.html)
