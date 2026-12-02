use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// An on/off switch, bound to a `bool` column. It starts off, so a create that leaves it out
/// writes `false`.
pub struct Toggle<M> {
    field: Field,
    model: PhantomData<fn() -> M>,
}

impl<M> Toggle<M> {
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: Boolean,
    {
        let mut field = Field::new(column.name(), false);
        field.set_default(false.into());
        Self {
            field,
            model: PhantomData,
        }
    }

    /// Sets whether the switch starts on, which a create also writes when the input leaves it out.
    pub fn default(mut self, on: bool) -> Self {
        self.field.set_default(on.into());
        self
    }

    fn to_builtin(&self) -> schema::Toggle {
        schema::Toggle {
            field: self.field.base(),
        }
    }
}

field!(Toggle);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::FormComponent;
    use crate::model_column::fixtures::Post;

    #[test]
    fn a_toggle_starts_off_unless_it_has_a_default() {
        let off = Toggle::new(Post::PUBLISHED);
        assert_eq!(off.field.default_value(), Some(&json!(false)));
        assert!(!off.field.is_nullable());
        assert!(off.field.rules().is_empty());

        let on = Toggle::new(Post::PUBLISHED).default(true).label("Live");
        assert_eq!(
            serde_json::to_value(FormComponent::<Post>::to_schema(&on)).unwrap(),
            json!({ "component": "Toggle", "name": "published", "label": "Live", "required": false, "default": true })
        );
    }
}
