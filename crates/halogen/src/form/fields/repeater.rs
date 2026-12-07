use std::any::Any;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
use serde_json::{Map, Value};
use sqlx::types::Json;

use super::file_upload::uploads;
use super::repeater_relationship::{HasMany, Relation};
use crate::action::Input;
use crate::form::expr::FieldStates;
use crate::form::{Field, FieldAccess, Form, FormValue, Operation, RuleKind, field};
use crate::model_column::ModelColumn;
use crate::resource::BoxFuture;
use crate::schema;

/// How many items a [`Repeater`] processes by default, as Filament's.
pub const MAX_ITEMS_FOR_PROCESSING: usize = 500;

/// A list of items that each fill a form of their own, bound to a `Json<Vec<T>>` column, or an
/// `Option` of one, of a struct `T` that derives [`halogen::Input`](crate::Input). The derive gives
/// `T` a typed key per field, which the item form's fields take as their column.
///
/// ```ignore
/// #[derive(halogen::Input, Serialize, Deserialize)]
/// pub struct Member {
///     pub name: String,
///     pub role: String,
/// }
///
/// Repeater::new(Team::members)
///     .schema(|item: Form<Member>| {
///         item.columns(2).components((
///             TextInput::new(Member::name).required(),
///             Select::new(Member::role).options([("member", "Member"), ("owner", "Owner")]),
///         ))
///     })
///     .item_label(Member::name)
///     .max_items(10)
/// ```
///
/// The browser sends the items as a JSON array of objects. The server validates each item with the
/// rules of its form's fields, whose conditions read the item's own values, and reports an item's
/// errors under its path, such as `members.0.name`, labelled as the item form labels the field.
/// Each item keeps only the values of its form's fields, which then decode into `T` with serde, so
/// a field of `T` that the form doesn't hold takes its `#[serde(default)]`.
///
/// An item's fields are fields like any other: a file upload, which uploads for the item, a
/// relationship select, whose options the panel serves by the field's path in the item, such as
/// `members.team_id`, a select whose options come from the item's other fields, a field with a
/// policy, and a field that is [`distinct`](crate::form::TextInput::distinct) across the items.
///
/// A list of more than [`MAX_ITEMS_FOR_PROCESSING`] items fails with a `413` before any item is
/// validated, whether a save submits it or the edit page loads it: change the limit with
/// [`max_items_for_processing`](Self::max_items_for_processing). It is separate from
/// [`max_items`](Self::max_items), which validates the list.
///
/// A repeater of a model's related records is [`has_many`](Self::has_many). Its items are records of
/// their own, which upload no files.
pub struct Repeater<M, I> {
    field: Field,
    form: Arc<Form<I>>,
    max_items_for_processing: Option<usize>,
    min_items: Option<u32>,
    max_items: Option<u32>,
    item_label: Option<&'static str>,
    add_action_label: Option<String>,
    addable: bool,
    deletable: bool,
    pub(super) reorderable: bool,
    cloneable: bool,
    collapsible: bool,
    collapsed: bool,
    /// The relation of a has-many repeater, whose items are related records.
    pub(super) relation: Option<Relation>,
    model: PhantomData<fn() -> M>,
}

impl<M, I: Input + FormValue<Input = I>> Repeater<M, I> {
    /// Repeats the item form of [`schema`](Self::schema) for each item of `column`, a `Json<Vec<I>>`
    /// column. It starts without any item.
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: ItemList<Item = I>,
    {
        Self::with_field(Field::of(&column, <C::Value as ItemList>::NULLABLE))
    }
}

