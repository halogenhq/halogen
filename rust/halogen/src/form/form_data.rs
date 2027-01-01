use std::fmt::{self, Debug, Display};
use std::marker::PhantomData;

use laravel::db::Json;
use laravel::hash::Password;
use serde_json::{Map, Value};

use super::{FormValue, ItemsIn, relation_name};
use crate::{HasRelation, ModelColumn};

/// The values of a form, typed by its model `M`: what a create or an update writes once its input is
/// valid, which a resource's `mutate_before_create` and `mutate_before_save` change before the
/// model's setters take them, and the record that the edit and View pages start from, which its
/// `mutate_before_fill` changes.
///
/// ```ignore
/// fn mutate_before_create(data: &mut FormData<Post>, user: &User) -> laravel::Result<()> {
///     if data.get(Post::excerpt).flatten().is_none() {
///         data.insert(Post::excerpt, Some(format!("By {}", user.name)));
///     }
///     Ok(())
/// }
/// ```
///
/// Only the form's columns are written, with the one that the list is reordered by. A value set for another column goes
/// nowhere.
#[derive(PartialEq)]
pub struct FormData<M> {
    values: Map<String, Value>,
    // What a test's request sends in `If-Match`.
    version: Option<String>,
    model: PhantomData<fn() -> M>,
}

impl<M> FormData<M> {
    /// No values.
    pub fn new() -> Self {
        Self::from_values(Map::new())
    }

    pub(crate) fn from_values(values: Map<String, Value>) -> Self {
        Self {
            values,
            version: None,
            model: PhantomData,
        }
    }

    pub(crate) fn into_values(self) -> Map<String, Value> {
        self.values
    }

    /// The version that the save is over, taken out of the data.
    pub(crate) fn take_version(&mut self) -> Option<String> {
        self.version.take()
    }

    /// The value of `column`, as its field writes it: `None` when there is none, or when it isn't
    /// one the column takes.
    pub fn get<C>(&self, column: C) -> Option<<C::Value as FormValue>::Input>
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        <C::Value as FormValue>::decode(self.values.get(column.name())?.clone())
    }

    /// Sets the value of `column`, as in `data.insert(Post::title, "Hello")`.
    pub fn insert<C>(&mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>)
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        let value = <C::Value as FormValue>::encode(value.into_input());
        self.values.insert(column.name().to_owned(), value);
    }

    /// Sets the field of `column` to `value`, of the type that its field writes (see [`IntoInput`]):
    /// text for a `String` column, the plaintext password for a `PasswordHash`, `None` to clear an
    /// `Option`.
    pub fn set<C>(mut self, column: C, value: impl IntoInput<<C::Value as FormValue>::Input>) -> Self
    where
        C: ModelColumn<M>,
        C::Value: FormValue,
    {
        self.insert(column, value);
        self
    }

    /// The items of the [`Repeater`](crate::form::Repeater) of `list`, a has-many relation or a JSON column of items,
    /// each with the values of its own form. They are copies: [`insert_items`](Self::insert_items) puts them back.
    pub fn items<L, By>(&self, list: L) -> Vec<FormData<L::Item>>
    where
        L: ItemsIn<M, By>,
    {
        let items = self.values.get(list.list_name()).and_then(Value::as_array);
        items
            .into_iter()
            .flatten()
            .filter_map(|item| Some(FormData::from_values(item.as_object()?.clone())))
            .collect()
    }

    /// Replaces the [`items`](Self::items) of `list` with `items`.
    pub fn insert_items<L, By>(&mut self, list: L, items: impl IntoIterator<Item = FormData<L::Item>>)
    where
        L: ItemsIn<M, By>,
    {
        let items = items
            .into_iter()
            .map(|item| Value::Object(item.into_values()))
            .collect();
        self.values.insert(list.list_name().to_owned(), Value::Array(items));
    }

    /// Sets the field of `relation`, a `#[belongs_to_many]` relation such as `Post::tags`, to the
    /// related records whose keys are `keys`: the write links the record to exactly those.
    pub fn set_relationship<R, Q>(mut self, _relation: R, keys: impl IntoIterator<Item = impl Display>) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        let keys = keys.into_iter().map(|key| Value::String(key.to_string())).collect();
        self.values.insert(relation_name::<R>().to_owned(), Value::Array(keys));
        self
    }

    /// Sets the fields of the layout that edits the one record of `relation`, a `#[belongs_to]` or
    /// `#[has_one]` relation such as `Order::customer`, to `values`, the related model's, as in
    /// `set_related(Order::customer, FormData::new().set(Customer::email, "ann@example.com"))`.
    pub fn set_related<R, Q, N>(mut self, _relation: R, values: FormData<N>) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
    {
        self.values
            .insert(relation_name::<R>().to_owned(), Value::Object(values.into_values()));
        self
    }

    /// Sends the record's version that the edit page opened with, its `record.$version`, in `If-Match`, so that the
    /// update writes nothing when another save overtook it. Without one, a test's update is over any version.
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }
}

