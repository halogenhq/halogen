use std::marker::PhantomData;

use crate::form::{Field, field};
use crate::model_column::{Boolean, ModelColumn};
use crate::schema;

/// An on/off switch, bound to a `bool` column. It starts off, so a create that leaves it out
/// writes `false`.
pub struct Toggle<M> {
    field: Field,
    on_label: Option<String>,
    off_label: Option<String>,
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
            on_label: None,
            off_label: None,
            model: PhantomData,
        }
    }

    /// Sets whether the switch starts on, which a create also writes when the input leaves it out.
    pub fn default(mut self, on: bool) -> Self {
        self.field.set_default(on.into());
        self
    }

    /// Shows `label` beside the switch while it is on, such as "Published".
    pub fn on_label(mut self, label: impl Into<String>) -> Self {
        self.on_label = Some(label.into());
        self
    }

    /// Shows `label` beside the switch while it is off, such as "Draft".
    pub fn off_label(mut self, label: impl Into<String>) -> Self {
        self.off_label = Some(label.into());
        self
    }

    fn to_builtin(&self) -> schema::Toggle {
        schema::Toggle {
            field: self.field.base(),
            on_label: self.on_label.clone(),
            off_label: self.off_label.clone(),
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

    #[test]
    fn a_toggle_names_its_states() {
        let toggle = Toggle::new(Post::PUBLISHED).on_label("Published").off_label("Draft");
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&toggle)).unwrap();
        assert_eq!(
            (&schema["onLabel"], &schema["offLabel"]),
            (&json!("Published"), &json!("Draft"))
        );
    }
}