impl<M, I: 'static> Repeater<M, I> {
    /// A repeater of the field `name`, which starts without any item.
    pub(super) fn list(name: &'static str, nullable: bool) -> Self {
        Self::with_field(Field::new(name, nullable))
    }

    fn with_field(mut field: Field) -> Self {
        field.set_default(Value::Array(Vec::new()));
        field.rules_mut().add_custom(Rule::list());
        Self {
            field,
            form: Arc::new(Form::new().columns(1)),
            max_items_for_processing: Some(MAX_ITEMS_FOR_PROCESSING),
            min_items: None,
            max_items: None,
            item_label: None,
            add_action_label: None,
            addable: true,
            deletable: true,
            reorderable: true,
            cloneable: false,
            collapsible: false,
            collapsed: false,
            relation: None,
            model: PhantomData,
        }
        .with_items()
    }

    /// Sets the form that each item fills: `build` receives an empty form of one column, as in
    /// `schema(|item: Form<Member>| item.columns(2).components((..)))`.
    ///
    /// # Panics
    ///
    /// When a field of the item form is `unique`, which only a model's column can be, is live with
    /// `after_state_updated`, or shows a form action, both of which run on a form's own state, when
    /// it is a has-many repeater or a select with option forms, which only a form's own fields can
    /// be, when its conditions read one another in a cycle, or when it uploads files in the items of
    /// a has-many repeater, which are records of their own, so that the panel fails to boot.
    #[track_caller]
    pub fn schema(mut self, build: impl FnOnce(Form<I>) -> Form<I>) -> Self {
        let form = build(Form::new().columns(1));
        check_item_form(&form, &format!("`{}` repeater's items", self.field.name()));
        self.form = Arc::new(form);
        self.with_items()
    }

    /// Requires at least `count` items, with the `min_items` rule.
    pub fn min_items(mut self, count: u32) -> Self {
        self.min_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MinItems, Rule::min_items(count as usize));
        self
    }

    /// Allows at most `count` items, with the `max_items` rule. The renderer stops offering to add
    /// one once there are `count`.
    pub fn max_items(mut self, count: u32) -> Self {
        self.max_items = Some(count);
        self.field
            .rules_mut()
            .add(RuleKind::MaxItems, Rule::max_items(count as usize));
        self
    }

    /// Sets how many items the field processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.max_items_for_processing = Some(items);
        self.with_items()
    }

    /// Processes every item, however many there are.
    pub fn without_max_items_for_processing(mut self) -> Self {
        self.max_items_for_processing = None;
        self.with_items()
    }

    /// Labels each item with its value of `column`'s field, as in `item_label(Member::name)`.
    pub fn item_label<C: ModelColumn<I>>(mut self, column: C) -> Self {
        self.item_label = Some(column.name());
        self
    }

    /// Labels the button that adds an item with `label`, rather than "Add to" and the field's label.
    pub fn add_action_label(mut self, label: impl Into<String>) -> Self {
        self.add_action_label = Some(label.into());
        self
    }

    /// Keeps the user from adding items. `max_items` still validates what a save submits.
    pub fn without_adding(mut self) -> Self {
        self.addable = false;
        self
    }

    /// Keeps the user from deleting items. `min_items` still validates what a save submits, and a
    /// has-many repeater keeps the related records that a save leaves out.
    pub fn without_deleting(mut self) -> Self {
        self.deletable = false;
        self.with_items()
    }

    /// Keeps the user from moving items up and down, which they can by default.
    pub fn without_reordering(mut self) -> Self {
        self.reorderable = false;
        self
    }

    /// Lets the user add a copy of an item after it.
    pub fn cloneable(mut self) -> Self {
        self.cloneable = true;
        self
    }

    /// Lets the user collapse each item. Items start expanded.
    pub fn collapsible(mut self) -> Self {
        self.collapsible = true;
        self
    }

    /// Makes the items collapsible and starts them collapsed. An item expands when one of its
    /// fields has an error.
    pub fn collapsed(mut self) -> Self {
        self.collapsible = true;
        self.collapsed = true;
        self
    }

    /// Gives the field the items that the write path resolves and validates, and a has-many
    /// repeater's field what the resource writes them with.
    #[track_caller]
    pub(super) fn with_items(mut self) -> Self {
        if self.relation.is_some()
            && let Some(upload) = self.form.fields().find(|field| uploads(field))
        {
            panic!(
                "the `{}` field of the `{}` repeater's items can't upload files: its items are related records",
                upload.name(),
                self.field.name(),
            );
        }
        let has_many = self.relation.map(|relation| HasMany {
            relation,
            fields: self.form.fields().map(Field::name).collect(),
            shown: self
                .form
                .fields()
                .filter(|field| !field.is_password())
                .map(Field::name)
                .chain(self.form.entry_names())
                .collect(),
            is_deletable: self.deletable,
            max_items_for_processing: self.max_items_for_processing,
        });
        self.field.set_items(Items {
            form: Arc::new(ItemsOf(self.form.clone())),
            max_items_for_processing: self.max_items_for_processing,
            has_many,
        });
        self
    }

    fn to_builtin(&self) -> schema::Repeater {
        let form = self.form.to_schema();
        schema::Repeater {
            field: self.field.base(),
            columns: form.columns,
            min_items: self.min_items,
            max_items: self.max_items,
            item_label: self.item_label.map(Into::into),
            add_action_label: self.add_action_label.clone(),
            addable: self.addable,
            deletable: self.deletable,
            reorderable: self.reorderable,
            cloneable: self.cloneable,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            children: form.components,
        }
    }
}

field!(Repeater<I>);

/// Whether `field` repeats a model's related records.
fn is_has_many(field: &Field) -> bool {
    field.items().is_some_and(|items| items.has_many.is_some())
}

/// Panics, naming the field, when a field of `form`, the form that the `items` of a list fill, such
/// as "`members` repeater's items", is one that only a form's own fields can be, such as `unique`,
/// live, a has-many repeater or a select with option forms, when it shows a
/// form action, which runs on the form's own state, or when its conditions read one another in a
/// cycle, so that the panel fails to boot.
#[track_caller]
pub(super) fn check_item_form<I: 'static>(form: &Form<I>, items: &str) {
    for item in form.fields() {
        let unsupported = if item.is_unique() {
            Some("`unique`, which only a model's column can be")
        } else if item.state_hook().is_some() {
            Some("live, with `after_state_updated`, which runs on a form's own state")
        } else if is_has_many(item) {
            Some("a has-many repeater: only a form's own fields can")
        } else if item
            .relationship()
            .is_some_and(|options| options.has_create_option_form() || options.has_edit_option_form())
        {
            Some("a select with option forms, which only a form's own fields open")
        } else {
            None
        };
        if let Some(unsupported) = unsupported {
            panic!("the `{}` field of the {items} can't be {unsupported}", item.name());
        }
    }
    if let Some(action) = form.actions().next() {
        panic!(
            "the {items} can't show the form action `{}`: only a form's own fields and components can",
            action.name()
        );
    }
    if let Err(error) = form.check(&[]) {
        panic!("the {items}: {error}");
    }
}

