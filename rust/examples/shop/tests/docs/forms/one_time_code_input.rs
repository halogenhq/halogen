//! The test samples of docs/rust/forms/one-time-code-input.md.

mod testing {
    //#region forms/one-time-code-input/4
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
    //#endregion forms/one-time-code-input/4
}
