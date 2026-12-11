use std::any::{Any, TypeId};

use laravel::validation::InvalidInput;
use serde_json::{Map, Value};

use super::repeater::Repeater;
use crate::form::{Form, FormInput, FormValue, relation_name};
use crate::model_column::{HasQuery, HasRelation, ModelColumn};
use crate::table::option_text;
use crate::{RecordAbility, Resource};

impl<M, N: HasQuery> Repeater<M, N> {
    /// Repeats the records that `relation`, a `#[has_many]` relation such as `Post::comments`,
    /// relates to the record, each in the item form of [`schema`](Self::schema), which is a form of
    /// the related model. The field is named after the relation.
    ///
    /// ```ignore
    /// Repeater::has_many(Post::comments)
    ///     .schema(|item: Form<Comment>| item.components((Textarea::new(Comment::body).required(),)))
    ///     .item_label(Comment::body)
    ///     .order_column(Comment::position)
    /// ```
    ///
    /// The edit page starts with the record's related records, in the order of the
    /// [`order_column`](Self::order_column), else of their keys, each with its key. Each item is
    /// validated as a [`Repeater::new`] item is, and `#[halogen::resource]` writes them after the
    /// record, inside the save's transaction, through the related model's setters, so that its hooks
    /// and events run:
    ///
    /// - an item that carries the key of one of the record's related records updates it, unless
    ///   the item changes nothing, which writes nothing;
    /// - any other item, such as a new one, or a clone of another, creates a related record, through
    ///   the relation, which fills its foreign key in;
    /// - the related records that the save leaves out are deleted, unless the repeater is
    ///   [`without_deleting`](Self::without_deleting).
    ///
    /// Each write is authorized, record by record, by the policy of the related model's resource in
    /// the panel: `create`, `update` or `delete`. A denial is a `403`, and like any failed write,
    /// rolls back the whole save, the record and every related record with it. The panel fails to
    /// boot without that resource.
    ///
    /// Choose a relation manager ([`RelationManager`](crate::relation_manager::RelationManager))
    /// instead when the related records are many, or need a table of their own to search, sort,
    /// filter or paginate, their resource's `query` scope, their own actions, or to be written one
    /// at a time. A has-many repeater suits a few records that only make sense with their owner, such
    /// as the lines of an order, which a user edits together with it in one save.
    pub fn has_many<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
    {
        let mut repeater = Self::list(relation_name::<R>(), false);
        repeater.relation = Some(Relation {
            related: TypeId::of::<N>(),
            order_column: None,
        });
        // Without an order column, the order of the items isn't kept.
        repeater.reorderable = false;
        repeater.with_items()
    }

    /// Keeps the order of the items in `column`, an integer column of the related model, as in
    /// `order_column(Comment::position)`: each save writes each item's position, from 1, and the
    /// edit page lists the related records by it. It lets the user reorder the items.
    pub fn order_column<C>(mut self, column: C) -> Self
    where
        C: ModelColumn<N>,
        C::Value: Position,
    {
        if let Some(relation) = &mut self.relation {
            relation.order_column = Some(column.name());
        }
        self.reorderable = true;
        self.with_items()
    }
}

/// The relation of a has-many repeater: its related model, and the column that orders its records.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Relation {
    related: TypeId,
    order_column: Option<&'static str>,
}

/// What `#[halogen::resource]` writes the items of a has-many repeater with (see
/// [`Repeater::has_many`]), which [`Form::has_many`] finds by the field's name.
#[derive(Debug, Clone)]
pub struct HasMany {
    pub(super) relation: Relation,
    pub(super) fields: Vec<&'static str>,
    /// The attributes that an item shows: its fields other than passwords, and its entries.
    pub(super) shown: Vec<&'static str>,
    pub(super) is_deletable: bool,
    pub(super) max_items_for_processing: Option<usize>,
}

impl HasMany {
    /// The related model, whose resource in the panel authorizes the writes.
    pub fn related_model(&self) -> TypeId {
        self.relation.related
    }

    /// The names of the item form's fields, which are columns of the related model.
    pub fn fields(&self) -> &[&'static str] {
        &self.fields
    }