/// A column type that holds a list of items that a form fills, which a [`Repeater`] writes: a
/// `Json<Vec<T>>` of a struct `T` that derives [`halogen::Input`](crate::Input), or an `Option` of
/// one.
#[diagnostic::on_unimplemented(
    message = "a repeater can't write a column of type `{Self}`",
    label = "this column isn't a JSON list of items",
    note = "`Repeater::new` takes a `Json<Vec<T>>` column, or an `Option` of one, of a struct `T` that derives `halogen::Input`"
)]
pub trait ItemList {
    /// The type of an item, which its form fills.
    type Item;

    /// Whether the column takes `null`.
    const NULLABLE: bool;
}

impl<T: Input + FormValue<Input = T>> ItemList for Json<Vec<T>> {
    type Item = T;

    const NULLABLE: bool = false;
}

impl<T: Input + FormValue<Input = T>> ItemList for Option<Json<Vec<T>>> {
    type Item = T;

    const NULLABLE: bool = true;
}

/// What the field of a list of items, such as a repeater's or a builder's, holds of them: the forms
/// that the items fill, and how many items it processes. The write path resolves and validates each
/// item with its form, and the edit page formats it.
#[derive(Clone)]
pub(crate) struct Items {
    form: Arc<dyn ItemForm>,
    max_items_for_processing: Option<usize>,
    has_many: Option<HasMany>,
}

/// One kind of item of a list: a repeater's only one, or a builder's blocks of one type.
pub(crate) struct ItemKind<'a> {
    /// The type of block, for a builder's.
    pub(crate) block: Option<&'static str>,
    pub(crate) form: &'a dyn AnyForm,
}

impl Items {
    pub(super) fn new(form: Arc<dyn ItemForm>, max_items_for_processing: Option<usize>) -> Self {
        Self {
            form,
            max_items_for_processing,
            has_many: None,
        }
    }

    /// A has-many repeater's relation, whose related records the items are.
    pub(crate) fn has_many(&self) -> Option<&HasMany> {
        self.has_many.as_ref()
    }

