use std::any::type_name;
use std::collections::HashSet;
use std::sync::Arc;

use laravel::model::{JoinRow, JoinValues};
use laravel::validation::InvalidInput;
use schemars::Schema;
use serde_json::{Value, json};

use super::checkbox_list::CheckboxList;
use super::select::{Select, SelectSpec, as_text};
use crate::form::Wording;
use crate::form::field::PivotData;
use crate::form::json_schema::{array_of, schema};
use crate::form::with_attribute;
use crate::form::{Field, Form, FormSpec, FormValue, List};
use crate::model_column::{ChoosesOne, HasKey, HasQuery, HasRelation, KeyOf, ModelColumn, Searchable};
use crate::resource::RecordOptions;
use crate::schema::SelectOption;
use crate::{ModelResource, Resource};

/// How many records a relationship select's search returns at most.
pub const OPTIONS_LIMIT: u64 = 50;

impl<M, V: FormValue, R> Select<M, V, R> {
    /// A select over the records of a related model, `R`: `key` is this model's foreign key column,
    /// which holds a key of `R`, and `title` the related model's text column that labels each option
    /// and that the search looks in, as in `Select::relationship(Post::user_id, User::name)`. A column
    /// of another type than `R`'s key doesn't compile. Write `title` as `User::name`:
    /// `#[halogen::resource]` reads the related model from it, fails the panel's boot when no
    /// `#[belongs_to]` relation of the form's model holds its key in `key`, checks that the chosen
    /// record exists, and serves the options, which the user may see when the related model's
    /// resource allows them to `view_any`, from that resource's `query` scope. A write may only
    /// choose one of those options, or keep the value the record holds.
    ///
    /// The page loads the first options when the select opens, or with
    /// [`preload`](Self::preload) when it shows, and searches them as the user types.
    pub fn relationship<K, T>(key: K, title: T) -> Self
    where
        K: ModelColumn<M, Value = V>,
        T: ModelColumn<R>,
        T::Value: Searchable,
        R: HasKey,
        V: KeyOf<R::Key>,
    {
        let mut select = Self::for_column(key.name());
        select
            .spec
            .field
            .set_relationship(RecordOptions::new(title.name(), OPTIONS_LIMIT).of_model::<R>());
        select.spec.settle_details();
        select
    }
}

impl<M> Select<M, RelatedKeys> {
    /// A select of several records of a related model, which `relation`, a `#[belongs_to_many]`
    /// relation such as `Post::tags`, links to the record through its join table. `title` is the
    /// related model's text column that labels each option and that the search looks in, as in
    /// [`relationship`](Self::relationship). The field is named after the relation.
    ///
    /// `#[halogen::resource]` reads the related model from `title`, and links the record to exactly
    /// the chosen records after it writes it, with the relation's `sync`, inside the write's
    /// transaction: a sync that fails rolls the write back. The edit page starts with the records
    /// the record links. Each record that the save adds must exist and, when the panel has the
    /// related model's resource, be one that the select offers, for a user whom it allows to
    /// `view_any`, which one `in (..)` query checks for all of them. A save that sends more than
    /// [`MAX_ITEMS_FOR_PROCESSING`](crate::form::MAX_ITEMS_FOR_PROCESSING) keys is a `422` before
    /// anything reads them (see [`max_items_for_processing`](Self::max_items_for_processing)).
    pub fn belongs_to_many<Rel, Q, T>(
        _relation: Rel,
        title: T,
    ) -> Select<M, RelatedKeys, <M as HasRelation<Rel>>::Related>
    where
        Rel: Fn(&M) -> Q + 'static,
        M: HasRelation<Rel>,
        T: ModelColumn<<M as HasRelation<Rel>>::Related>,
        T::Value: Searchable,
    {
        let mut select = Select::for_column(relation_name::<Rel>());
        select.spec.field.set_relationship(
            RecordOptions::new(title.name(), OPTIONS_LIMIT).of_model::<<M as HasRelation<Rel>>::Related>(),
        );
        select.spec.settle_details();
        select
    }
}