    /// The column that keeps the order of the items.
    pub fn order_column(&self) -> Option<&'static str> {
        self.relation.order_column
    }

    /// Whether a save deletes the related records that it leaves out.
    pub fn is_deletable(&self) -> bool {
        self.is_deletable
    }

    /// How many related records the edit page reads at most: one more than the field processes, so
    /// that one too many is the `413` of a list that holds too many items.
    pub fn limit(&self) -> Option<u64> {
        self.max_items_for_processing
            .map(|max| u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1))
    }

    /// `record`, the JSON of a related record, as an item: its key, named `key`, and the values of
    /// the item form's fields and entries, without its passwords.
    pub fn project(&self, record: Value, key: &str) -> Value {
        match record {
            Value::Object(mut values) => {
                values.retain(|name, _| name == key || self.shown.contains(&name.as_str()));
                Value::Object(values)
            }
            record => record,
        }
    }
}

impl<M: 'static> Form<M> {
    /// The has-many repeater on `field`, if it is one.
    pub fn has_many(&self, field: &str) -> Option<&HasMany> {
        self.fields()
            .find(|candidate| candidate.name() == field)
            .and_then(|field| field.items()?.has_many())
    }
}

/// The items that a save writes through a has-many repeater, in order, each with the key of the
/// related record that it updates, if any (see [`Repeater::has_many`]).
#[derive(Debug)]
pub struct Children {
    items: Vec<Child>,
}

impl Children {
    /// The keys that the items of `field` carry in `input`, a save's input, under `key`, the related
    /// model's key column, as text: `None` for an item that carries none. Validation keeps only the
    /// values of the item form's fields, so the keys are read before it.
    pub fn keys(input: &Map<String, Value>, field: &str, key: &str) -> Vec<Option<String>> {
        match input.get(field) {
            Some(Value::Array(items)) => items.iter().map(|item| item.get(key).and_then(option_text)).collect(),
            _ => Vec::new(),
        }
    }

    /// Takes the validated items of `field` from `form`, each with its key of `keys`, in order. None
    /// when the input doesn't write the field.
    pub fn take(form: &mut FormInput, field: &'static str, keys: Vec<Option<String>>) -> Option<Self> {
        let mut keys = keys.into_iter();
        let items = form.take::<ItemValues>(field)?;
        Some(Self {
            items: items
                .into_iter()
                .enumerate()
                .map(|(index, values)| Child {
                    path: format!("{field}.{index}"),
                    index,
                    key: keys.next().flatten(),
                    values,
                    errors: InvalidInput::new(),
                })
                .collect(),
        })
    }

    /// Keeps the records of `stored`, each with its JSON, whose keys under `key` are among `checked`:
    /// those that the save's version check saw and locked. A record that another save added since
    /// then is neither updated nor deleted.
    pub fn retain_checked<N>(stored: &mut Vec<(N, Value)>, key: &str, checked: &[Option<String>]) {
        stored.retain(|(_, json)| {
            let stored_key = json.get(key).and_then(option_text);
            stored_key.is_some() && checked.contains(&stored_key)
        });
    }

    /// The writes of the items over `stored`, the related records that the record has, each with its
    /// JSON, whose key column is `key`. Each item that carries the key of a stored record, and is the
    /// first to, updates it, unless its values and its position in `order_column` are the record's
    /// already, which leaves it as it is. Every other item creates a record. The stored records that
    /// no item carries are left out.
    pub fn pair<N>(self, stored: Vec<(N, Value)>, key: &str, order_column: Option<&str>) -> ChildWrites<N> {
        let mut stored: Vec<Option<(N, Value)>> = stored.into_iter().map(Some).collect();
        let mut writes = Vec::new();
        for item in self.items {
            let found = item.key.as_deref().and_then(|carried| {
                stored.iter_mut().find(|record| {
                    record
                        .as_ref()
                        .is_some_and(|(_, json)| json.get(key).and_then(option_text).as_deref() == Some(carried))
                })
            });
            match found.and_then(Option::take) {
                Some((_, json)) if item.is_unchanged(&json, order_column) => {}
                Some((record, _)) => writes.push(ChildWrite::Update(item, record)),
                None => writes.push(ChildWrite::Create(item)),
            }
        }
        ChildWrites {
            writes,
            left_out: stored.into_iter().flatten().map(|(record, _)| record).collect(),
        }
    }
}

/// What a save writes through a has-many repeater (see [`Children::pair`]).
#[derive(Debug)]
pub struct ChildWrites<N> {
    /// The creates and updates, in the order of the items.
    pub writes: Vec<ChildWrite<N>>,
    /// The related records that no item carries, which a deletable repeater deletes.
    pub left_out: Vec<N>,
}

/// One item's write.
#[derive(Debug)]
pub enum ChildWrite<N> {
    /// The item creates a related record.
    Create(Child),
    /// The item updates the related record that it carries the key of.
    Update(Child, N),
}