    /// The kinds of item of the list, each with the form it fills.
    pub(crate) fn kinds(&self) -> Vec<ItemKind<'_>> {
        self.form.kinds()
    }

    /// The kind of `item`, and the values that its form fills: the item itself, or a block's `data`.
    /// None for an item that no form fills, such as a block of no declared type.
    pub(crate) fn kind_of<'a>(&'a self, item: &'a Value) -> Option<(ItemKind<'a>, &'a Map<String, Value>)> {
        let item = item.as_object()?;
        let kind = self.form.kind_of(item)?;
        let values = match self.form.values_key() {
            Some(key) => item.get(key)?.as_object()?,
            None => item,
        };
        Some((kind, values))
    }

    /// [`kind_of`](Self::kind_of), with the values to change.
    pub(crate) fn kind_of_mut<'a, 'v>(
        &'a self,
        item: &'v mut Value,
    ) -> Option<(ItemKind<'a>, &'v mut Map<String, Value>)> {
        let item = item.as_object_mut()?;
        let kind = self.form.kind_of(item)?;
        let values = match self.form.values_key() {
            Some(key) => item.get_mut(key)?.as_object_mut()?,
            None => item,
        };
        Some((kind, values))
    }

    /// The path that the errors of the item at `index` of the list `list` start with: `speakers.1`,
    /// or a block's `sections.2.data`.
    pub(crate) fn item_path(&self, list: &str, index: usize) -> String {
        match self.form.values_key() {
            Some(key) => format!("{list}.{index}.{key}"),
            None => format!("{list}.{index}"),
        }
    }

    /// The field at `path` within an item of the list `list`, such as `photo`, or within a block, its
    /// type and name, as `sponsor.logo`, deeper for a list inside the items, as `links.url`, with
    /// whether it is locked for a user with `access` to the list's form.
    fn field<'a>(&'a self, list: &str, path: &str, access: &'a FieldAccess) -> Option<(&'a Field, bool)> {
        let (kind, rest) = match self.form.values_key() {
            Some(_) => {
                let (block, rest) = path.split_once('.')?;
                (self.kinds().into_iter().find(|kind| kind.block == Some(block))?, rest)
            }
            None => (self.kinds().into_iter().next()?, path),
        };
        located(kind.form.fields(), access.items(&item_key(list, kind.block)), rest)
    }

    /// Puts what `user` may do with the items' fields into `access`, under the list's name, and for a
    /// builder, under the list's name and each type of block. A JSON list is written whole, so a user
    /// who may not see or change one of its items' fields may not change the list: it shows
    /// read-only. A has-many repeater's items are records, whose updates write only what the user
    /// may change.
    pub(crate) async fn access(
        &self,
        field: &Field,
        user: &(dyn Any + Send + Sync),
        access: &mut FieldAccess,
    ) -> laravel::Result<()> {
        let mut restricted = false;
        for kind in self.kinds() {
            let items = kind.form.access(user).await?;
            if items == FieldAccess::default() {
                continue;
            }
            restricted |= is_restricted(&items);
            access.items.insert(item_key(field.name(), kind.block), items);
        }
        if restricted && self.has_many.is_none() && !access.read_only.contains(&field.name()) {
            access.read_only.push(field.name());
        }
        Ok(())
    }

    /// The schema of the items as a user with `access` to the list `name` sees them, in place of
    /// the item forms in `props`, the list's props: a repeater's `children`, or each block's.
    pub(crate) fn show_for(&self, name: &str, access: &FieldAccess, props: &mut Map<String, Value>) {
        for kind in self.kinds() {
            let key = item_key(name, kind.block);
            let Some(items) = access.items.get(&key) else {
                continue;
            };
            let children = Value::Array(
                kind.form
                    .schema_for(items)
                    .components
                    .into_iter()
                    .filter_map(|component| serde_json::to_value(component).ok())
                    .collect(),
            );
            let target = match kind.block {
                None => props.get_mut("children"),
                Some(block) => props
                    .get_mut("blocks")
                    .and_then(Value::as_array_mut)
                    .and_then(|blocks| blocks.iter_mut().find(|candidate| candidate["name"] == block))
                    .and_then(|block| block.get_mut("children")),
            };
            if let Some(target) = target {
                *target = children;
            }
        }
    }

    /// Fails with a `413` when `value`, the field `field`'s, holds more items than the field
    /// processes, before anything reads them.
    fn check_count(&self, field: &str, value: Option<&Value>) -> laravel::Result<()> {
        match (self.max_items_for_processing, value) {
            (Some(max), Some(Value::Array(items))) if items.len() > max => Err(laravel::abort_with(
                413,
                format!("The `{field}` field processes at most {max} items."),
            )),
            _ => Ok(()),
        }
    }

    /// Resolves and validates each item of `value`, the field `field`'s input, with the item form,
    /// over its own values, as a user with `access` to the form may write it, and puts in its place
    /// the values that it writes. Each item's errors are added to `errors` under its path, such as
    /// `members.0.name`, as are the values of a [`distinct`](crate::form::TextInput::distinct)
    /// field that an earlier item holds already. A value that isn't a list is left to the field's
    /// `list` rule.
    async fn resolve(
        &self,
        field: &Field,
        operation: Operation,
        value: &mut Value,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        let Value::Array(items) = value else {
            return Ok(());
        };
        self.form.check_list(items, field, errors);
        for (index, item) in items.iter_mut().enumerate() {
            let path = format!("{}.{index}", field.name());
            let values = match item.take() {
                Value::Object(values) => {
                    let access = self.item_access(field.name(), &values, access);
                    self.form.validate(operation, values, &path, access, errors).await?
                }
                _ => None,
            };
            match values {
                Some(values) => *item = Value::Object(values),
                None => {
                    let attribute = field.field_rules().attribute(&field.label());
                    errors.add(path, format!("Item {} of the {attribute} field is invalid.", index + 1));
                }
            }
        }
        self.check_distinct(field.name(), items, errors);
        Ok(())
    }

    /// What a user with `access` to the list `list`'s form may do with the fields of `item`.
    fn item_access<'a>(&self, list: &str, item: &Map<String, Value>, access: &'a FieldAccess) -> &'a FieldAccess {
        let block = self.form.kind_of(item).and_then(|kind| kind.block);
        access.items(&item_key(list, block))
    }

    /// Adds an error under the path of each value of a distinct field of `items`, the list `list`'s,
    /// that an earlier item of the same kind holds already: a `true` that one did, or any other value
    /// that isn't empty, or for a list of values, one of them.
    fn check_distinct(&self, list: &str, items: &[Value], errors: &mut InvalidInput) {
        for kind in self.kinds() {
            for field in kind.form.fields().into_iter().filter(|field| field.is_distinct()) {
                let mut seen: Vec<&Value> = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let Some((of, values)) = self.kind_of(item) else {
                        continue;
                    };
                    if of.block != kind.block {
                        continue;
                    }
                    let held: Vec<&Value> = match values.get(field.name()) {
                        Some(Value::Array(values)) => values.iter().collect(),
                        Some(Value::Bool(false) | Value::Null) | None => Vec::new(),
                        Some(Value::String(text)) if text.trim().is_empty() => Vec::new(),
                        Some(value) => vec![value],
                    };
                    if held.iter().any(|value| seen.contains(value)) {
                        let attribute = field.field_rules().attribute(&field.label());
                        let key = format!("{}.{}", self.item_path(list, index), field.name());
                        errors.add(key, format!("The {attribute} field has a duplicate value."));
                    }
                    seen.extend(held);
                }
            }
        }
    }

    /// The items of `value`, the record's value of the field `field`, as the edit and View pages
    /// show them: each item after its form's `format_state` hooks. Fails with a `413` when there are
    /// more than the field processes.
    fn format(&self, field: &str, value: Value) -> laravel::Result<Value> {
        self.check_count(field, Some(&value))?;
        match value {
            Value::Array(items) => Ok(Value::Array(
                items
                    .into_iter()
                    .map(|item| self.form.format(item))
                    .collect::<laravel::Result<_>>()?,
            )),
            value => Ok(value),
        }
    }
}

impl fmt::Debug for Items {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Items")
            .field("max_items_for_processing", &self.max_items_for_processing)
            .finish_non_exhaustive()
    }
}

/// The key of the access to a list's items in [`FieldAccess`]: the list's name, or for a builder's
/// blocks of a type, the list's name and the type, as `sections.sponsor`.
fn item_key(list: &str, block: Option<&str>) -> String {
    match block {
        Some(block) => format!("{list}.{block}"),
        None => list.to_owned(),
    }
}

/// Whether `access` keeps a user from seeing or changing a field, there or in its lists' items.
fn is_restricted(access: &FieldAccess) -> bool {
    !access.hidden.is_empty() || !access.read_only.is_empty() || access.items.values().any(is_restricted)
}

