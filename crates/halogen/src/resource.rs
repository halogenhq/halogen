use std::any::TypeId;
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use laravel::auth::{Ability, Access};
use laravel::str::Str;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::schema;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = laravel::Result<T>> + Send + 'a>>;

/// A model managed by a panel, which `#[halogen::resource]` implements.
///
/// Every method that reads or writes records checks the policy: `view_any` for `index` and
/// `matching_keys`, `create` for `store`, `update` for `show` (which backs the edit page) and
/// `update`, and `delete` for `destroy` and for each record of `destroy_many`. The relationship
/// methods read the related models' records, which the panel authorizes with those models' resources.
///
/// The pages receive a projection of each record rather than the whole model: the attributes that
/// [`index_attributes`] and [`edit_attributes`] name.
pub trait Resource<U>: Send + Sync + 'static {
    fn slug(&self) -> &str;
    fn schema(&self) -> schema::Resource;

    /// The model's `TypeId`, by which the panel finds the resource of a relationship's related model.
    fn model(&self) -> TypeId;

    /// The relationships of the form's selects and of the table's filters: each one's foreign key
    /// column, with its related model's `TypeId`. A select and a filter on one column share it.
    fn relationships(&self) -> Vec<(&'static str, TypeId)>;

    /// The options of the relationship select on `field`: at most
    /// [`OPTIONS_LIMIT`](crate::form::fields::relation::OPTIONS_LIMIT) related records whose title
    /// contains `search`, ordered by title. None when `field` isn't a relationship select.
    fn relationship_options<'a>(
        &'a self,
        field: &'a str,
        search: Option<&'a str>,
    ) -> BoxFuture<'a, Vec<schema::SelectOption>>;

    /// The option of the related record whose key is `value`, the value of the relationship select
    /// on `field`. None when there is no such record.
    fn relationship_option<'a>(
        &'a self,
        field: &'a str,
        value: &'a Value,
    ) -> BoxFuture<'a, Option<schema::SelectOption>>;

    fn can_view_any<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    fn can_create<'a>(&'a self, user: &'a U) -> BoxFuture<'a, bool>;
    /// The schema of the list page. A relationship filter whose column is in `related`, the
    /// relationships whose records the user may see, offers those records; any other offers none.
    fn index_schema<'a>(&'a self, related: &'a [&'a str]) -> BoxFuture<'a, schema::Resource>;
    fn index<'a>(&'a self, user: &'a U, query: TableQuery) -> BoxFuture<'a, IndexRecords>;

    /// The route keys of the records that the query's search and filters match, at most `limit`
    /// of them, in key order. The sort and page are ignored.
    fn matching_keys<'a>(&'a self, user: &'a U, query: TableQuery, limit: u64) -> BoxFuture<'a, Vec<String>>;
    fn show<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, EditRecord>;
    fn store<'a>(&'a self, user: &'a U, input: Map<String, Value>) -> BoxFuture<'a, Value>;
    fn update<'a>(&'a self, user: &'a U, key: &'a str, input: Map<String, Value>) -> BoxFuture<'a, Value>;
    fn destroy<'a>(&'a self, user: &'a U, key: &'a str) -> BoxFuture<'a, ()>;

    /// Deletes the records one by one, so that each gets its own policy check, hooks and events.
    /// Returns how many were deleted: invalid keys, missing records, records the policy denies and
    /// records whose delete fails are skipped.
    fn destroy_many<'a>(&'a self, user: &'a U, keys: &'a [String]) -> BoxFuture<'a, u64>;
}

/// What a user may do to a record, by the names the pages use: `update` and `delete`, when the
/// policy allows them.
pub type Abilities = Vec<&'static str>;

/// A page of the list, which [`Resource::index`] returns.
#[derive(Debug, Clone, PartialEq)]
pub struct IndexRecords {
    /// The paginator, as the framework serializes it, with each record projected.
    pub records: Value,
    /// What the user may do to each record of the page, by route key.
    pub can: BTreeMap<String, Abilities>,
}

/// The record of the edit page, which [`Resource::show`] returns.
#[derive(Debug, Clone, PartialEq)]
pub struct EditRecord {
    /// The record, projected.
    pub record: Value,
    /// What the user may do to the record.
    pub can: Abilities,
}