impl<M, R> Select<M, RelatedKeys, R> {
    /// Writes `values` into the join row of each record that the select links, as the relation's
    /// `sync` writes them: on the rows that a save adds and on those that it keeps. `values` are
    /// those of the relation's `#[join_row]`, from `joined!` or the join row's `values()`:
    ///
    /// ```ignore
    /// Select::belongs_to_many(Post::tags, Tag::name).pivot_data(joined!(PostTag { pinned: false }))
    /// ```
    ///
    /// The panel fails to boot when the relation's join row isn't `J`.
    pub fn pivot_data<J: JoinRow>(mut self, values: impl Into<JoinValues<J>>) -> Self {
        self.spec.field.set_pivot_data(PivotData {
            row: type_name::<J>(),
            values: Arc::new(values.into()),
        });
        self
    }
}

impl<M, V, R: HasQuery> Select<M, V, R> {
    /// Narrows the records that the select offers, and that a write may choose, with `scope`, which
    /// takes the query of the related model's records, in its resource's `query` scope, as in
    /// `scope(|query| query.filter(Category::archived.eq(false)))`. The options keep their order by
    /// title after any order that `scope` gives.
    /// Beside [`query_with`](Self::query_with), both apply, in the order of the calls.
    pub fn scope<F>(mut self, scope: F) -> Self
    where
        F: Fn(R::Query) -> R::Query + Send + Sync + 'static,
    {
        self.spec.options_mut().set_scope(scope);
        self
    }

    /// Narrows the records for the panel's user, as [`scope`](Self::scope) does for everyone, as in
    /// `query_with(|query, user: &User| query.filter(User::team_id.eq(user.team_id)))`.
    /// Beside [`scope`](Self::scope), both apply, in the order of the calls.
    pub fn query_with<U, F>(mut self, modify: F) -> Self
    where
        U: Send + Sync + 'static,
        F: Fn(R::Query, &U) -> R::Query + Send + Sync + 'static,
    {
        self.spec.options_mut().set_modify_query(modify);
        self
    }

    /// Searches the related model's `columns` as the user types, in place of the title column, as in
    /// `searchable_columns([User::name, User::email])`. Call it again to add columns of another type.
    pub fn searchable_columns<C>(mut self, columns: impl IntoIterator<Item = C>) -> Self
    where
        C: ModelColumn<R>,
        C::Value: Searchable,
    {
        self.spec
            .options_mut()
            .set_search_columns(columns.into_iter().map(|column| column.name()));
        self
    }

    /// Labels each option with `label` of its record, as in
    /// `option_label(|user: &User| format!("{} ({})", user.name, user.email))`, in place of its title.
    pub fn option_label_with<L: Into<String>>(mut self, label: impl Fn(&R) -> L + Send + Sync + 'static) -> Self {
        self.spec
            .options_mut()
            .set_option_label(move |record: &R| label(record).into());
        self
    }

    /// Describes each option with `describe` of its record, in a line under its label, as in
    /// `option_description(|user: &User| Some(user.email.clone()))`.
    pub fn option_description_with(mut self, describe: impl Fn(&R) -> Option<String> + Send + Sync + 'static) -> Self {
        self.spec.options_mut().set_option_description(describe);
        self
    }

    /// Shows the image at the URL that `image` gives each option's record before its label, such as
    /// a person's avatar: `option_image(User::avatar_url)`.
    pub fn option_image_with(mut self, image: impl Fn(&R) -> Option<String> + Send + Sync + 'static) -> Self {
        self.spec.options_mut().set_option_image(image);
        self
    }

    /// Loads at most `limit` options at a time, rather than [`OPTIONS_LIMIT`].
    pub fn options_limit(mut self, limit: u64) -> Self {
        self.spec.options_mut().set_limit(limit);
        self
    }

    /// Lets the user create a record of the related model in a modal, through the form of its
    /// resource in the panel, and chooses it. The select offers it to a user whom that resource's
    /// policy allows to `create`; the record is saved through the resource's write path, with its
    /// validation, hooks and events, and labelled as the select labels its options. Only a resource's
    /// form opens it: anywhere else, a relation manager's form included, it fails the boot.
    pub fn create_option_form(mut self) -> Self {
        self.spec.options_mut().set_create_option_form();
        self
    }