/// The field at `path` among `fields`, such as `cover`, or a field of a list's items, the list's name
/// and the field's path within its items, as `speakers.photo` or `sections.sponsor.logo`, with
/// whether a user with `access` to `fields` may not change it: it, or the list that holds it, is
/// hidden from them or read-only.
pub(crate) fn located<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    access: &'a FieldAccess,
    path: &str,
) -> Option<(&'a Field, bool)> {
    let (name, rest) = match path.split_once('.') {
        Some((name, rest)) => (name, Some(rest)),
        None => (path, None),
    };
    let field = fields.into_iter().find(|field| field.name() == name)?;
    let locked = access.is_locked(name);
    match rest {
        None => Some((field, locked)),
        Some(rest) => {
            let (found, item_locked) = field.items()?.field(name, rest, access)?;
            Some((found, locked || item_locked))
        }
    }
}

/// The forms that a list's items fill, whatever their types.
pub(super) trait ItemForm: Send + Sync {
    /// The kinds of item, each with the form it fills.
    fn kinds(&self) -> Vec<ItemKind<'_>>;

    /// The kind of `item`, by its type for a builder's. None for an item that no form fills.
    fn kind_of(&self, item: &Map<String, Value>) -> Option<ItemKind<'_>>;

    /// The key of an item that holds the values its form fills, `data` for a builder's blocks, or
    /// none when the item is its values.
    fn values_key(&self) -> Option<&'static str>;

    /// Resolves `item`, the item at `path`, as its form resolves a page's input for a user with
    /// `access` to it, validates what it writes with its fields' rules, and returns it. Its errors
    /// are added to `errors` under `path`. `None` when the item isn't one that a form fills, such as
    /// a block of no known type.
    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>>;

    /// `item` as the edit and View pages show it.
    fn format(&self, item: Value) -> laravel::Result<Value>;

    /// Adds to `errors`, under `field`, the list that holds `items`, what its kinds refuse of them,
    /// such as a builder's blocks of a type past the most that the type takes.
    fn check_list(&self, items: &[Value], field: &Field, errors: &mut InvalidInput) {
        let _ = (items, field, errors);
    }
}

/// The items of a repeater, which all fill its form.
struct ItemsOf<I>(Arc<Form<I>>);

impl<I: 'static> ItemForm for ItemsOf<I> {
    fn kinds(&self) -> Vec<ItemKind<'_>> {
        vec![ItemKind {
            block: None,
            form: self.0.as_ref(),
        }]
    }

    fn kind_of(&self, _item: &Map<String, Value>) -> Option<ItemKind<'_>> {
        self.kinds().pop()
    }

    fn values_key(&self) -> Option<&'static str> {
        None
    }

    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>> {
        Box::pin(async move { Ok(Some(self.0.validate_item(operation, item, path, access, errors).await?)) })
    }

    fn format(&self, item: Value) -> laravel::Result<Value> {
        self.0.format_states(item)
    }
}

/// A form of any model's type, which an item fills.
pub(crate) trait AnyForm: Send + Sync {
    /// Every field of the form, in order.
    fn fields(&self) -> Vec<&Field>;

    /// What `user` may do with the form's fields.
    fn access<'a>(&'a self, user: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, FieldAccess>;

    /// The form as a user with `access` to it sees it.
    fn schema_for(&self, access: &FieldAccess) -> schema::Form;

    /// Resolves and validates `item`, the values at `path`, as [`ItemForm::validate`] does.
    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Map<String, Value>>;

    /// `values` as the edit and View pages show them.
    fn format(&self, values: Value) -> laravel::Result<Value>;
}

impl<I: 'static> AnyForm for Form<I> {
    fn fields(&self) -> Vec<&Field> {
        Form::fields(self).collect()
    }

    fn access<'a>(&'a self, user: &'a (dyn Any + Send + Sync)) -> BoxFuture<'a, FieldAccess> {
        Box::pin(self.access_of(user))
    }

    fn schema_for(&self, access: &FieldAccess) -> schema::Form {
        self.to_schema_for(access)
    }

    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Map<String, Value>> {
        Box::pin(self.validate_item(operation, item, path, access, errors))
    }

    fn format(&self, values: Value) -> laravel::Result<Value> {
        self.format_states(values)
    }
}

