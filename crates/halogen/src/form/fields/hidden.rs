use std::marker::PhantomData;

use serde::Serialize;

use crate::form::{Field, FormValue, field};
use crate::model_column::ModelColumn;
use crate::schema;

/// A field that shows nothing and writes its value, bound to a column of any type `V` that a form
/// can write (see [`FormValue`]) and that serializes. The edit page writes the record's own value
/// back, and the create page writes the `default`, if the field has one.
///
/// ```ignore
/// Hidden::new(Post::source).default("admin")
/// ```
///
/// The browser sends the value like any other input, so a user can change it: don't rely on it for
/// what they may not choose, such as the author of a post.
pub struct Hidden<M, V> {
    field: Field,
    model: PhantomData<fn() -> (M, V)>,
}

impl<M, V: FormValue> Hidden<M, V> {
    /// A hidden input that writes `column`, labelled from the column's name unless `label` sets another.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize,
    {
        Self {
            field: Field::new(column.name(), V::NULLABLE),
            model: PhantomData,
        }
    }

    /// Sets the value that a create writes, such as `"admin"`.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.field.name();
        let value = serde_json::to_value(value)
            .ok()
            .filter(|value| V::decode(value.clone()).is_some())
            .unwrap_or_else(|| panic!("the default of the `{name}` hidden field isn't a value of its column"));
        self.field.set_default(value);
        self
    }
}

impl<M, V> Hidden<M, V> {
    fn to_builtin(&self) -> schema::Hidden {
        schema::Hidden {
            field: self.field.base(),
        }
    }
}

field!(Hidden<V>);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponent, Operation};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(hidden: Hidden<Post, V>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(&hidden)).unwrap()
    }

    #[test]
    fn a_hidden_field_writes_its_default() {
        let hidden = Hidden::new(Post::TITLE).default("admin");
        assert_eq!(hidden.field.default_value(), Some(&json!("admin")));
        assert_eq!(
            schema(hidden),
            json!({ "component": "Hidden", "name": "title", "label": "Title", "required": false, "default": "admin" })
        );
        assert_eq!(
            schema(Hidden::new(Post::PUBLISHED).default(true))["default"],
            json!(true)
        );
    }

    #[test]
    fn a_hidden_field_is_written() {
        let form = Form::<Post>::new().components((Hidden::new(Post::PUBLISHED_AT),));
        assert_eq!(form.writable(Operation::Edit), ["published_at"]);
        assert!(form.fields().next().unwrap().is_nullable());
    }

    #[test]
    #[should_panic(expected = "the default of the `published` hidden field isn't a value of its column")]
    fn a_default_is_a_value_of_the_column() {
        let _ = Hidden::<Post, _>::new(Post::PUBLISHED).default("yes");
    }
}