    /// Lets the user create a record of the related model in a modal, as
    /// [`create_option_form`](Self::create_option_form) does, through the form that `form` builds
    /// in place of its resource's, as in
    /// `create_option_form_with(|form: Form<Venue>| form.components([TextInput::new(Venue::name).required()]))`.
    /// The record is saved through the related resource's write path, under its policy, with its
    /// hooks and events. The panel fails to boot when the form has a field that the resource's own
    /// form hasn't, or leaves out a column that a create needs.
    pub fn create_option_form_with(mut self, form: impl FnOnce(Form<R>) -> Form<R>) -> Self {
        self.spec.options_mut().set_create_form(form(Form::new()).into());
        self
    }

    /// Lets the user edit the chosen record of the related model in a modal, through the form of its
    /// resource in the panel, under that resource's policy's `update`, and relabels it. Only a
    /// resource's form opens it, as with [`create_option_form`](Self::create_option_form). A select
    /// of several records, as [`belongs_to_many`](Select::belongs_to_many) gives, has no one record
    /// to edit, so it doesn't compile there.
    pub fn edit_option_form(mut self) -> Self
    where
        R: HasKey,
        V: ChoosesOne<R::Key>,
    {
        self.spec.options_mut().set_edit_option_form();
        self
    }

    /// Lets the user choose from the table of `Res`, the related model's resource in the panel, in a
    /// modal: its columns, search, sort, filters and tabs, over the records that the select offers, as
    /// in `table_select::<CustomerResource>()`. The select still searches its options as the user
    /// types. The table shows to a user whom that resource's policy allows to `view_any`, without its
    /// actions.
    pub fn table_select<Res: ModelResource<Model = R>>(mut self) -> Self {
        self.spec.options_mut().set_table_select();
        self
    }

    /// Loads the first options as the select shows, rather than when it first opens.
    pub fn preload(mut self) -> Self {
        self.spec.preload = true;
        self
    }
}

impl SelectSpec {
    fn options_mut(&mut self) -> &mut RecordOptions {
        self.field
            .relationship_mut()
            .expect("a select of a related model's records has its relationship")
    }
}

impl<M: HasQuery, V> Select<M, V, M> {
    /// Leaves the record being edited out of the options of a relationship to the form's own model,
    /// such as a category's parent, and keeps a write from choosing it.
    pub fn ignore_record(mut self) -> Self {
        self.spec.options_mut().set_ignore_record();
        self
    }
}

impl<M> CheckboxList<M, RelatedKeys> {
    /// A checkbox for each record of a related model, which `relation`, a `#[belongs_to_many]`
    /// relation such as `Post::tags`, links to the record through its join table, labelled by
    /// `title`, the related model's text column. It shows the first [`OPTIONS_LIMIT`] records by
    /// title, and saves as [`Select::belongs_to_many`] does.
    pub fn belongs_to_many<R, Q, T>(_relation: R, title: T) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        T: ModelColumn<<M as HasRelation<R>>::Related>,
        T::Value: Searchable,
    {
        Self::for_relation(relation_name::<R>(), RecordOptions::new(title.name(), OPTIONS_LIMIT))
    }
}

impl FormSpec {
    /// The options of the records of `related` whose keys are `values`, among those that the
    /// relationship field `field` offers, which one `in (..)` query reads: for each value, in order,
    /// its record's option, or none when there is no such record. Each is none when `field` isn't a
    /// relationship field.
    pub async fn relationship_options_for<U: Sync>(
        &self,
        user: Option<&U>,
        field: &str,
        related: &dyn Resource<U>,
        values: &[Value],
    ) -> laravel::Result<Vec<Option<SelectOption>>> {
        match self.relationship(field) {
            Some(options) => related.reads().record_options_for(user, options, values).await,
            None => Ok(vec![None; values.len()]),
        }
    }

    pub(crate) fn relationship(&self, field: &str) -> Option<&RecordOptions> {
        self.fields()
            .filter(|candidate| candidate.name() == field)
            .find_map(Field::relationship)
    }
}

/// The value of a field of a `#[belongs_to_many]` relation: the keys of the records it links, which
/// the browser sends as a list of text or numbers, as text. `#[halogen::resource]` reads each one as
/// the related model's key.
#[derive(Debug, Clone, Copy)]
pub struct RelatedKeys;

impl FormValue for RelatedKeys {
    type Input = Vec<String>;