impl<M: 'static> Form<M> {
    /// Resolves `item`, the values at `path`, as the form resolves a page's input for a user with
    /// `access` to it, validates what it writes with its fields' rules and its lists' items with
    /// theirs, and returns it, with its errors added to `errors` under `path`.
    async fn validate_item(
        &self,
        operation: Operation,
        item: Map<String, Value>,
        path: &str,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<Map<String, Value>> {
        let mut item_errors = InvalidInput::new();
        let item = match self.resolve(operation, item, None, access, &[]) {
            Ok((states, mut item)) => {
                if let Err(invalid) = item_rules(self, operation, &states).validate(&item).await {
                    match invalid {
                        ValidationError::Invalid(invalid) => item_errors = invalid,
                        ValidationError::Failed(error) => return Err(error),
                    }
                }
                self.resolve_items(operation, &mut item, access, &mut item_errors)
                    .await?;
                item
            }
            Err(error) => {
                item_errors = error.downcast_ref::<InvalidInput>().cloned().ok_or(error)?;
                Map::new()
            }
        };
        for (key, messages) in item_errors.errors() {
            for message in messages {
                errors.add(format!("{path}.{key}"), message);
            }
        }
        Ok(item)
    }

    /// Fails with a `413` when the input of one of the form's lists of items holds more items than
    /// it processes.
    pub(crate) fn check_items_for_processing(&self, input: &Map<String, Value>) -> laravel::Result<()> {
        for field in self.fields() {
            if let Some(items) = field.items() {
                items.check_count(field.name(), input.get(field.name()))?;
            }
        }
        Ok(())
    }

    /// Resolves and validates the items of each list of items that `input`, a resolved input, writes,
    /// in place, for a user with `access` to the form, and adds their errors to `errors` (see
    /// [`Repeater`]).
    pub(crate) async fn resolve_items(
        &self,
        operation: Operation,
        input: &mut Map<String, Value>,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        for field in self.fields() {
            if let (Some(items), Some(value)) = (field.items(), input.get_mut(field.name())) {
                items.resolve(field, operation, value, access, errors).await?;
            }
        }
        Ok(())
    }
}

/// The rules of an item's fields over their `states`. `Repeater::schema` rejects a `unique` field,
/// whose rule only a model's column has.
fn item_rules<I: 'static>(form: &Form<I>, operation: Operation, states: &FieldStates) -> Rules {
    form.extend_rules(Rules::new(), operation, states, |name| -> Rule {
        unreachable!("the item field `{name}` can't be unique")
    })
}

/// `value`, the record's value of `field`, with its items as the edit and View pages show them, when
/// it is a list of items.
pub(crate) fn format_items(field: &Field, value: Value) -> laravel::Result<Value> {
    match field.items() {
        Some(items) => items.format(field.name(), value),
        None => Ok(value),
    }
}

/// Every field of the items of the lists among `fields`, those of the lists in the items included,
/// with its path in the form, as `speakers.headshot` or `sections.story.post_id`.
pub(crate) fn item_form_fields<'a>(fields: impl IntoIterator<Item = &'a Field>) -> Vec<(String, &'a Field)> {
    let mut found = Vec::new();
    for field in fields {
        let Some(items) = field.items() else {
            continue;
        };
        for kind in items.kinds() {
            let path = match kind.block {
                Some(block) => format!("{}.{block}.", field.name()),
                None => format!("{}.", field.name()),
            };
            let fields = kind.form.fields();
            found.extend(fields.iter().map(|item| (format!("{path}{}", item.name()), *item)));
            found.extend(
                item_form_fields(fields)
                    .into_iter()
                    .map(|(nested, item)| (format!("{path}{nested}"), item)),
            );
        }
    }
    found
}

/// A field of an item of one of a form's lists, in an input or a record: the field, its path in the
/// form, as `speakers.photo` or `sections.sponsor.logo`, the path of the item's values, as
/// `speakers.1` or `sections.2.data`, and those values.
pub(crate) struct ItemField<'a> {
    pub(crate) field: &'a Field,
    pub(crate) path: String,
    pub(crate) item: String,
    pub(crate) values: &'a Map<String, Value>,
}

/// The fields of the items of each list among `fields` that `values` holds, item by item, those of
/// the lists in the items included.
pub(crate) fn item_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
) -> Vec<ItemField<'a>> {
    let mut found = Vec::new();
    collect_item_fields(fields, values, "", "", &mut found);
    found
}

