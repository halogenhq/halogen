use std::any::type_name;
use std::fmt;
use std::sync::Arc;

use laravel::db::{self, Condition};
use serde_json::Value;

use super::engine::query::{AnyQuery, ModelQuery};
use super::engine::viewer::ErasedUser;
use super::{ErasedRecord, RecordFn};
use crate::form::FormSpec;
use crate::model_type::ModelType;
use crate::schema;

// A relationship's closure over its records' query, with the types that it takes: no user for a scope.
#[derive(Clone)]
struct ModifyQuery {
    query_type: &'static str,
    user_type: Option<&'static str>,
    run: Arc<ModifyFn>,
}

type ModifyFn = dyn Fn(AnyQuery, Option<ErasedUser<'_>>) -> Option<AnyQuery> + Send + Sync;

// A narrowing's closure over the query of its resource's model.
pub(crate) type Narrow = Box<dyn Fn(ModelQuery) -> ModelQuery + Send + Sync>;

/// Which records of a related model a relationship offers as its options, and how it labels them,
/// which [`ResourceReads::record_options`](super::ResourceReads::record_options) reads from the related model's resource: the records of its
/// query scope, narrowed by the relationship's `scope` or `query_with`, whose search columns contain the
/// search, without the record being edited when the relationship ignores it, ordered by the title
/// column and then the key, a page of `limit` at a time, and labelled by the title or by the
/// relationship's `option_label`.
#[derive(Clone)]
pub struct RecordOptions {
    title: &'static str,
    search_columns: Vec<&'static str>,
    // Of `scope` and `query_with`, in the order of their calls.
    modify_query: Vec<ModifyQuery>,
    option_label: Option<RecordFn<String>>,
    option_description: Option<RecordFn<Option<String>>>,
    option_image: Option<RecordFn<Option<String>>>,
    parent: Option<&'static str>,
    create_option_form: bool,
    create_form: Option<Arc<FormSpec>>,
    edit_option_form: bool,
    table_select: bool,
    ignore_record: bool,
    search: Option<String>,
    except: Option<String>,
    limit: u64,
    page: u64,
    model: Option<ModelType>,
}

impl RecordOptions {
    /// The first `limit` records, labelled by their `title` column, which the search looks in.
    pub fn new(title: &'static str, limit: u64) -> Self {
        Self {
            model: None,
            title,
            search_columns: Vec::new(),
            modify_query: Vec::new(),
            option_label: None,
            option_description: None,
            option_image: None,
            parent: None,
            create_option_form: false,
            create_form: None,
            edit_option_form: false,
            table_select: false,
            ignore_record: false,
            search: None,
            except: None,
            limit,
            page: 1,
        }
    }

    /// The column that orders the records and labels them, unless an `option_label` does.
    pub fn title(&self) -> &'static str {
        self.title
    }

    /// The search, which keeps the records whose search columns contain it.
    pub fn search(&self) -> Option<&str> {
        self.search.as_deref()
    }

    /// The columns that the search looks in: the title column unless `searchable_columns` sets them.
    pub fn search_columns(&self) -> &[&'static str] {
        if self.search_columns.is_empty() {
            std::slice::from_ref(&self.title)
        } else {
            &self.search_columns
        }
    }

    /// The route key of the record to leave out: the one being edited, when the relationship
    /// ignores it.
    pub fn except(&self) -> Option<&str> {
        self.except.as_deref().filter(|_| self.ignore_record)
    }

    /// In a tree, the related model's column that holds the key of the record each one sits under.
    pub fn parent(&self) -> Option<&'static str> {
        self.parent
    }

    /// The most records to read, which is a page's size.
    pub fn limit(&self) -> u64 {
        self.limit
    }

    /// The page of records to read, from 1.
    pub fn page(&self) -> u64 {
        self.page
    }

    // `query`, a query of the related model, as the relationship narrows it for `user`. A closure that takes the user
    // keeps no record for a guest.
    pub(crate) fn modify_query(&self, query: ModelQuery, user: Option<ErasedUser<'_>>) -> laravel::Result<ModelQuery> {
        if user.is_none() && self.modify_query.iter().any(|modify| modify.user_type.is_some()) {
            return Ok(query.filter(db::any(Vec::<Condition>::new())));
        }
        self.modify_query.iter().try_fold(query, |query, modify| {
            let given = query.type_name();
            query.through(&|query| (modify.run)(query, user)).ok_or_else(|| {
                laravel::Error::msg(format!(
                    "a relationship's `query_with` takes a `{}` and a `{}`, its related model's query and the panel's \
                     user, not a `{given}` and a `{}`",
                    modify.query_type,
                    modify.user_type.unwrap_or("guest"),
                    user.map_or("guest", ErasedUser::type_name),
                ))
            })
        })
    }

    pub(crate) fn modifies_query(&self) -> bool {
        !self.modify_query.is_empty()
    }

    // The option of `record`, a related record, whose JSON is `json` and whose key column is `key`: its key, as text,
    // its label, the description and the image that the relationship gives it, and, in a tree, the key of its parent.
    pub(crate) fn option(&self, record: &ErasedRecord<'_>, json: &Value, key: &str) -> schema::SelectOption {
        let mut option = crate::form::option_of(json, key, self.title);
        if let Some(label) = &self.option_label {
            option.label = label.call(record);
        }
        option.description = self
            .option_description
            .as_ref()
            .and_then(|describe| describe.call(record));
        option.image = self.option_image.as_ref().and_then(|image| image.call(record));
        option.parent = self.parent.and_then(|parent| crate::table::option_text(&json[parent]));
        option
    }

    pub(crate) fn set_search_columns(&mut self, columns: impl IntoIterator<Item = &'static str>) {
        self.search_columns.extend(columns);
    }

    pub(crate) fn set_scope<Q: Send + 'static>(&mut self, scope: impl Fn(Q) -> Q + Send + Sync + 'static) {
        self.add_modify_query(ModifyQuery {
            query_type: type_name::<Q>(),
            user_type: None,
            run: Arc::new(move |query, _| Some(Box::new(scope(*query.downcast::<Q>().ok()?)))),
        });
    }

    pub(crate) fn set_modify_query<Q, U, F>(&mut self, modify: F)
    where
        Q: Send + 'static,
        U: Send + Sync + 'static,
        F: Fn(Q, &U) -> Q + Send + Sync + 'static,
    {
        self.add_modify_query(ModifyQuery {
            query_type: type_name::<Q>(),
            user_type: Some(type_name::<U>()),
            run: Arc::new(move |query, user| {
                let user = user?.downcast_ref::<U>()?;
                Some(Box::new(modify(*query.downcast::<Q>().ok()?, user)))
            }),
        });
    }

    // The last call of a setter replaces its earlier one.
    fn add_modify_query(&mut self, modify: ModifyQuery) {
        self.modify_query
            .retain(|earlier| earlier.user_type.is_some() != modify.user_type.is_some());
        self.modify_query.push(modify);
    }

    pub(crate) fn set_option_label<R: 'static>(&mut self, label: impl Fn(&R) -> String + Send + Sync + 'static) {
        self.option_label = Some(RecordFn::new(label));
    }

    pub(crate) fn set_option_description<R: 'static>(
        &mut self,
        describe: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_description = Some(RecordFn::new(describe));
    }

    pub(crate) fn set_option_image<R: 'static>(
        &mut self,
        image: impl Fn(&R) -> Option<String> + Send + Sync + 'static,
    ) {
        self.option_image = Some(RecordFn::new(image));
    }

    pub(crate) fn set_parent(&mut self, parent: &'static str) {
        self.parent = Some(parent);
    }

    /// Whether the relationship's select lets the user create a related record in a modal, through
    /// the related model's resource.
    pub fn has_create_option_form(&self) -> bool {
        self.create_option_form
    }

    /// Whether the relationship's select lets the user edit the chosen related record in a modal,
    /// through the related model's resource.
    pub fn has_edit_option_form(&self) -> bool {
        self.edit_option_form
    }

    pub(crate) fn set_create_option_form(&mut self) {
        self.create_option_form = true;
    }

    pub(crate) fn create_form(&self) -> Option<Arc<FormSpec>> {
        self.create_form.clone()
    }

    pub(crate) fn set_create_form(&mut self, form: FormSpec) {
        self.create_option_form = true;
        self.create_form = Some(Arc::new(form));
    }

    pub(crate) fn set_edit_option_form(&mut self) {
        self.edit_option_form = true;
    }

    /// Whether the relationship's select lets the user choose from the table of the related model's
    /// resource in a modal.
    pub fn has_table_select(&self) -> bool {
        self.table_select
    }

    pub(crate) fn set_table_select(&mut self) {
        self.table_select = true;
    }

    pub(crate) fn opens_option_form(&self) -> bool {
        self.create_option_form || self.edit_option_form
    }

    pub(crate) fn opens_modals(&self) -> bool {
        self.opens_option_form() || self.table_select
    }

    #[track_caller]
    pub(crate) fn set_limit(&mut self, limit: u64) {
        assert!(limit > 0, "`options_limit` loads one record at least");
        self.limit = limit;
    }

    pub(crate) fn set_ignore_record(&mut self) {
        self.ignore_record = true;
    }

    pub(crate) fn is_ignoring_record(&self) -> bool {
        self.ignore_record
    }

    pub(crate) fn set_title(&mut self, title: &'static str) {
        self.title = title;
    }

    pub(crate) fn set_search(&mut self, search: Option<&str>) {
        self.search = search.map(Into::into);
    }

    pub(crate) fn set_except(&mut self, record: Option<&str>) {
        self.except = record.map(Into::into);
    }

    pub(crate) fn set_page(&mut self, page: u64) {
        self.page = page.max(1);
    }

    pub(crate) fn of_model<R: 'static>(mut self) -> Self {
        self.model = Some(ModelType::of::<R>());
        self
    }

    pub(crate) fn model(&self) -> Option<ModelType> {
        self.model
    }
}

impl fmt::Debug for RecordOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordOptions")
            .field("title", &self.title)
            .field("search_columns", &self.search_columns)
            .field("parent", &self.parent)
            .field("create_option_form", &self.create_option_form)
            .field("create_form", &self.create_form.is_some())
            .field("edit_option_form", &self.edit_option_form)
            .field("table_select", &self.table_select)
            .field("ignore_record", &self.ignore_record)
            .field("search", &self.search)
            .field("except", &self.except)
            .field("limit", &self.limit)
            .field("page", &self.page)
            .finish_non_exhaustive()
    }
}

// The fixtures' queries are the clauses that the closures add to them.
#[cfg(test)]
impl RecordOptions {
    pub(crate) fn modified<U: std::any::Any + Send + Sync>(&self, user: &U) -> Option<Vec<String>> {
        let query: AnyQuery = Box::<Vec<String>>::default();
        let user = Some(ErasedUser::new(user));
        let query = self
            .modify_query
            .iter()
            .try_fold(query, |query, modify| (modify.run)(query, user))?;
        Some(*query.downcast().expect("the closure's query"))
    }
}