    const LIST: bool = true;

    fn decode(value: Value) -> Option<Vec<String>> {
        match value {
            Value::Array(keys) => keys.into_iter().map(as_text).collect(),
            _ => None,
        }
    }

    fn encode(keys: Vec<String>) -> Value {
        Value::Array(keys.into_iter().map(Value::String).collect())
    }

    fn json_schema() -> Schema {
        array_of(schema(json!({ "type": ["string", "integer"] })))
    }
}

/// A `#[belongs_to_many]` field chooses several records, so it takes `min_items`, `max_items` and
/// `max_items_for_processing` as a multiple select does.
impl List for RelatedKeys {}

// No public laravel-rust item gives it. `#[halogen::resource]` fails the panel's boot when a field's name differs from
// it.
pub(crate) fn relation_name<R>() -> &'static str {
    let name = type_name::<R>();
    name.rsplit("::").next().unwrap_or(name)
}

pub(crate) fn attached(value: &Value, linked: Option<&Value>) -> Option<Vec<String>> {
    let Value::Array(keys) = value else {
        return None;
    };
    let linked: HashSet<String> = match linked {
        Some(Value::Array(linked)) => linked.iter().cloned().filter_map(as_text).collect(),
        _ => HashSet::new(),
    };
    let mut seen = HashSet::with_capacity(keys.len());
    let mut attached = Vec::new();
    for key in keys {
        let key = as_text(key.clone())?;
        if !linked.contains(&key) && seen.insert(key.clone()) {
            attached.push(key);
        }
    }
    Some(attached)
}

/// The error of a relationship field that chooses a record it may not: the usual `422`, with the
/// `exists` rule's message, labelled as the form labels the field.
pub(crate) fn invalid_choice(form: &FormSpec, field: &'static str, wording: &Wording) -> laravel::Error {
    let mut errors = InvalidInput::new();
    add_invalid_choice(&mut errors, form, field, wording);
    errors.into()
}

pub(crate) fn add_invalid_choice(errors: &mut InvalidInput, form: &FormSpec, field: &'static str, wording: &Wording) {
    let label = form
        .fields()
        .find(|candidate| candidate.name() == field)
        .map(|field| field.field_rules().attribute(&field.label()))
        .unwrap_or_default();
    errors.add(field, with_attribute(&wording.message("validation.exists"), &label));
}