fn collect_item_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    path: &str,
    item: &str,
    found: &mut Vec<ItemField<'a>>,
) {
    for field in fields {
        let (Some(items), Some(Value::Array(list))) = (field.items(), values.get(field.name())) else {
            continue;
        };
        let list_path = format!("{path}{}", field.name());
        for (index, value) in list.iter().enumerate() {
            let Some((kind, item_values)) = items.kind_of(value) else {
                continue;
            };
            let kind_path = match kind.block {
                Some(block) => format!("{list_path}.{block}."),
                None => format!("{list_path}."),
            };
            let item_path = items.item_path(&format!("{item}{}", field.name()), index);
            for item_field in kind.form.fields() {
                found.push(ItemField {
                    field: item_field,
                    path: format!("{kind_path}{}", item_field.name()),
                    item: item_path.clone(),
                    values: item_values,
                });
            }
            collect_item_fields(
                kind.form.fields(),
                item_values,
                &kind_path,
                &format!("{item_path}."),
                found,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::InputField;
    use crate::action::input::decode_input;
    use crate::form::{FileUpload, FormComponent, Select, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;

    /// Runs a future that never waits, as validation without database rules doesn't.
    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = pin!(future);
        match future.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(output) => output,
            Poll::Pending => panic!("the future waited"),
        }
    }

    /// A team member, as `#[derive(halogen::Input)]` would make it an item.
    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Member {
        name: String,
        role: String,
        #[serde(default)]
        email: Option<String>,
        #[serde(default)]
        lead: bool,
        #[serde(default)]
        photo: Option<String>,
    }

    impl Member {
        const NAME: InputField<Self, String> = InputField::new("name");
        const ROLE: InputField<Self, String> = InputField::new("role");
        const EMAIL: InputField<Self, Option<String>> = InputField::new("email");
        const LEAD: InputField<Self, bool> = InputField::new("lead");
        const PHOTO: InputField<Self, Option<String>> = InputField::new("photo");
    }

    impl Input for Member {
        fn decode(values: Map<String, Value>) -> laravel::Result<Self> {
            decode_input(values, &[])
        }
    }

    impl FormValue for Member {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

    /// `Post::members`, a JSON list of members.
    struct Members;

    impl ModelColumn<Post> for Members {
        type Value = Json<Vec<Member>>;

        fn name(&self) -> &'static str {
            "members"
        }
    }

    fn members() -> Repeater<Post, Member> {
        Repeater::new(Members).schema(|item| {
            item.columns(2).components((
                TextInput::new(Member::NAME).required().max_length(5),
                Select::new(Member::ROLE).options([("member", "Member"), ("owner", "Owner")]),
                TextInput::new(Member::EMAIL)
                    .email()
                    .required_when(field(Member::ROLE).eq("owner")),
            ))
        })
    }

    fn input(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            _ => unreachable!(),
        }
    }

    fn validate(form: &Form<Post>, value: Value) -> laravel::Result<Map<String, Value>> {
        ready(form.validate(Operation::Create, input(value), None, |_| -> Rule {
            unreachable!("no field is unique")
        }))
    }

    fn errors(result: laravel::Result<Map<String, Value>>) -> Vec<(String, Vec<String>)> {
        let error = result.expect_err("the input is invalid");
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        invalid.errors().clone().into_iter().collect()
    }

    fn member(name: &str) -> Value {
        json!({ "name": name, "role": "member" })
    }

    struct Editor {
        admin: bool,
    }

    fn is_admin(editor: &Editor) -> bool {
        editor.admin
    }

    #[test]
    fn the_item_form_and_the_list_options_reach_the_schema() {
        let repeater = members()
            .min_items(1)
            .max_items(3)
            .item_label(Member::NAME)
            .add_action_label("Add member")
            .without_reordering()
            .cloneable()
            .collapsed();
        let schema = serde_json::to_value(FormComponent::<Post>::to_schema(&repeater)).unwrap();
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Repeater"), &json!("members"), &json!([]))
        );
        assert_eq!(schema["columns"], json!({ "sm": 2 }));
        assert_eq!(
            (&schema["minItems"], &schema["maxItems"], &schema["itemLabel"]),
            (&json!(1), &json!(3), &json!("name"))
        );
        assert_eq!(schema["addActionLabel"], json!("Add member"));
        assert_eq!(
            (
                &schema["reorderable"],
                &schema["cloneable"],
                &schema["collapsible"],
                &schema["collapsed"]
            ),
            (&json!(false), &json!(true), &json!(true), &json!(true))
        );
        assert!(schema.get("addable").is_none() && schema.get("deletable").is_none());
        let children = schema["children"].as_array().unwrap();
        assert_eq!(children.len(), 3);
        assert_eq!(
            (&children[0]["name"], &children[0]["required"]),
            (&json!("name"), &json!(true))
        );
        assert_eq!(
            children[2]["requiredWhen"],
            json!({ "op": "eq", "field": "role", "value": "owner" })
        );
    }

    #[test]
    fn each_item_is_validated_with_its_own_values_and_reported_under_its_path() {
        let form = Form::<Post>::new().components((members(),));
        let result = validate(
            &form,
            json!({ "members": [member("Ann"), { "name": "", "role": "owner" }, member("Bartholomew")] }),
        );
        assert_eq!(
            errors(result),
            [
                (
                    "members.1.name".to_owned(),
                    vec!["The name field is required.".to_owned()]
                ),
                (
                    "members.1.email".to_owned(),
                    vec!["The email field is required.".to_owned()]
                ),
                (
                    "members.2.name".to_owned(),
                    vec!["The name field must not be greater than 5 characters.".to_owned()]
                ),
            ]
        );
    }

    #[test]
    fn an_item_keeps_only_the_values_of_its_fields() {
        let form = Form::<Post>::new().components((members(),));
        let written = validate(
            &form,
            json!({ "members": [{ "name": "Ann", "role": "owner", "email": "ann@example.com", "admin": true }] }),
        )
        .unwrap();
        assert_eq!(
            Value::Object(written),
            json!({ "members": [{ "name": "Ann", "role": "owner", "email": "ann@example.com" }] })
        );
    }

    #[test]
    fn the_list_is_validated_as_a_whole_too() {
        let form = Form::<Post>::new().components((members().required().min_items(2),));
        assert_eq!(
            errors(validate(&form, json!({ "members": [member("Ann"), "Bob"] }))),
            [(
                "members.1".to_owned(),
                vec!["Item 2 of the members field is invalid.".to_owned()]
            )]
        );
        assert_eq!(
            errors(validate(&form, json!({ "members": [member("Ann")] })))[0].0,
            "members"
        );
        assert_eq!(errors(validate(&form, json!({ "members": "Ann" })))[0].0, "members");
    }

    #[test]
    fn more_items_than_the_field_processes_are_a_413_before_any_is_read() {
        let form = Form::<Post>::new().components((members(),));
        let items = |count: usize| json!({ "members": vec![json!("not an item"); count] });
        let error = validate(&form, items(MAX_ITEMS_FOR_PROCESSING + 1)).unwrap_err();
        assert_eq!(error.status().as_u16(), 413);
        assert_eq!(
            errors(validate(&form, items(MAX_ITEMS_FOR_PROCESSING))).len(),
            MAX_ITEMS_FOR_PROCESSING
        );

        let form = Form::<Post>::new().components((members().max_items_for_processing(2),));
        assert_eq!(validate(&form, items(3)).unwrap_err().status().as_u16(), 413);
        let error = form.format_states(json!({ "members": [member("A"), member("B"), member("C")] }));
        assert_eq!(
            error.unwrap_err().status().as_u16(),
            413,
            "nor does the edit page load them"
        );

        let form = Form::<Post>::new().components((members().without_max_items_for_processing(),));
        assert!(validate(&form, json!({ "members": vec![member("Ann"); 600] })).is_ok());
    }

    #[test]
    fn items_decode_into_the_column_type() {
        let decoded = <Json<Vec<Member>> as FormValue>::decode(json!([member("Ann")])).unwrap();
        assert_eq!(
            decoded.0,
            [Member {
                name: "Ann".into(),
                role: "member".into(),
                email: None,
                lead: false,
                photo: None,
            }]
        );
        assert!(<Json<Vec<Member>> as FormValue>::decode(json!([{ "name": "Ann" }])).is_none());
    }

    #[test]
    fn a_distinct_field_reports_each_value_that_an_earlier_item_holds() {
        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                TextInput::new(Member::NAME).distinct(),
                Select::new(Member::ROLE).options([("member", "Member"), ("owner", "Owner")]),
                Toggle::new(Member::LEAD).distinct(),
            ))
        }),));
        let members = json!({ "members": [
            { "name": "Ann", "role": "owner", "lead": true },
            { "name": "", "role": "owner", "lead": false },
            { "name": "Ann", "role": "member", "lead": false },
            { "name": "", "role": "member", "lead": true },
        ] });
        assert_eq!(
            errors(validate(&form, members)),
            [
                (
                    "members.2.name".to_owned(),
                    vec!["The name field has a duplicate value.".to_owned()]
                ),
                (
                    "members.3.lead".to_owned(),
                    vec!["The lead field has a duplicate value.".to_owned()]
                ),
            ],
            "blank names and `false` repeat freely, and the role isn't distinct"
        );
    }

    #[test]
    fn an_item_field_with_a_policy_locks_a_json_list_for_the_users_it_denies() {
        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                TextInput::new(Member::NAME),
                TextInput::new(Member::EMAIL).visible_to(is_admin),
            ))
        }),));
        let admin = ready(form.access(&Editor { admin: true })).unwrap();
        assert!(!admin.is_locked("members"));
        let editor = ready(form.access(&Editor { admin: false })).unwrap();
        assert!(editor.is_read_only("members") && editor.items("members").is_hidden("email"));

        let schema = serde_json::to_value(form.to_schema_for(&editor)).unwrap();
        let children = schema["components"][0]["children"].as_array().unwrap();
        assert_eq!(children.len(), 1, "the email is left out of the items");
        assert_eq!(schema["components"][0]["readOnly"], json!(true));

        let mut record = input(json!({ "members": [{ "name": "Ann", "email": "ann@example.com" }] }));
        editor.hide_in(&mut record);
        assert_eq!(Value::Object(record), json!({ "members": [{ "name": "Ann" }] }));
    }

    #[test]
    fn an_item_field_is_found_by_its_path_with_whether_it_is_locked() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Repeater::new(Members).schema(|item| {
                item.components((
                    TextInput::new(Member::NAME),
                    FileUpload::new(Member::PHOTO).image().editable_by(is_admin),
                ))
            }),
        ));
        let fields: Vec<&Field> = form.fields().collect();
        let admin = ready(form.access(&Editor { admin: true })).unwrap();
        let (photo, locked) = located(fields.iter().copied(), &admin, "members.photo").unwrap();
        assert!(photo.upload().is_some() && !locked);
        let editor = ready(form.access(&Editor { admin: false })).unwrap();
        assert!(located(fields.iter().copied(), &editor, "members.photo").unwrap().1);
        assert!(!located(fields.iter().copied(), &admin, "title").unwrap().1);
        for missing in ["members.missing", "title.name", "members", "gallery.photo"] {
            assert!(
                located(fields.iter().copied(), &admin, missing).is_none_or(|(field, _)| field.items().is_some()),
                "{missing}"
            );
        }

        let values = input(json!({ "members": [member("Ann"), { "name": "Bo", "photo": "a.png" }] }));
        let found: Vec<(String, String)> = item_fields(fields.iter().copied(), &values)
            .into_iter()
            .map(|item| (item.path, item.item))
            .collect();
        assert_eq!(
            found,
            [
                ("members.name".to_owned(), "members.0".to_owned()),
                ("members.photo".to_owned(), "members.0".to_owned()),
                ("members.name".to_owned(), "members.1".to_owned()),
                ("members.photo".to_owned(), "members.1".to_owned()),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "the `name` field of the `members` repeater's items can't be `unique`")]
    fn an_item_field_can_not_be_unique() {
        let _ = Repeater::<Post, Member>::new(Members)
            .schema(|item| item.components((TextInput::new(Member::NAME).unique(),)));
    }

    #[test]
    #[should_panic(expected = "the `members` repeater's items can't show the form action `copy`")]
    fn an_item_shows_no_form_action() {
        let _ = Repeater::<Post, Member>::new(Members).schema(|item| {
            item.components((TextInput::new(Member::NAME)
                .suffix_client_action(crate::action::ClientAction::copy("Copy", Member::NAME)),))
        });
    }
}
