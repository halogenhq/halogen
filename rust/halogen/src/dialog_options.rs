// The options that the dialog of an export or an import collects, a typed input, and the settings that read them.

use std::any::{Any, TypeId, type_name};
use std::fmt;
use std::sync::Arc;

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use crate::action::Input;
use crate::action::run::{RunInput, assert_no_option_forms, assert_no_uploads, check_modal, validated};
use crate::form::{Form, FormComponent, FormSpec, IntoComponents};

// The options that a user chose, as their input.
pub(crate) type Options = Arc<dyn Any + Send + Sync>;

/// The form of the options that a dialog asks for, and the input that their values make.
#[derive(Clone)]
pub struct OptionsForm {
    form: Arc<FormSpec>,
    input: TypeId,
    decode: fn(Map<String, Value>) -> laravel::Result<Options>,
}

impl OptionsForm {
    #[track_caller]
    pub(crate) fn new<I: Input + Sync>(action: &str, components: impl IntoComponents<dyn FormComponent<I>>) -> Self {
        let mut form: FormSpec = Form::<I>::new().into();
        form.add(components.into_components());
        check_modal(action, Some(&form));
        assert_no_option_forms(action, Some(&form));
        assert_no_uploads(action, Some(&form), "an export's and an import's options");
        if let Some(field) = form.fields().find(|field| field.is_current_password()) {
            panic!(
                "the action `{action}`'s options take the current password in `{}`, which a queue doesn't keep: drop \
                 the field",
                field.name(),
            );
        }
        Self {
            form: Arc::new(form),
            input: TypeId::of::<I>(),
            decode: |values| Ok(Arc::new(I::decode(values)?)),
        }
    }

    pub(crate) fn form(&self) -> &FormSpec {
        &self.form
    }

    pub(crate) fn decode(&self, values: &Map<String, Value>) -> laravel::Result<Options> {
        (self.decode)(values.clone())
    }

    async fn valid<U: Send + Sync + 'static>(
        &self,
        user: &U,
        values: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        // An export's or an import's route takes no Precognition request.
        let values = validated(Some(&self.form), user, RunInput::new(values)).await?;
        // A value that its field's type can't hold fails here, rather than in a job.
        self.decode(&values)?;
        Ok(values)
    }
}

impl fmt::Debug for OptionsForm {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("OptionsForm").finish_non_exhaustive()
    }
}

// The values of `form` that `user` chose, once they are valid. The dialog shows the form beside fields of its own, so an
// error goes under `options.{field}`.
pub(crate) async fn choose<U: Send + Sync + 'static>(
    form: Option<&OptionsForm>,
    user: &U,
    values: Option<Map<String, Value>>,
) -> laravel::Result<Map<String, Value>> {
    let Some(form) = form else {
        return Ok(Map::new());
    };
    let values = form.valid(user, values.unwrap_or_default()).await;
    values.map_err(|error| match error.downcast_ref::<InvalidInput>() {
        Some(invalid) => {
            let mut errors = InvalidInput::new();
            for (path, messages) in invalid.errors() {
                for message in messages {
                    errors.add(format!("options.{path}"), message);
                }
            }
            errors.into()
        }
        None => error,
    })
}

// A setting that a closure makes from the options of the input that it reads.
pub(crate) struct FromOptions<T> {
    input: TypeId,
    name: &'static str,
    make: Arc<dyn Fn(Options) -> T + Send + Sync>,
}

impl<T> FromOptions<T> {
    pub(crate) fn new<I: Input + Sync>(make: impl Fn(Arc<I>) -> T + Send + Sync + 'static) -> Self {
        Self {
            input: TypeId::of::<I>(),
            name: type_name::<I>(),
            make: Arc::new(move |options| make(options.downcast().expect("the options that the boot checked"))),
        }
    }

    pub(crate) fn of(&self, options: &Options) -> T {
        (self.make)(Arc::clone(options))
    }

    // The problem of a setting that reads other options than `form` collects.
    pub(crate) fn problem(&self, form: Option<&OptionsForm>) -> Option<String> {
        let input = self.name.rsplit("::").next().unwrap_or(self.name);
        match form {
            Some(form) if form.input == self.input => None,
            Some(_) => Some(format!("reads `{input}`, which isn't the input of its `options`")),
            None => Some(format!(
                "reads `{input}`, which the dialog doesn't collect: add its fields with `options::<{input}>`"
            )),
        }
    }
}

impl<T> Clone for FromOptions<T> {
    fn clone(&self) -> Self {
        Self {
            input: self.input,
            name: self.name,
            make: Arc::clone(&self.make),
        }
    }
}

// A setting that is the same for every user, or that their options make.
#[derive(Clone)]
pub(crate) enum Setting<T> {
    Fixed(T),
    FromOptions(FromOptions<T>),
}

impl<T: Clone> Setting<T> {
    // None for the options' own without any, as in the dialog before the user chose them.
    pub(crate) fn of(&self, options: Option<&Options>) -> Option<T> {
        match self {
            Self::Fixed(setting) => Some(setting.clone()),
            Self::FromOptions(setting) => options.map(|options| setting.of(options)),
        }
    }

    pub(crate) fn problem(&self, form: Option<&OptionsForm>) -> Option<String> {
        match self {
            Self::Fixed(_) => None,
            Self::FromOptions(setting) => setting.problem(form),
        }
    }
}

#[cfg(test)]
pub(crate) mod fixtures {
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::action::InputField;
    use crate::form::Toggle;

    #[derive(Serialize, Deserialize)]
    pub(crate) struct Loudness {
        pub(crate) loud: bool,
    }

    impl Input for Loudness {}

    pub(crate) const LOUD: InputField<Loudness, bool> = InputField::new("loud");

    impl Loudness {
        pub(crate) fn of(&self, text: &str) -> String {
            if self.loud {
                text.to_uppercase()
            } else {
                text.to_owned()
            }
        }
    }

    pub(crate) fn loudness() -> OptionsForm {
        OptionsForm::new::<Loudness>("export", (Toggle::new(LOUD),))
    }

    pub(crate) fn chosen(loud: bool) -> Options {
        let values = Map::from_iter([("loud".to_owned(), Value::Bool(loud))]);
        loudness().decode(&values).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    use super::*;
    use crate::action::InputField;
    use crate::form::TextInput;

    #[derive(Serialize, Deserialize)]
    struct Signature {
        password: String,
    }

    impl Input for Signature {}

    #[test]
    #[should_panic(expected = "the action `export`'s options take the current password in `password`")]
    fn options_take_no_current_password() {
        let password = InputField::<Signature, String>::new("password");
        OptionsForm::new::<Signature>("export", (TextInput::new(password).password().current_password(),));
    }
}
