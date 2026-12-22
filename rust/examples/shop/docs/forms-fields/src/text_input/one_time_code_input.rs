//! The samples of docs/forms/one-time-code-input.md.

pub mod usage {
    //#region forms/text-input/one-time-code-input-1
    use halogen::form::*;

    #[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
    pub struct ConfirmPhoneInput {
        pub code: String,
    }

    pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
        form.components((OneTimeCodeInput::new(ConfirmPhoneInput::code)
            .label("Code")
            .required(),))
    }
    //#endregion forms/text-input/one-time-code-input-1
}

pub mod length {
    //#region forms/text-input/one-time-code-input-2
    use halogen::form::{Form, OneTimeCodeInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ConfirmPhoneInput {
        code: String,
    }

    pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
        form.components((OneTimeCodeInput::new(ConfirmPhoneInput::code).length(8),))
    }
    //#endregion forms/text-input/one-time-code-input-2
}

pub mod submit_completion {
    //#region forms/text-input/one-time-code-input-3
    use halogen::form::{Form, OneTimeCodeInput};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ConfirmPhoneInput {
        code: String,
    }

    pub fn form(form: Form<ConfirmPhoneInput>) -> Form<ConfirmPhoneInput> {
        form.components((OneTimeCodeInput::new(ConfirmPhoneInput::code)
            .required()
            .submit_on_completion(),))
    }
    //#endregion forms/text-input/one-time-code-input-3
}