/// The attributes that the list page receives of each record: its route key, its title and the
/// table's columns.
pub fn index_attributes(schema: &schema::Resource) -> Vec<String> {
    let columns = schema.table.columns.iter().map(|column| column.name.clone());
    unique(record_keys(schema).chain(columns))
}

/// The attributes that the edit page receives of the record: its route key, its title, the form's
/// fields, and the attributes that its placeholders without content show.
pub fn edit_attributes(schema: &schema::Resource) -> Vec<String> {
    let mut fields = Vec::new();
    for component in &schema.form.components {
        form_attributes(&component.component, &component.props, &mut fields);
    }
    unique(record_keys(schema).chain(fields))
}

fn record_keys(schema: &schema::Resource) -> impl Iterator<Item = String> {
    [
        Some(schema.record_route_key_name.clone()),
        schema.record_title_attribute.clone(),
    ]
    .into_iter()
    .flatten()
}

/// The names of a form component's fields, and of its children's in a layout.
fn form_attributes(component: &str, props: &Map<String, Value>, names: &mut Vec<String>) {
    let shows_content = component == "Placeholder" && props.contains_key("content");
    if let (Some(Value::String(name)), false) = (props.get("name"), shows_content) {
        names.push(name.clone());
    }
    for child in props.get("children").and_then(Value::as_array).into_iter().flatten() {
        if let (Some(Value::String(component)), Some(props)) = (child.get("component"), child.as_object()) {
            form_attributes(component, props, names);
        }
    }
}

fn unique(names: impl Iterator<Item = String>) -> Vec<String> {
    let mut unique = Vec::new();
    for name in names {
        if !unique.contains(&name) {
            unique.push(name);
        }
    }
    unique
}

/// A column's value that a page can receive: any type that serializes. `#[halogen::resource]` reads
/// the columns through it, so that a column whose type doesn't serialize, such as a password hash,
/// is left out rather than failing to compile.
pub trait Attribute {
    fn to_attribute(&self) -> Option<Value>;
}

impl<T: Serialize + ?Sized> Attribute for T {
    fn to_attribute(&self) -> Option<Value> {
        serde_json::to_value(self).ok()
    }
}

/// The record's attributes named `names`. `attribute` reads one from the model's typed field, and
/// gives `None` for a name that isn't a column the resource binds, or whose type doesn't serialize,
/// such as a password hash. Those come from `serialized`, the record as its model serializes it,
/// which runs once at most and leaves out the fields that the model skips.
pub fn project(
    names: &[String],
    attribute: impl Fn(&str) -> Option<Value>,
    serialized: impl FnOnce() -> laravel::Result<Value>,
) -> laravel::Result<Map<String, Value>> {
    let mut serialized = Some(serialized);
    let mut record = Value::Null;
    let mut projected = Map::new();
    for name in names {
        let value = match attribute(name) {
            Some(value) => value,
            None => {
                if let Some(serialized) = serialized.take() {
                    record = serialized()?;
                }
                match record.get(name) {
                    Some(value) => value.clone(),
                    None => continue,
                }
            }
        };
        projected.insert(name.clone(), value);
    }
    Ok(projected)
}

/// The names a resource shows for its model, derived from the model's name as Filament does: the
/// records of `BlogPost` are listed at `blog-posts` under "Blog Posts", and each is a "blog post".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    pub slug: String,
    pub model_label: String,
    pub plural_model_label: String,
    pub navigation_label: String,
}

impl Labels {
    pub fn new(model: &str) -> Self {
        let model = model.kebab();
        Self::derived(model.plural(), &model.replace('-', " "))
    }

    fn derived(slug: String, model_label: &str) -> Self {
        let plural_model_label = model_label.plural();
        Self {
            slug,
            model_label: model_label.to_owned(),
            navigation_label: plural_model_label.title(),
            plural_model_label,
        }
    }

    /// Sets the URL segment, which defaults to the model's name in plural kebab case.
    pub fn slug(mut self, slug: &str) -> Self {
        self.slug = slug.to_owned();
        self
    }

    /// Sets the name of one record. The plural and the navigation label follow from it.
    pub fn model_label(self, label: &str) -> Self {
        Self::derived(self.slug, label)
    }

    /// Sets the name of many records. The navigation label follows from it.
    pub fn plural_model_label(mut self, label: &str) -> Self {
        self.plural_model_label = label.to_owned();
        self.navigation_label = label.title();
        self
    }