/// An item of a has-many repeater that a save writes, whose values decode as it writes them.
#[derive(Debug)]
pub struct Child {
    path: String,
    index: usize,
    key: Option<String>,
    values: Map<String, Value>,
    errors: InvalidInput,
}

impl Child {
    /// The decoded value of the item's field `column`. `None` when the item doesn't write it, or
    /// when it doesn't decode, which records an error under the item's path, such as
    /// `comments.1.body`, that [`finish`](Self::finish) reports.
    pub fn take<T: FormValue>(&mut self, column: &str) -> Option<T::Input> {
        let input = T::decode(self.values.remove(column)?);
        if input.is_none() {
            let field = format!("{}.{column}", self.path);
            self.errors.add(field, format!("The {column} field is invalid."));
        }
        input
    }

    /// The item's position, from 1, as the type of the order column.
    pub fn position<T: Position>(&self) -> laravel::Result<T> {
        T::try_from(self.index + 1).map_err(|_| {
            laravel::abort_with(
                413,
                format!("The `{}` item's position doesn't fit its order column.", self.path),
            )
        })
    }

    /// Fails with the item's errors, if any value didn't decode.
    pub fn finish(self) -> laravel::Result<()> {
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors.into())
        }
    }

    /// Whether `record`, a stored record's JSON, holds each value of the item already, and its
    /// position in `order_column`.
    fn is_unchanged(&self, record: &Value, order_column: Option<&str>) -> bool {
        self.values.iter().all(|(name, value)| record.get(name) == Some(value))
            && order_column.is_none_or(|column| record.get(column) == Some(&Value::from(self.index + 1)))
    }
}

/// The policy of a has-many repeater's related records: their resource's in the panel, which
/// authorizes each write of a save as `user`.
pub struct ChildPolicy<'a, U> {
    resource: &'a dyn Resource<U>,
    user: &'a U,
    can_create: Option<bool>,
}

impl<'a, U> std::fmt::Debug for ChildPolicy<'a, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ChildPolicy")
            .field("can_create", &self.can_create)
            .finish_non_exhaustive()
    }
}

impl<'a, U: Sync> ChildPolicy<'a, U> {
    /// The policy of the related records of `field`, from `related`, the resources of the form's
    /// relationships by field. The panel checks at boot that it has the resource, so a missing one
    /// is a `500`.
    pub fn new(related: &[(&str, &'a dyn Resource<U>)], field: &str, user: &'a U) -> laravel::Result<Self> {
        let (_, resource) = related.iter().find(|(name, _)| *name == field).ok_or_else(|| {
            laravel::Error::msg(format!(
                "the `{field}` repeater's related records have no resource in the panel, whose policy authorizes \
                 their writes"
            ))
        })?;
        Ok(Self {
            resource: *resource,
            user,
            can_create: None,
        })
    }

    /// Fails with a `403` unless the policy lets the user create a related record, which it asks
    /// once per save.
    pub async fn authorize_create(&mut self) -> laravel::Result<()> {
        let allowed = match self.can_create {
            Some(allowed) => allowed,
            None => *self
                .can_create
                .insert(self.resource.authorization().can_create(self.user).await?),
        };
        if allowed { Ok(()) } else { Err(laravel::abort(403)) }
    }

    /// Fails with the policy's denial, a `403`, unless it lets the user `ability` `record`, a
    /// related record.
    pub async fn authorize(&self, record: &(dyn Any + Send + Sync), ability: RecordAbility) -> laravel::Result<()> {
        self.resource
            .authorization()
            .access(self.user, record, ability)
            .await?
            .authorize()
    }
}

/// A column type that [`Repeater::order_column`] writes each item's position to: `i16`, `i32` or
/// `i64`.
#[diagnostic::on_unimplemented(
    message = "a repeater can't keep its order in a column of type `{Self}`",
    label = "this column isn't an integer",
    note = "`order_column` takes an `i16`, `i32` or `i64` column of the related model, which holds each item's position"
)]
pub trait Position: TryFrom<usize> + sealed::Sealed {}

mod sealed {
    pub trait Sealed {}
}

macro_rules! position {
    ($($ty:ty),*) => {
        $(
            impl sealed::Sealed for $ty {}
            impl Position for $ty {}
        )*
    };
}

position!(i16, i32, i64);

/// The items of a has-many repeater, as validation keeps them: an object of each item's values.
struct ItemValues;

impl FormValue for ItemValues {
    type Input = Vec<Map<String, Value>>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Self::Input> {
        match value {
            Value::Array(items) => items
                .into_iter()
                .map(|item| match item {
                    Value::Object(values) => Some(values),
                    _ => None,
                })
                .collect(),
            _ => None,
        }
    }

