use std::marker::PhantomData;

use crate::form::{DefaultWith, Field, FormValue, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// A checkbox, bound to a `bool` column. It starts unchecked, so a create that leaves it out
/// writes `false`.
pub struct Checkbox<M> {
    spec: CheckboxSpec,
    model: PhantomData<fn() -> M>,
}

struct CheckboxSpec {
    field: Field,
    accepted: bool,
    declined: bool,
}

impl<M> std::fmt::Debug for Checkbox<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Checkbox")
            .field("accepted", &self.spec.accepted)
            .field("declined", &self.spec.declined)
            .finish_non_exhaustive()
    }
}

impl<M> Checkbox<M> {
    /// A checkbox that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        let mut field = Field::of(&column, false);
        field.set_json_schema(<bool as FormValue>::json_schema);
        field.set_default(false.into());
        Self {
            spec: CheckboxSpec {
                field,
                accepted: false,
                declined: false,
            },
            model: PhantomData,
        }
    }

    /// Sets whether the box starts checked, which a create also writes when the input leaves it out.
    pub fn default(mut self, checked: bool) -> Self {
        self.spec.field.set_default(checked.into());
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.is_editor()))`. A create also writes it when
    /// the input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U: Send + Sync + 'static>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = bool> + Send + Sync + 'static,
    ) -> Self {
        self.spec
            .field
            .set_default_with(default, |checked| Some(checked.into()));
        self
    }
}

impl CheckboxSpec {
    fn to_builtin(&self) -> schema::Checkbox {
        schema::Checkbox {
            field: self.field.base(),
            accepted: self.accepted,
        }
    }
}

field!(Checkbox, CheckboxSpec);
consent!(Checkbox, "checkbox");

macro_rules! consent {
    ($ty:ident, $what:literal) => {
        impl<M> $ty<M> {
            /// Requires the field to be on, both in the browser and through the `accepted` rule, such
            /// as for agreeing to terms.
            ///
            /// # Panics
            ///
            /// When the field is [`declined`](Self::declined), so that the panel fails to boot.
            #[track_caller]
            pub fn accepted(mut self) -> Self {
                let name = self.spec.field.name();
                assert!(
                    !self.spec.declined,
                    "the `{name}` {} can't be both accepted and declined",
                    $what
                );
                if !self.spec.accepted {
                    self.spec.accepted = true;
                    self.spec.field.rules_mut().add(
                        $crate::form::RuleKind::Accepted,
                        ::laravel::validation::Rule::accepted(),
                    );
                }
                self
            }

            /// Requires the field to be left off, through the `declined` rule. The browser has no
            /// constraint for that, so only the server checks it.
            ///
            /// # Panics
            ///
            /// When the field is [`accepted`](Self::accepted), so that the panel fails to boot.
            #[track_caller]
            pub fn declined(mut self) -> Self {
                let name = self.spec.field.name();
                assert!(
                    !self.spec.accepted,
                    "the `{name}` {} can't be both accepted and declined",
                    $what
                );
                if !self.spec.declined {
                    self.spec.declined = true;
                    self.spec.field.rules_mut().add(
                        $crate::form::RuleKind::Declined,
                        ::laravel::validation::Rule::declined(),
                    );
                }
                self
            }
        }
    };
}

pub(super) use consent;

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::{Rule, ValidationError};
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_checkbox_starts_unchecked_unless_it_has_a_default() {
        let unchecked = Checkbox::new(Post::PUBLISHED);
        assert_eq!(unchecked.spec.field.default_value(), Some(&json!(false)));
        assert!(!unchecked.spec.field.is_nullable());
        assert!(unchecked.spec.field.rules().is_empty());

        let checked = Checkbox::new(Post::PUBLISHED).default(true).label("Live");
        assert_eq!(
            serde_json::to_value(checked.spec.to_schema()).unwrap(),
            json!({ "component": "Checkbox", "name": "published", "label": "Live", "required": false, "default": true })
        );
    }

    #[test]
    fn an_accepted_checkbox_must_be_checked() {
        let terms = Checkbox::new(Post::PUBLISHED).accepted().accepted();
        let rules: Vec<_> = terms
            .spec
            .field
            .rules()
            .iter()
            .map(|rule| format!("{rule:?}"))
            .collect();
        assert_eq!(rules, [format!("{:?}", Rule::accepted())]);
        let schema = serde_json::to_value(terms.spec.to_schema()).unwrap();
        assert_eq!(schema["accepted"], json!(true));
    }

    #[test]
    fn a_declined_checkbox_must_be_unchecked() {
        let declined = Checkbox::new(Post::PUBLISHED).declined().declined();
        let rules: Vec<_> = declined
            .spec
            .field
            .rules()
            .iter()
            .map(|rule| format!("{rule:?}"))
            .collect();
        assert_eq!(rules, [format!("{:?}", Rule::declined())]);
        let schema = serde_json::to_value(declined.spec.to_schema()).unwrap();
        assert!(schema.get("accepted").is_none());

        let form = Form::<Post>::new().components((declined,));
        let errors = |value: Value| {
            let Value::Object(input) = json!({ "published": value }) else {
                unreachable!()
            };
            let rules = form
                .spec
                .rules(Operation::Edit, |_| -> Rule { unreachable!("no field is unique") });
            let mut validation = pin!(rules.validate(&input));
            match validation.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
                Poll::Ready(Ok(_)) => Vec::new(),
                Poll::Ready(Err(ValidationError::Invalid(invalid))) => {
                    invalid.errors().values().flatten().cloned().collect()
                }
                outcome => panic!("validation didn't run: {outcome:?}"),
            }
        };
        assert!(errors(json!(false)).is_empty());
        assert_eq!(errors(json!(true)), ["The published field must be declined."]);
    }

    #[test]
    #[should_panic(expected = "the `published` checkbox can't be both accepted and declined")]
    fn a_checkbox_is_either_accepted_or_declined() {
        let _ = Checkbox::new(Post::PUBLISHED).accepted().declined();
    }
}