    pub fn navigation_label(mut self, label: &str) -> Self {
        self.navigation_label = label.to_owned();
        self
    }
}

/// Parses a record's key from a URL segment into its type, such as `i64` or `String`. Resources
/// find records by the model's route key, which is its key unless `#[model(route_key = "..")]`.
/// A segment that isn't a valid key is a `404`, like a key that no record has.
pub fn parse_key<K: DeserializeOwned>(key: &str) -> laravel::Result<K> {
    serde_json::from_value(Value::String(key.to_owned()))
        .or_else(|_| serde_json::from_str(key))
        .map_err(|_| laravel::abort(404))
}

/// Decodes a record's key from its JSON value, such as a foreign key in a record, into its type.
/// A key that a URL segment would carry as text, such as `"42"` for an `i64`, decodes too.
pub fn decode_key<K: DeserializeOwned>(value: &Value) -> Option<K> {
    match value {
        Value::Null => None,
        Value::String(text) => parse_key(text).ok(),
        value => serde_json::from_value(value.clone()).ok(),
    }
}

/// A table's search, sort, filters and page, read from a query string such as
/// `?search=ann&sort=-name&filter[verified]=1&page=2`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableQuery {
    pub search: Option<String>,
    pub sort: Option<String>,
    pub descending: bool,
    pub page: Option<u64>,
    pub per_page: Option<u64>,
    pub filters: BTreeMap<String, String>,
}

impl TableQuery {
    pub fn parse(query: &str) -> Self {
        let mut table = Self::default();
        for (key, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match &*key {
                "search" => table.search = Some(value.to_owned()),
                "sort" => {
                    table.descending = value.starts_with('-');
                    table.sort = Some(value.trim_start_matches('-').to_owned());
                }
                "page" => table.page = value.parse().ok(),
                "per_page" => table.per_page = value.parse().ok(),
                key => {
                    if let Some(column) = key.strip_prefix("filter[").and_then(|k| k.strip_suffix(']')) {
                        table.filters.insert(column.to_owned(), value.to_owned());
                    }
                }
            }
        }
        table
    }
}

type CheckFn<U> = dyn for<'a> Fn(&'a U) -> BoxFuture<'a, Access> + Send + Sync;
type CheckRecordFn<U, R> = dyn for<'a> Fn(&'a U, &'a R) -> BoxFuture<'a, Access> + Send + Sync;

/// A boxed `#[policy]` method without a record, such as `PostPolicy::create`.
pub struct BoxAbility<U>(Arc<CheckFn<U>>);

impl<U: Send + Sync + 'static> BoxAbility<U> {
    pub fn new<F, M>(ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self(Arc::new(move |user| Box::pin(ability.check(Some(user), ()))))
    }

    pub fn check<'a>(&'a self, user: &'a U) -> BoxFuture<'a, Access> {
        (self.0)(user)
    }
}

impl<U> Clone for BoxAbility<U> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// A boxed `#[policy]` method that takes a record, such as `PostPolicy::update`.
pub struct BoxRecordAbility<U, R>(Arc<CheckRecordFn<U, R>>);

impl<U: Send + Sync + 'static, R: Send + Sync + 'static> BoxRecordAbility<U, R> {
    pub fn new<F, M>(ability: F) -> Self
    where
        F: for<'a> Ability<U, &'a R, M> + 'static,
        M: 'static,
    {
        Self(Arc::new(move |user, record| {
            Box::pin(ability.check(Some(user), record))
        }))
    }

    pub fn check<'a>(&'a self, user: &'a U, record: &'a R) -> BoxFuture<'a, Access> {
        (self.0)(user, record)
    }
}

