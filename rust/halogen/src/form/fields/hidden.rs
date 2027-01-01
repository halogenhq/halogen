use std::marker::PhantomData;

use serde::Serialize;

use crate::form::{DefaultWith, Field, FormValue, OPERATIONS, field};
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
/// The browser sends the value like any other input, so a user can change it. A value that the user
/// may not choose, such as the author of a post, is [`fill_on_create`](Self::fill_on_create)'s.
pub struct Hidden<M, V> {
    spec: HiddenSpec,
    model: PhantomData<fn() -> (M, V)>,
}

struct HiddenSpec {
    field: Field,
}

impl<M, V> std::fmt::Debug for Hidden<M, V> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Hidden").finish_non_exhaustive()
    }
}

impl<M, V: FormValue> Hidden<M, V> {
    /// A hidden input that writes `column`, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize,
    {
        let mut field = Field::of(&column, V::NULLABLE);
        field.set_json_schema(V::json_schema);
        field.set_unseen();
        Self {
            spec: HiddenSpec { field },
            model: PhantomData,
        }
    }

    /// A column that the server sets on create to what `fill` gives for the user who creates the
    /// record, as in `Hidden::fill_on_create(Post::user_id, |user: &User| user.id)` for the author of a
    /// new post. No page shows it or sends it: a create writes the value whatever its input holds,
    /// and an update leaves the column as it is. It gives a column that the model requires its
    /// value, as a `default` does.
    ///
    /// A user of another type than the panel's is a server error when a create runs.
    #[track_caller]
    pub fn fill_on_create<C, U, O>(column: C, fill: impl Fn(&U) -> O + Send + Sync + 'static) -> Self
    where
        C: ModelColumn<M, Value = V>,
        V: Serialize,
        U: Send + Sync + 'static,
        O: Into<V::Input>,
    {
        let mut hidden = Self::new(column);
        let name = hidden.spec.field.name();
        let fill = field::UserFill::new(name, fill, |value: O| Some(V::encode(value.into())));
        hidden.spec.field.set_fill_on_create(fill);
        for operation in OPERATIONS {
            hidden.spec.field.hide_on(operation);
        }
        hidden
    }

    /// Sets the value that a create writes, such as `"admin"`.
    ///
    /// # Panics
    ///
    /// When the value isn't one the column takes, so that the panel fails to boot.
    #[track_caller]
    pub fn default<O: Serialize>(mut self, value: O) -> Self {
        let name = self.spec.field.name();
        let value = serde_json::to_value(value)
            .ok()
            .filter(|value| V::decode(value.clone()).is_some())
            .unwrap_or_else(|| panic!("the default of the `{name}` hidden field isn't a value of its column"));
        self.spec.field.set_default(value);
        self
    }

    /// Sets the value the create page starts with for the user who opens it, which `default` gives,
    /// as in `default_with(async |user: &User| Ok(user.team_id))`. A create also writes it when the
    /// input leaves the field out, as with [`default`](Self::default).
    ///
    /// A value that isn't one the column takes is a server error when the page opens. An error of
    /// `default` answers the page.
    pub fn default_with<U, O>(
        mut self,
        default: impl for<'a> DefaultWith<'a, U, Value = O> + Send + Sync + 'static,
    ) -> Self
    where
        U: Send + Sync + 'static,
        O: Serialize,
    {
        self.spec.field.set_default_with(default, |value| {
            serde_json::to_value(value)
                .ok()
                .filter(|value| V::decode(value.clone()).is_some())
        });
        self
    }
}

impl HiddenSpec {
    fn to_builtin(&self) -> schema::Hidden {
        schema::Hidden {
            field: self.field.base(),
        }
    }
}

field!(Hidden<V>, HiddenSpec);

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::form::{Form, FormComponentSpec, Operation};
    use crate::model_column::fixtures::Post;

    fn schema<V: 'static>(hidden: Hidden<Post, V>) -> Value {
        serde_json::to_value(hidden.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_hidden_field_writes_its_default() {
        let hidden = Hidden::new(Post::TITLE).default("admin");
        assert_eq!(hidden.spec.field.default_value(), Some(&json!("admin")));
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
        assert_eq!(form.spec.writable(Operation::Edit), ["published_at"]);
        assert!(form.fields().next().unwrap().is_nullable());
    }

    #[test]
    #[should_panic(expected = "the default of the `published` hidden field isn't a value of its column")]
    fn a_default_is_a_value_of_the_column() {
        let _ = Hidden::<Post, _>::new(Post::PUBLISHED).default("yes");
    }

    #[test]
    fn a_filled_column_is_set_by_the_server_alone() {
        let hidden = Hidden::fill_on_create(Post::VIEWS, |views: &i32| *views);
        let form = Form::<Post>::new().components((hidden,));
        assert!(form.spec.writable(Operation::Create).is_empty());
        assert!(form.spec.writable(Operation::Edit).is_empty());
        let field = form.fields().next().unwrap();
        assert_eq!(field.fill_on_create(&7).unwrap(), Some(json!(7)));
        assert!(field.fill_on_create(&"a user of another type").is_err());
        assert!(form.spec.check(&["views"]).is_ok());
        assert!(form.to_schema().components.is_empty(), "no page shows it");
    }
}