pub(crate) fn option_of(record: &Value, key: &str, title: &str) -> SelectOption {
    let text = |value: &Value| match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        value => value.to_string(),
    };
    let value = text(&record[key]);
    let label = match text(&record[title]) {
        label if label.is_empty() => value.clone(),
        label => label,
    };
    SelectOption::new(value, label)
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use serde_json::{Map, json};

    use super::*;
    use crate::ErasedRecord;
    use crate::form::{FieldAccess, FormComponent, FormComponentSpec, Operation, SelectModals, TextInput};
    use crate::model_column::fixtures::{Post, Tag, User};

    fn schema<V: 'static, R: 'static>(select: &Select<Post, V, R>) -> Value {
        serde_json::to_value(select.spec.to_schema()).unwrap()
    }

    #[test]
    fn a_relationship_reads_its_options_as_its_modifiers_say() {
        let select = Select::relationship(Post::ID, User::NAME)
            .searchable_columns([User::NAME, User::EMAIL])
            .query_with(|mut query, user: &String| {
                query.push(format!("team of {user}"));
                query
            })
            .option_label_with(|_: &User| "Ann (ann@example.com)")
            .preload();
        assert_eq!(
            schema(&select)["relationship"],
            json!({ "titleAttribute": "name", "preload": true })
        );
        let options = select.spec.field.relationship().unwrap();
        assert_eq!(options.title(), "name");
        assert_eq!(options.search_columns(), ["name", "email"]);
        assert_eq!(options.modified(&"ann".to_owned()).unwrap(), ["team of ann"]);
        assert!(options.modified(&1).is_none());
        let ann = json!({ "id": 7, "name": "Ann" });
        let user = ErasedRecord::new("users", &User);
        assert_eq!(options.option(&user, &ann, "id").label, "Ann (ann@example.com)");

        let scoped = Select::<Post, _, _>::relationship(Post::ID, User::NAME).scope(|mut query| {
            query.push("authors".to_owned());
            query
        });
        let scoped = scoped.spec.field.relationship().unwrap();
        assert_eq!(scoped.modified(&1).unwrap(), ["authors"]);
        let both = Select::<Post, _, _>::relationship(Post::ID, User::NAME)
            .query_with(|mut query, user: &String| {
                query.push(format!("team of {user}"));
                query
            })
            .scope(|mut query| {
                query.push("authors".to_owned());
                query
            });
        let both = both.spec.field.relationship().unwrap();
        assert_eq!(both.modified(&"ann".to_owned()).unwrap(), ["team of ann", "authors"]);

        let plain = Select::relationship(Post::ID, User::NAME);
        let plain = plain.spec.field.relationship().unwrap();
        assert_eq!(plain.search_columns(), ["name"]);
        assert!(!plain.modifies_query());
        assert_eq!(plain.option(&user, &ann, "id").label, "Ann");
    }

    #[test]
    fn a_relationship_to_its_own_model_can_ignore_the_record_being_edited() {
        let parent = Select::relationship(Post::ID, Post::TITLE).ignore_record();
        assert_eq!(schema(&parent)["relationship"]["ignoreRecord"], json!(true));
        let mut options = parent.spec.field.relationship().unwrap().clone();
        assert_eq!(options.except(), None);
        options.set_except(Some("4"));
        assert_eq!(options.except(), Some("4"));

        let mut other = Select::relationship(Post::ID, Post::TITLE)
            .spec
            .field
            .relationship()
            .unwrap()
            .clone();
        other.set_except(Some("4"));
        assert_eq!(other.except(), None);
    }

    #[test]
    fn an_option_carries_the_description_and_the_image_of_its_record() {
        let select = Select::relationship(Post::ID, User::NAME)
            .option_description_with(|_: &User| Some("Section editor".into()))
            .option_image_with(|_: &User| Some("/storage/avatars/ann.png".into()))
            .options_limit(10);
        let options = select.spec.field.relationship().unwrap();
        assert_eq!(options.limit(), 10);
        let user = ErasedRecord::new("users", &User);
        let option = options.option(&user, &json!({ "id": 7, "name": "Ann" }), "id");
        assert_eq!(
            serde_json::to_value(option).unwrap(),
            json!({
                "value": "7",
                "label": "Ann",
                "description": "Section editor",
                "image": "/storage/avatars/ann.png",
            })
        );
        let tree = Select::tree(Post::ID, Post::TITLE, Post::ID);
        let option = tree.spec.field.relationship().unwrap().option(
            &ErasedRecord::new("posts", &Post),
            &json!({ "id": 7, "title": "Rust" }),
            "id",
        );
        assert_eq!(option.parent.as_deref(), Some("7"));
    }

    #[test]
    fn the_modals_show_only_as_the_users_grant_says() {
        let mut select = Select::relationship(Post::ID, User::NAME)
            .create_option_form()
            .edit_option_form();
        select.spec.options_mut().set_table_select();
        let options = select.spec.field.relationship().unwrap();
        assert!(options.has_create_option_form() && options.has_edit_option_form() && options.has_table_select());
        let shown = |access: &FieldAccess| {
            let schema = select.spec.to_schema_for(access).unwrap();
            (
                schema.props.get("createOptionForm").cloned(),
                schema.props.get("editOptionForm").cloned(),
                schema.props.get("tableSelect").cloned(),
            )
        };
        assert_eq!(shown(&FieldAccess::default()), (None, None, None));
        let mut access = FieldAccess::default();
        access.grant_select_modals(
            "id",
            SelectModals {
                create_option_form: false,
                edit_option_form: true,
                table_select: true,
            },
        );
        assert_eq!(shown(&access), (None, Some(json!(true)), Some(json!(true))));
    }

    #[test]
    fn a_create_option_form_of_its_own_offers_the_create_modal_with_its_form() {
        let select = Select::relationship(Post::ID, User::NAME)
            .create_option_form_with(|form: Form<User>| form.components((TextInput::new(User::NAME).required(),)));
        let options = select.spec.field.relationship().unwrap();
        assert!(options.has_create_option_form() && !options.has_edit_option_form());
        let form = options.create_form().expect("the select's own form");
        assert_eq!(form.fields().map(Field::name).collect::<Vec<_>>(), ["name"]);
    }

    #[test]
    fn an_option_is_the_records_key_and_title() {
        let option = option_of(&json!({ "id": 7, "name": "Ann" }), "id", "name");
        assert_eq!((option.value.as_str(), option.label.as_str()), ("7", "Ann"));
        let untitled = option_of(&json!({ "slug": "news", "name": null }), "slug", "name");
        assert_eq!((untitled.value.as_str(), untitled.label.as_str()), ("news", "news"));
    }

    #[test]
    fn a_belongs_to_many_field_is_named_after_its_relation_and_chooses_several() {
        let select = serde_json::to_value(Select::belongs_to_many(Post::tags, Tag::NAME).spec.to_schema()).unwrap();
        assert_eq!(select["name"], "tags");
        assert_eq!(select["multiple"], true);
        assert_eq!(select["default"], json!([]));
        assert_eq!(select["relationship"], json!({ "titleAttribute": "name" }));
        assert!(select.get("options").is_none());

        let list = CheckboxList::<Post, _>::belongs_to_many(Post::tags, Tag::NAME).columns(2);
        let list = serde_json::to_value(Box::new(list).into_spec().to_schema()).unwrap();
        assert_eq!(list["component"], "CheckboxList");
        assert_eq!(list["name"], "tags");
        assert_eq!(list["relationship"], json!({ "titleAttribute": "name" }));
    }

    #[test]
    fn related_keys_are_a_list_of_text_or_numbers() {
        assert_eq!(
            RelatedKeys::decode(json!(["1", 2])),
            Some(vec!["1".to_owned(), "2".to_owned()])
        );
        assert_eq!(RelatedKeys::decode(json!([])), Some(Vec::new()));
        for invalid in [json!("1"), json!([null]), json!([true]), json!([["1"]])] {
            assert_eq!(RelatedKeys::decode(invalid.clone()), None, "{invalid}");
        }
    }

    #[test]
    fn the_attached_keys_are_those_not_linked_yet() {
        let linked = json!([1, "2"]);
        assert_eq!(
            attached(&json!(["1", 3, "3", 4]), Some(&linked)),
            Some(vec!["3".into(), "4".into()])
        );
        assert_eq!(attached(&json!(["2"]), Some(&linked)), Some(Vec::new()));
        assert_eq!(attached(&json!(["5"]), None), Some(vec!["5".into()]));
        assert_eq!(attached(&json!("5"), None), None);
        assert_eq!(attached(&json!([null]), None), None);
    }

    // 100k keys are a 1.9 MB request.
    #[test]
    fn a_hundred_thousand_keys_are_a_quick_422() {
        let keys: Vec<Value> = (0..100_000).map(|key| json!(key.to_string())).collect();
        let form = Form::<Post>::new().components((Select::belongs_to_many(Post::tags, Tag::NAME),));
        let input = Map::from_iter([("tags".to_owned(), Value::Array(keys.clone()))]);
        let started = Instant::now();
        let error = form.spec.dehydrate(Operation::Edit, input, None).unwrap_err();
        assert_eq!(error.status().as_u16(), 422);
        assert_eq!(error.to_string(), "The tags field has more than 500 items.");

        let linked = Value::Array(keys[..50_000].to_vec());
        let added = attached(&Value::Array([keys.clone(), keys].concat()), Some(&linked)).unwrap();
        assert_eq!(added.len(), 50_000);
        assert!(started.elapsed() < Duration::from_secs(1), "{:?}", started.elapsed());

        let capped = Select::belongs_to_many(Post::tags, Tag::NAME).max_items_for_processing(2);
        let form = Form::<Post>::new().components((capped,));
        let three = Map::from_iter([("tags".to_owned(), json!(["1", "2", "3"]))]);
        assert!(form.spec.dehydrate(Operation::Edit, three.clone(), None).is_err());
        let raised = Select::belongs_to_many(Post::tags, Tag::NAME).max_items_for_processing(3);
        let form = Form::<Post>::new().components((raised,));
        assert!(form.spec.dehydrate(Operation::Edit, three, None).is_ok());
    }
}