/// A value that [`FormData::set`] and [`FormState::set`](crate::form::FormState::set) take for a
/// field that writes `T`: a `T`, or text where `T` is text or a password, and a value of `T` where
/// `T` is an `Option` or a JSON column.
#[diagnostic::on_unimplemented(
    message = "a field that writes `{T}` can't take `{Self}`",
    label = "expected a value of `{T}`",
    note = "`FormData::set` takes a value of the type that the column's field writes, such as `bool` for a `bool` column; send any other JSON with `store_raw` or `update_raw`"
)]
pub trait IntoInput<T> {
    /// The value as the field's input.
    fn into_input(self) -> T;
}

impl<T> IntoInput<T> for T {
    fn into_input(self) -> T {
        self
    }
}

impl<T> IntoInput<Option<T>> for T {
    fn into_input(self) -> Option<T> {
        Some(self)
    }
}

impl<T> IntoInput<Json<T>> for T {
    fn into_input(self) -> Json<T> {
        Json(self)
    }
}

impl IntoInput<String> for &str {
    fn into_input(self) -> String {
        self.to_owned()
    }
}

impl IntoInput<String> for &String {
    fn into_input(self) -> String {
        self.clone()
    }
}

impl IntoInput<Option<String>> for &str {
    fn into_input(self) -> Option<String> {
        Some(self.to_owned())
    }
}

impl IntoInput<Option<String>> for &String {
    fn into_input(self) -> Option<String> {
        Some(self.clone())
    }
}

impl IntoInput<Password> for &str {
    fn into_input(self) -> Password {
        Password::from(self)
    }
}

impl IntoInput<Password> for String {
    fn into_input(self) -> Password {
        Password::from(self)
    }
}

impl<M> Default for FormData<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M> Clone for FormData<M> {
    fn clone(&self) -> Self {
        Self {
            values: self.values.clone(),
            version: self.version.clone(),
            model: PhantomData,
        }
    }
}

impl<M> Debug for FormData<M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormData")
            .field("values", &self.values)
            .field("version", &self.version)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::civil;
    use serde_json::json;

    use super::*;
    use crate::model_column::fixtures::Post;

    #[test]
    fn values_are_sent_as_the_form_sends_them() {
        let mut input = FormData::<Post>::new()
            .set(Post::TITLE, "Hello")
            .set(Post::BODY, None)
            .set(Post::VIEWS, 3)
            .set(Post::RATING, 4.5)
            .set(Post::SECRET, "secret")
            .set(Post::EXPIRES_ON, civil::date(2026, 12, 31))
            .set(Post::STARTS_AT, civil::time(18, 30, 0, 0))
            .set(Post::TAGS, vec!["rust".to_owned()])
            .set_relationship(Post::tags, [1, 2])
            .version("\"WzMsMV0\"");
        assert_eq!(input.take_version().as_deref(), Some("\"WzMsMV0\""));
        assert_eq!(
            Value::Object(input.into_values()),
            json!({
                "title": "Hello",
                "body": null,
                "views": 3,
                "rating": 4.5,
                "secret": "secret",
                "expires_on": "2026-12-31",
                "starts_at": "18:30:00",
                "tags": ["1", "2"],
            })
        );
    }

    #[test]
    fn text_fills_a_nullable_text_column() {
        let body = String::from("Body");
        let input = FormData::<Post>::new().set(Post::BODY, &body);
        assert_eq!(Value::Object(input.into_values()), json!({ "body": "Body" }));
        let input = FormData::<Post>::new().set(Post::BODY, "Body");
        assert_eq!(Value::Object(input.into_values()), json!({ "body": "Body" }));
    }

    #[test]
    fn a_hook_can_read_and_replace_a_value_set_by_the_caller() {
        let mut input = FormData::<Post>::new().set(Post::TITLE, "First");
        assert_eq!(input.get(Post::TITLE).as_deref(), Some("First"));
        input.insert(Post::TITLE, String::from("Second"));
        assert_eq!(Value::Object(input.into_values()), json!({ "title": "Second" }));
    }
}
