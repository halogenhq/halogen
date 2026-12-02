use std::marker::PhantomData;

use laravel::validation::Rule;

use crate::form::{Field, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// A checkbox, bound to a `bool` column. It starts unchecked, so a create that leaves it out
/// writes `false`.
pub struct Checkbox<M> {
    field: Field,
    accepted: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> Checkbox<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        let mut field = Field::new(column.name(), false);
        field.set_default(false.into());
        Self {
            field,
            accepted: false,
            model: PhantomData,
        }
    }

    /// Sets whether the box starts checked, which a create also writes when the input leaves it out.
    pub fn default(mut self, checked: bool) -> Self {
        self.field.set_default(checked.into());
        self
    }

    /// Requires the box to be checked, both in the browser and through the `accepted` rule, such as
    /// for agreeing to terms.
    pub fn accepted(mut self) -> Self {
        if !self.accepted {
            self.accepted = true;
            self.field.rules_mut().add(Rule::accepted());
        }
        self
    }

    fn to_builtin(&self) -> schema::Checkbox {
        schema::Checkbox {
            field: self.field.base(),
            accepted: self.accepted,
        }
    }
}

field!(Checkbox);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_checkbox_starts_unchecked_unless_it_has_a_default() {
        let unchecked = Checkbox::new(Post::PUBLISHED);
        assert_eq!(unchecked.field.default_value(), Some(&json!(false)));
        assert!(!unchecked.field.is_nullable());
        assert!(unchecked.field.rules().is_empty());

        let checked = Checkbox::new(Post::PUBLISHED).default(true).label("Live");
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&checked)).unwrap(),
            json!({ "component": "Checkbox", "name": "published", "label": "Live", "required": false, "default": true })
        );
    }

    #[test]
    fn an_accepted_checkbox_must_be_checked() {
        let terms = Checkbox::new(Post::PUBLISHED).accepted().accepted();
        let rules: Vec<_> = terms.field.rules().iter().map(|rule| format!("{rule:?}")).collect();
        assert_eq!(rules, [format!("{:?}", Rule::accepted())]);
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&terms)).unwrap();
        assert_eq!(schema["accepted"], json!(true));
    }
}