impl<U, R> Clone for BoxRecordAbility<U, R> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_derive_from_the_model_name() {
        let labels = Labels::new("BlogPost");
        assert_eq!(labels.slug, "blog-posts");
        assert_eq!(labels.model_label, "blog post");
        assert_eq!(labels.plural_model_label, "blog posts");
        assert_eq!(labels.navigation_label, "Blog Posts");
        assert_eq!(Labels::new("Category").slug, "categories");
    }

    #[test]
    fn labels_follow_their_overrides() {
        let labels = Labels::new("Post").model_label("article");
        assert_eq!(labels.slug, "posts");
        assert_eq!(labels.plural_model_label, "articles");
        assert_eq!(labels.navigation_label, "Articles");

        let labels = Labels::new("Person")
            .slug("staff")
            .plural_model_label("staff")
            .navigation_label("Team");
        assert_eq!(labels.slug, "staff");
        assert_eq!(labels.model_label, "person");
        assert_eq!(labels.plural_model_label, "staff");
        assert_eq!(labels.navigation_label, "Team");
    }

    #[test]
    fn keys_parse_into_the_model_key_type() {
        assert_eq!(parse_key::<i64>("42").unwrap(), 42);
        assert_eq!(parse_key::<String>("42").unwrap(), "42");
        assert_eq!(parse_key::<String>("hello-world").unwrap(), "hello-world");
        for bad in ["abc", "4.2", "", "99999999999999999999"] {
            assert_eq!(parse_key::<i64>(bad).unwrap_err().status(), 404, "{bad}");
        }
    }

    #[test]
    fn keys_decode_from_json() {
        use serde_json::json;
        assert_eq!(decode_key::<i64>(&json!(42)), Some(42));
        assert_eq!(decode_key::<i64>(&json!("42")), Some(42));
        assert_eq!(decode_key::<String>(&json!("news")), Some("news".to_owned()));
        assert_eq!(decode_key::<i64>(&json!(null)), None);
        assert_eq!(decode_key::<i64>(&json!("x")), None);
    }

    fn post_schema(record_title_attribute: Option<&str>) -> schema::Resource {
        use crate::form::{Form, Grid, Placeholder, TextInput, Textarea};
        use crate::model_column::fixtures::Post;
        use crate::table::{Table, TextColumn};

        let form = Form::<Post>::new().schema((
            TextInput::new(Post::TITLE),
            Grid::new().schema((Textarea::new(Post::BODY), Placeholder::new("created_at"))),
            Placeholder::new("notice").content("Shown as it is."),
        ));
        let table = Table::<Post>::new().columns((TextColumn::new(Post::TITLE), TextColumn::new(Post::ID)));
        schema::Resource {
            v: schema::Version,
            slug: "posts".into(),
            model_label: "post".into(),
            plural_model_label: "posts".into(),
            navigation_label: "Posts".into(),
            navigation_icon: None,
            record_route_key_name: "id".into(),
            record_title_attribute: record_title_attribute.map(Into::into),
            form: form.to_schema(),
            table: table.to_schema(),
        }
    }

    #[test]
    fn the_list_receives_the_key_the_title_and_the_table_columns() {
        assert_eq!(index_attributes(&post_schema(None)), ["id", "title"]);
        assert_eq!(index_attributes(&post_schema(Some("slug"))), ["id", "slug", "title"]);
    }

    #[test]
    fn the_edit_page_receives_the_form_fields_and_what_placeholders_show() {
        assert_eq!(
            edit_attributes(&post_schema(Some("title"))),
            ["id", "title", "body", "created_at"]
        );
    }

    #[test]
    fn a_projection_reads_typed_attributes_and_serializes_the_rest_once() {
        use serde_json::json;
        use std::cell::Cell;

        let names: Vec<String> = ["id", "title", "created_at", "secret"].map(String::from).into();
        let serialized = Cell::new(0);
        let projected = project(
            &names,
            |name| match name {
                "id" => Some(json!(7)),
                "title" => Some(json!("Hello")),
                _ => None,
            },
            || {
                serialized.set(serialized.get() + 1);
                Ok(json!({ "id": 1, "created_at": "2026-12-02T00:00:00Z", "api_token": "x" }))
            },
        )
        .unwrap();
        assert_eq!(
            Value::Object(projected),
            json!({ "id": 7, "title": "Hello", "created_at": "2026-12-02T00:00:00Z" })
        );
        assert_eq!(serialized.get(), 1);

        let typed = project(&names[..2], |_| Some(json!(1)), || panic!("not serialized")).unwrap();
        assert_eq!(typed.len(), 2);
    }

    #[test]
    fn parses_a_table_query_string() {
        let query = TableQuery::parse("search=ann&sort=-name&page=2&per_page=&filter%5Bverified%5D=1&x=y");
        assert_eq!(query.search.as_deref(), Some("ann"));
        assert_eq!(query.sort.as_deref(), Some("name"));
        assert!(query.descending);
        assert_eq!(query.page, Some(2));
        assert_eq!(query.per_page, None);
        assert_eq!(query.filters.get("verified").map(String::as_str), Some("1"));
    }
}