    fn encode(input: Self::Input) -> Value {
        Value::Array(input.into_iter().map(Value::Object).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use laravel::validation::Rule;
    use serde_json::json;

    use super::*;
    use crate::entries::TextEntry;
    use crate::form::{FormComponent, Operation, TextInput};
    use crate::model_column::fixtures::{Comment, Post};

    impl HasQuery for Comment {
        type Query = Vec<String>;
    }

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    fn comments() -> Repeater<Post, Comment> {
        Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES).required().max_value(10),
                TextInput::new(Comment::RATING),
            ))
        })
    }

    fn schema(repeater: &Repeater<Post, Comment>) -> Value {
        serde_json::to_value(FormComponent::<Post>::to_schema(repeater)).unwrap()
    }

    fn object(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(values) => values,
            _ => unreachable!(),
        }
    }

    fn child(index: usize, key: Option<&str>, values: Value) -> Child {
        Child {
            path: format!("comments.{index}"),
            index,
            key: key.map(Into::into),
            values: object(values),
            errors: InvalidInput::new(),
        }
    }

    /// What each write is: the item's index, and the stored record it updates.
    fn shapes(writes: &[ChildWrite<&'static str>]) -> Vec<(usize, Option<&'static str>)> {
        writes
            .iter()
            .map(|write| match write {
                ChildWrite::Create(item) => (item.index, None),
                ChildWrite::Update(item, record) => (item.index, Some(*record)),
            })
            .collect()
    }

    fn error_keys(error: &laravel::Error) -> Vec<String> {
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        invalid.errors().keys().cloned().collect()
    }

    #[test]
    fn the_field_is_named_after_the_relation_and_keeps_no_order_without_a_column() {
        let repeater = comments();
        let schema = schema(&repeater);
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Repeater"), &json!("comments"), &json!([]))
        );
        assert_eq!(schema["reorderable"], json!(false));
        assert_eq!(schema["children"][0]["name"], json!("votes"));

        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.has_many("comments").expect("a has-many repeater");
        assert_eq!(has_many.related_model(), TypeId::of::<Comment>());
        assert_eq!(has_many.fields(), ["votes", "rating"]);
        assert_eq!(has_many.order_column(), None);
        assert!(has_many.is_deletable());
        assert_eq!(has_many.limit(), Some(501));
    }

    #[test]
    fn an_order_column_lets_the_user_reorder_the_items() {
        let repeater = comments().order_column(Comment::VOTES).without_deleting();
        assert!(schema(&repeater).get("reorderable").is_none());
        let form = Form::<Post>::new().components((repeater.without_max_items_for_processing(),));
        let has_many = form.has_many("comments").unwrap();
        assert_eq!(has_many.order_column(), Some("votes"));
        assert!(!has_many.is_deletable());
        assert_eq!(has_many.limit(), None);
    }

    #[test]
    fn no_other_field_is_a_has_many_repeater() {
        let form = Form::<Post>::new().components((TextInput::new(Post::TITLE),));
        assert!(form.has_many("title").is_none());
        assert!(form.has_many("comments").is_none());
    }

    #[test]
    fn a_record_shows_as_an_item_of_its_key_and_its_fields() {
        let form = Form::<Post>::new().components((comments(),));
        let record = json!({ "id": 3, "post_id": 1, "votes": 2, "rating": null, "created_at": "2026-12-03" });
        assert_eq!(
            form.has_many("comments").unwrap().project(record, "id"),
            json!({ "id": 3, "votes": 2, "rating": null })
        );
    }

    #[test]
    fn an_item_shows_its_entries_but_not_its_passwords() {
        let repeater = Repeater::has_many(Post::comments).schema(|item| {
            item.components((
                TextInput::new(Comment::VOTES),
                TextInput::new(Comment::PIN).password(),
                TextEntry::new(Comment::RATING),
            ))
        });
        let form = Form::<Post>::new().components((repeater,));
        let has_many = form.has_many("comments").unwrap();
        assert_eq!(has_many.fields(), ["votes", "pin"]);
        let record = json!({ "id": 3, "votes": 2, "pin": "1234", "rating": 4.5 });
        assert_eq!(
            has_many.project(record, "id"),
            json!({ "id": 3, "votes": 2, "rating": 4.5 })
        );
    }

    #[test]
    fn each_item_is_validated_as_a_repeater_item_which_drops_its_key() {
        let form = Form::<Post>::new().components((comments(),));
        let validate = |input: Value| {
            ready(form.validate(Operation::Edit, object(input), None, |_| -> Rule {
                unreachable!("no field is unique")
            }))
        };
        let error = validate(json!({ "comments": [{ "id": 3, "votes": 2 }, { "votes": 11 }] })).unwrap_err();
        assert_eq!(error_keys(&error), ["comments.1.votes"]);
        let written = validate(json!({ "comments": [{ "id": 3, "votes": 2 }] })).unwrap();
        assert_eq!(Value::Object(written), json!({ "comments": [{ "votes": 2 }] }));

        let input = object(json!({ "comments": [{ "id": 3, "votes": 2 }, { "votes": 1 }, { "id": "x7" }] }));
        assert_eq!(
            Children::keys(&input, "comments", "id"),
            [Some("3".to_owned()), None, Some("x7".to_owned())]
        );
        assert!(Children::keys(&input, "tags", "id").is_empty());
    }

    #[test]
    fn items_update_the_records_whose_keys_they_carry_once_and_create_the_others() {
        let stored = vec![
            ("one", json!({ "id": 1, "votes": 1 })),
            ("two", json!({ "id": 2, "votes": 2 })),
            ("three", json!({ "id": 3, "votes": 3 })),
        ];
        let children = Children {
            items: vec![
                child(0, Some("2"), json!({ "votes": 5 })),
                child(1, Some("1"), json!({ "votes": 1 })),
                child(2, Some("1"), json!({ "votes": 1 })),
                child(3, Some("99"), json!({ "votes": 4 })),
                child(4, None, json!({ "votes": 6 })),
            ],
        };
        let ChildWrites { writes, left_out } = children.pair(stored, "id", None);
        assert_eq!(
            shapes(&writes),
            [(0, Some("two")), (2, None), (3, None), (4, None)],
            "the first item to carry a record's key, which changes nothing, writes nothing"
        );
        assert_eq!(left_out, ["three"]);
    }

    #[test]
    fn only_the_records_that_the_version_check_saw_are_paired() {
        let mut stored = vec![
            ("one", json!({ "id": 1, "votes": 1 })),
            ("added", json!({ "id": 2, "votes": 2 })),
            ("three", json!({ "id": "3", "votes": 3 })),
        ];
        Children::retain_checked(&mut stored, "id", &[Some("1".to_owned()), Some("3".to_owned()), None]);
        assert_eq!(
            stored.iter().map(|(record, _)| *record).collect::<Vec<_>>(),
            ["one", "three"]
        );
    }

    #[test]
    fn an_item_that_moves_changes_its_record_when_the_order_is_kept() {
        let stored = vec![
            ("one", json!({ "id": 1, "votes": 1, "position": 1 })),
            ("two", json!({ "id": 2, "votes": 2, "position": 2 })),
        ];
        let children = || Children {
            items: vec![
                child(0, Some("2"), json!({ "votes": 2 })),
                child(1, Some("1"), json!({ "votes": 1 })),
            ],
        };
        let moved = children().pair(stored.clone(), "id", Some("position"));
        assert_eq!(shapes(&moved.writes), [(0, Some("two")), (1, Some("one"))]);
        let unordered = children().pair(stored, "id", None);
        assert!(unordered.writes.is_empty() && unordered.left_out.is_empty());
    }

    #[test]
    fn an_item_decodes_its_values_and_reports_those_that_do_not_under_its_path() {
        let mut item = child(1, None, json!({ "votes": "7", "rating": "high" }));
        assert_eq!(item.take::<i32>("votes"), Some(7));
        assert_eq!(item.take::<Option<f64>>("rating"), None);
        assert_eq!(item.take::<i32>("missing"), None);
        assert_eq!(item.position::<i16>().unwrap(), 2);
        assert_eq!(error_keys(&item.finish().unwrap_err()), ["comments.1.rating"]);

        let last = child(i16::MAX as usize, None, json!({}));
        assert_eq!(last.position::<i16>().unwrap_err().status().as_u16(), 413);
    }

    #[test]
    #[should_panic(expected = "the `comments` field of the `posts` repeater's items can't be a has-many repeater")]
    fn an_item_can_not_repeat_related_records_itself() {
        let _ = Repeater::<Comment, Post>::list("posts", false).schema(|item| item.components((comments(),)));
    }

    #[test]
    #[should_panic(expected = "the `pin` field of the `comments` repeater's items can't upload files")]
    fn related_records_upload_no_files() {
        let _ = Repeater::<Post, Comment>::has_many(Post::comments)
            .schema(|item| item.components((crate::form::FileUpload::new(Comment::PIN),)));
    }
}
