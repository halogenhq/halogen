// One file, since each part walks the same items.

use std::any::Any;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::db::Json;
use laravel::validation::{InvalidInput, Rule, Rules, ValidationError};
use schemars::Schema;
use serde_json::{Map, Value, json};

use super::date_range_picker::Moment;
use super::repeater_relationship::{HasMany, Relation, entries, entries_mut};
use crate::action::form_action::FormActionEntry;
use crate::action::{ClientAction, Input};
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::ComponentAbility;
use crate::form::expr::FieldStates;
use crate::form::json_schema::{array_of, schema};
use crate::form::with_attribute;
use crate::form::{
    Field, FieldAccess, Form, FormComponent, FormSpec, FormValue, OUTER, Operation, Responsive, RuleKind, field,
    fields_of_page,
};
use crate::form::{html_entry_problem, save_buttons_problem};
use crate::i18n::Label;
use crate::model_column::ModelColumn;
use crate::panel::AbilityList;
use crate::resource::{BoxFuture, RecordOptions, starting_values};
use crate::schema::{self, Alignment, FormTransform};
use crate::table::option_text;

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
/// rules of its form's fields, whose expressions read the item's own values, and reports an item's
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
/// their own, whose fields upload files as any item's do, and which may repeat their own related
/// records in turn.
///
/// The items show as cards, one under another or in a [`grid`](Self::grid), as the rows of a
/// [`table`](Self::table), or as their one field each with [`simple`](Self::simple). The user drags
/// an item by its handle to move it, moves it from the keyboard, as screen readers hear, or presses
/// the buttons that move it up and down. A form without a value, such as a create page's, starts with
/// [`default_items`](Self::default_items), and at least [`min_items`](Self::min_items).
pub struct Repeater<M, I> {
    pub(super) spec: RepeaterSpec,
    model: PhantomData<fn() -> (M, I)>,
}

pub(super) struct RepeaterSpec {
    pub(super) field: Field,
    form: Arc<FormSpec>,
    max_items_for_processing: usize,
    min_items: Option<u32>,
    default_items: Option<u32>,
    max_items: Option<u32>,
    item_label: Option<&'static str>,
    item_numbers: bool,
    add_action_label: Option<Label>,
    add_between: bool,
    without_adding: bool,
    without_deleting: bool,
    pub(super) without_reordering: bool,
    without_reordering_buttons: bool,
    requires_delete_confirmation: bool,
    cloneable: bool,
    collapsible: bool,
    collapsed: bool,
    compact: bool,
    grid: Option<Responsive<u8>>,
    table: Vec<TableColumn>,
    simple: bool,
    extra_item_actions: Vec<FormActionEntry>,
    pub(super) relation: Option<Relation>,
    pub(super) links: Option<LinkedKey>,
}

// The select that heads each item of a repeater over join rows, which `schema` puts before the join row's fields.
pub(super) struct LinkedKey {
    pub(super) select: fn(&'static str, Option<Label>) -> Box<dyn crate::form::FormComponentSpec>,
    pub(super) key: &'static str,
    pub(super) title: &'static str,
    pub(super) label: Option<Label>,
    // Whether the host's `schema` laid the items out, after which their select keeps its label.
    pub(super) laid_out: bool,
}

impl<M, I> std::fmt::Debug for Repeater<M, I> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Repeater")
            .field("max_items_for_processing", &self.spec.max_items_for_processing)
            .field("min_items", &self.spec.min_items)
            .field("default_items", &self.spec.default_items)
            .field("max_items", &self.spec.max_items)
            .field("item_label", &self.spec.item_label)
            .field("item_numbers", &self.spec.item_numbers)
            .field("add_action_label", &self.spec.add_action_label)
            .field("add_between", &self.spec.add_between)
            .field("without_adding", &self.spec.without_adding)
            .field("without_deleting", &self.spec.without_deleting)
            .field("without_reordering", &self.spec.without_reordering)
            .field("without_reordering_buttons", &self.spec.without_reordering_buttons)
            .field("requires_delete_confirmation", &self.spec.requires_delete_confirmation)
            .field("cloneable", &self.spec.cloneable)
            .field("collapsible", &self.spec.collapsible)
            .field("collapsed", &self.spec.collapsed)
            .field("compact", &self.spec.compact)
            .field("simple", &self.spec.simple)
            .finish_non_exhaustive()
    }
}

impl<M, I: Input + FormValue<Input = I>> Repeater<M, I> {
    /// Repeats the item form of [`schema`](Self::schema) for each item of `column`, a `Json<Vec<I>>`
    /// column. It starts without any item.
    #[track_caller]
    pub fn new<C>(column: C) -> Self
    where
        C: ModelColumn<M>,
        C::Value: ItemList<Item = I>,
    {
        Self::with_field(Field::of(&column, <C::Value as ItemList>::NULLABLE))
    }
}

impl<M, I: 'static> Repeater<M, I> {
    #[track_caller]
    pub(super) fn list(name: &'static str, nullable: bool) -> Self {
        Self::with_field(Field::new(name, nullable))
    }

    fn with_field(mut field: Field) -> Self {
        field.set_default(Value::Array(Vec::new()));
        field.rules_mut().add_custom(Rule::list());
        let mut repeater = Self {
            spec: RepeaterSpec {
                field,
                form: Arc::new(Form::<I>::new().columns(1).into()),
                max_items_for_processing: MAX_ITEMS_FOR_PROCESSING,
                min_items: None,
                default_items: None,
                max_items: None,
                item_label: None,
                item_numbers: false,
                add_action_label: None,
                add_between: false,
                without_adding: false,
                without_deleting: false,
                without_reordering: false,
                without_reordering_buttons: false,
                requires_delete_confirmation: false,
                cloneable: false,
                collapsible: false,
                collapsed: false,
                compact: false,
                grid: None,
                table: Vec::new(),
                simple: false,
                extra_item_actions: Vec::new(),
                relation: None,
                links: None,
            },
            model: PhantomData,
        };
        repeater.spec.settle_items();
        repeater
    }

    /// Sets the form that each item fills: `build` receives an empty form of one column, as in
    /// `schema(|item: Form<Member>| item.columns(2).components((..)))`.
    ///
    /// # Panics
    ///
    /// When a field of the item form is `unique`, which only a model's column can be, or shows a
    /// form action, which runs on a form's own state, when an entry of the form renders
    /// [`html`](crate::entries::TextEntry::html) or [`markdown`](crate::entries::TextEntry::markdown),
    /// since an item shows its text as it is stored, when it is a select with a table to choose
    /// from, which only a form's own fields can be, or a has-many repeater in the items of a repeater that isn't
    /// one itself, when a step of its wizard has an
    /// [`after_validation`](crate::form::Step::after_validation), which only a form's own wizard
    /// runs, or when its expressions read one another in a cycle, so that the panel fails to boot.
    /// Also when the repeater's [`table`](Self::table) has another number of columns than the form
    /// has components, or one of its [`extra_item_actions`](Self::extra_item_actions) names a field
    /// that the form doesn't hold.
    #[track_caller]
    pub fn schema(mut self, build: impl FnOnce(Form<I>) -> Form<I>) -> Self {
        let mut form = FormSpec::from(build(Form::new().columns(1)));
        if let Some(links) = &mut self.spec.links {
            form.components
                .insert(0, (links.select)(links.title, links.label.clone()));
            links.laid_out = true;
        }
        let items = format!("`{}` repeater's items", self.spec.field.name());
        let are = match self.spec.relation {
            Some(_) => ItemsAre::Records,
            None => ItemsAre::Values,
        };
        check_item_form(&form, &items, are);
        self.spec.form = Arc::new(form);
        self.spec.check_table();
        self.spec.check_item_actions();
        self.spec.settle_items();
        self
    }

    /// Makes each item the one field `field`, which shows alone, without a card or a heading, as a
    /// list of links or of email addresses reads best: `simple(TextInput::new(Link::url).url())`.
    /// The items stay objects of `I`, as `[{ "url": .. }]`, so that the column keeps its type. A list
    /// of plain text is a [`TagsInput`](crate::form::TagsInput)'s.
    ///
    /// # Panics
    ///
    /// As [`schema`](Self::schema) does.
    #[track_caller]
    pub fn simple(mut self, field: impl FormComponent<I> + 'static) -> Self
    where
        I: 'static,
    {
        self.spec.simple = true;
        self.schema(|item| item.components((field,)))
    }

    /// Shows the items as the rows of a table, whose `columns` head the item form's components in
    /// the same order, as in `table([TableColumn::new("Title"), TableColumn::new("Starts")])`. Each
    /// field's own label then goes to screen readers alone.
    ///
    /// # Panics
    ///
    /// When the item form has another number of components than `columns`, so that the panel fails
    /// to boot.
    #[track_caller]
    pub fn table(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.spec.table = columns.into_iter().collect();
        self.spec.check_table();
        self
    }

    /// Fits the items into less room: a table's tighter cells, or tighter cards.
    pub fn compact(mut self) -> Self {
        self.spec.compact = true;
        self
    }

    /// Lays the cards of the items out in `columns`, as in `grid(2)`, rather than one under another.
    pub fn grid(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.grid = Some(columns.into().into_responsive());
        self
    }

    /// Requires at least `count` items, with the `min_items` rule. A form without a value starts
    /// with `count` items.
    ///
    /// # Panics
    ///
    /// When `count` is more than [`max_items`](Self::max_items), so that the panel fails to boot.
    #[track_caller]
    pub fn min_items(mut self, count: u32) -> Self {
        self.spec.min_items = Some(count);
        self.spec.check_counts();
        self.spec.settle_items();
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MinItems,
            Rule::min_items(count as usize),
            "minItems",
            count.into(),
        );
        self
    }

    /// Starts a form without a value, such as a create page's or an action's modal, with `count`
    /// items of the item form's defaults, or [`min_items`](Self::min_items) when that is more. An
    /// edit page shows the record's items, however few.
    ///
    /// # Panics
    ///
    /// When `count` is more than [`max_items`](Self::max_items), so that the panel fails to boot.
    #[track_caller]
    pub fn default_items(mut self, count: u32) -> Self {
        self.spec.default_items = Some(count);
        self.spec.check_counts();
        self.spec.settle_items();
        self
    }

    /// Allows at most `count` items, with the `max_items` rule. The renderer stops offering to add
    /// one once there are `count`.
    ///
    /// # Panics
    ///
    /// When `count` is fewer than [`min_items`](Self::min_items) or
    /// [`default_items`](Self::default_items), so that the panel fails to boot.
    #[track_caller]
    pub fn max_items(mut self, count: u32) -> Self {
        self.spec.max_items = Some(count);
        self.spec.check_counts();
        self.spec.settle_items();
        self.spec.field.rules_mut().add_with_keyword(
            RuleKind::MaxItems,
            Rule::max_items(count as usize),
            "maxItems",
            count.into(),
        );
        self
    }

    /// Sets how many items the field processes, rather than [`MAX_ITEMS_FOR_PROCESSING`].
    pub fn max_items_for_processing(mut self, items: usize) -> Self {
        self.spec.max_items_for_processing = items;
        self.spec.settle_items();
        self
    }

    /// Labels each item with its value of `column`'s field, as in `item_label(Member::name)`.
    pub fn item_label<C: ModelColumn<I>>(mut self, column: C) -> Self {
        self.spec.item_label = Some(column.name());
        self
    }

    /// Starts each item's heading with its position in the list, as in "2. Ada Lovelace".
    pub fn item_numbers(mut self) -> Self {
        self.spec.item_numbers = true;
        self
    }

    /// Labels the button that adds an item with `label`, rather than "Add to" and the field's label.
    pub fn add_action_label(mut self, label: impl Into<Label>) -> Self {
        self.spec.add_action_label = Some(label.into());
        self
    }

    /// Offers a button between each two items that adds one there, rather than at the end alone.
    pub fn add_between(mut self) -> Self {
        self.spec.add_between = true;
        self
    }

    /// Keeps the user from adding items. `max_items` still validates what a save submits.
    pub fn without_adding(mut self) -> Self {
        self.spec.without_adding = true;
        self
    }

    /// Keeps the user from deleting items. `min_items` still validates what a save submits, and a
    /// has-many repeater keeps the related records that a save leaves out.
    pub fn without_deleting(mut self) -> Self {
        self.spec.without_deleting = true;
        self.spec.settle_items();
        self
    }

    /// Keeps the user from moving items, which they can by default: by dragging an item's handle,
    /// from the keyboard, with Space on the handle, the arrow keys and Space again, or with the
    /// buttons that move it up and down.
    pub fn without_reordering(mut self) -> Self {
        self.spec.without_reordering = true;
        self
    }

    /// Leaves out the buttons that move each item up and down, so that its handle alone moves it.
    pub fn without_reordering_buttons(mut self) -> Self {
        self.spec.without_reordering_buttons = true;
        self
    }

    /// Asks the user to confirm before an item is deleted, as for items that take long to fill in.
    pub fn requires_delete_confirmation(mut self) -> Self {
        self.spec.requires_delete_confirmation = true;
        self
    }

    /// Adds `actions` to each item, beside its own buttons, which the browser runs on the item's
    /// values, as in `extra_item_actions([ClientAction::copy("Copy email", Invitee::email)])`.
    ///
    /// # Panics
    ///
    /// When an action names a field that the item form doesn't hold, so that the panel fails to
    /// boot.
    #[track_caller]
    pub fn extra_item_actions(mut self, actions: impl IntoIterator<Item = ClientAction<I>>) -> Self {
        self.spec
            .extra_item_actions
            .extend(actions.into_iter().map(|action| FormActionEntry::client(&action)));
        self.spec.check_item_actions();
        self
    }

    /// Lets the user add a copy of an item after it.
    pub fn cloneable(mut self) -> Self {
        self.spec.cloneable = true;
        self
    }

    /// Lets the user collapse each item. Items start expanded.
    pub fn collapsible(mut self) -> Self {
        self.spec.collapsible = true;
        self
    }

    /// Makes the items collapsible and starts them collapsed. An item expands when one of its
    /// fields has an error.
    pub fn collapsed(mut self) -> Self {
        self.spec.collapsible = true;
        self.spec.collapsed = true;
        self
    }
}

impl RepeaterSpec {
    pub(super) fn settle_items(&mut self) {
        let has_many = self.relation.clone().map(|relation| HasMany {
            is_deletable: !self.without_deleting,
            max_items_for_processing: Some(self.max_items_for_processing),
            ..HasMany::of(relation, &self.form)
        });
        self.field.set_items(Items {
            form: Arc::new(ItemsOf(self.form.clone())),
            max_items_for_processing: Some(self.max_items_for_processing),
            has_many,
            links: self.links.as_ref().map(|links| links.key),
            counts: Some(Counts {
                start: self.starting_items() as usize,
                max: self.max_items.map(|max| max as usize),
            }),
        });
    }

    fn starting_items(&self) -> u32 {
        self.min_items.max(self.default_items).unwrap_or(0)
    }

    #[track_caller]
    fn check_table(&self) {
        let components = self.form.to_schema().components.len();
        if !self.table.is_empty() && components > 0 && components != self.table.len() {
            panic!(
                "the `{}` repeater's table has {} columns for the {components} components of its items",
                self.field.name(),
                self.table.len(),
            );
        }
    }

    #[track_caller]
    fn check_item_actions(&self) {
        let fields: Vec<&str> = self.form.fields().map(Field::name).collect();
        if fields.is_empty() {
            return;
        }
        for action in &self.extra_item_actions {
            let schema = action.to_schema();
            let named: Vec<&str> = match &schema.transform {
                Some(FormTransform::Set { field, from, .. }) => vec![field.as_str(), from.as_str()],
                Some(FormTransform::Copy { field }) => vec![field.as_str()],
                None => Vec::new(),
            }
            .into_iter()
            .filter(|name| !fields.contains(name))
            .collect();
            if let Some(name) = named.first() {
                panic!(
                    "the `{}` repeater's item action `{}` names the field `{name}`, which its items don't hold",
                    self.field.name(),
                    action.name(),
                );
            }
        }
    }

    #[track_caller]
    fn check_counts(&self) {
        let Some(max) = self.max_items else {
            return;
        };
        let start = self.starting_items();
        if start > max {
            panic!(
                "the `{}` repeater starts with {start} items, but holds at most {max}",
                self.field.name()
            );
        }
    }

    fn to_builtin(&self) -> schema::Repeater {
        let form = self.form.to_schema();
        schema::Repeater {
            field: self.field.base(),
            columns: form.columns,
            min_items: self.min_items,
            default_items: self.default_items,
            max_items: self.max_items,
            item_label: self.item_label.map(Into::into),
            item_numbers: self.item_numbers,
            add_action_label: self.add_action_label.as_ref().map(Label::text),
            add_between: self.add_between,
            without_adding: self.without_adding,
            without_deleting: self.without_deleting,
            without_reordering: self.without_reordering,
            without_reordering_buttons: self.without_reordering_buttons,
            requires_delete_confirmation: self.requires_delete_confirmation,
            cloneable: self.cloneable,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            compact: self.compact,
            grid: self.grid,
            table: self.table.iter().map(TableColumn::to_schema).collect(),
            simple: self.simple,
            extra_item_actions: self.extra_item_actions.iter().map(FormActionEntry::to_schema).collect(),
            children: form.components,
        }
    }
}

/// A column of a [`Repeater`]'s [`table`](Repeater::table), which heads the cells of the item form's
/// component in the same place.
#[derive(Debug, Clone)]
pub struct TableColumn {
    label: Label,
    builtin: schema::RepeaterColumn,
}

impl TableColumn {
    /// A column headed `label`.
    pub fn new(label: impl Into<Label>) -> Self {
        Self {
            label: label.into(),
            builtin: schema::RepeaterColumn::default(),
        }
    }

    /// Hides the header from sight, which screen readers still read out.
    pub fn hidden_header_label(mut self) -> Self {
        self.builtin.hidden_header_label = true;
        self
    }

    /// Marks the header as required, as a required field's label is.
    pub fn mark_as_required(mut self) -> Self {
        self.builtin.required = true;
        self
    }

    /// Wraps a long header onto more lines.
    pub fn wrap_header(mut self) -> Self {
        self.builtin.wrap_header = true;
        self
    }

    /// Aligns the header and its cells, as in `Alignment::End` for numbers.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.builtin.alignment = Some(alignment);
        self
    }

    /// Sets the column's width, as a CSS length such as `"12rem"`.
    pub fn width(mut self, width: impl Into<String>) -> Self {
        self.builtin.width = Some(width.into());
        self
    }

    fn to_schema(&self) -> schema::RepeaterColumn {
        schema::RepeaterColumn {
            label: self.label.text(),
            ..self.builtin.clone()
        }
    }
}

field!(Repeater<I>, RepeaterSpec);

fn is_has_many(field: &Field) -> bool {
    field.items().is_some_and(|items| items.has_many.is_some())
}

impl HasMany {
    // The records of `relation`, whose fields `form` holds.
    fn of(relation: Relation, form: &FormSpec) -> Self {
        let columns = || form.fields().filter(|field| !is_has_many(field));
        Self {
            relation,
            is_one: false,
            fields: columns().map(Field::name).collect(),
            shown: columns()
                .filter(|field| !field.is_password())
                .map(Field::name)
                .chain(form.entry_names())
                .collect(),
            is_deletable: false,
            max_items_for_processing: None,
            nested: form
                .fields()
                .filter_map(|field| Some((field.name(), field.items()?.has_many()?.clone())))
                .collect(),
        }
    }
}

/// What the items of a form's field are, which says what their form can hold.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ItemsAre {
    /// Values in a JSON column.
    Values,
    /// The related records of a has-many repeater.
    Records,
    /// The one related record of a layout.
    Record,
}

// Only a form's own fields can have a table to choose from, form actions or an `after_validation`, which
// run on the form's own state, and edit a related record in a layout. Only those and a related record's can be `unique`.
#[track_caller]
pub(crate) fn check_item_form(form: &FormSpec, items: &str, are: ItemsAre) {
    for item in form.fields() {
        if item.edits_related_record() {
            panic!(
                "the {items} can't edit the `{}` relation's record in a layout, which only the form of a resource's own \
                 create and edit pages can: edit that record there, or in its own resource",
                item.name()
            );
        }
        let unsupported = if item.is_unique() && are != ItemsAre::Record {
            Some("`unique`, which only a model's column can be")
        } else if item.is_distinct() && are == ItemsAre::Record {
            Some("`distinct`, which compares the items of a list")
        } else if is_has_many(item) && are == ItemsAre::Values {
            Some("a has-many repeater: only a form's own fields or a has-many repeater's items can")
        } else if item.record_options().any(RecordOptions::has_table_select) {
            Some("a select with a table to choose from, which only a form's own fields open")
        } else if item.morph().is_some() && are == ItemsAre::Record {
            Some("a `MorphToSelect`'s, which only a form's own fields and a list's items are")
        } else {
            None
        };
        if let Some(unsupported) = unsupported {
            panic!("the `{}` field of the {items} can't be {unsupported}", item.name());
        }
    }
    if let Some(problem) = html_entry_problem(form, &format!("the {items}")) {
        panic!("{problem}");
    }
    if let Some(action) = form.actions().next() {
        panic!(
            "the {items} can't show the form action `{}`: only a form's own fields and components can",
            action.name()
        );
    }
    if let Some(step) = form.steps().find(|step| step.after_validation_hook().is_some()) {
        panic!(
            "the {items} can't run the `after_validation` of the step `{}`: only a form's own wizard runs it",
            step.label()
        );
    }
    if let Some(problem) = save_buttons_problem(form, &format!("the {items}")) {
        panic!("{problem}");
    }
    if let Err(error) = form.check_item_form() {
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

#[derive(Clone)]
pub(crate) struct Items {
    form: Arc<dyn ItemForm>,
    max_items_for_processing: Option<usize>,
    has_many: Option<HasMany>,
    // What an item over a join row holds its record's key under.
    links: Option<&'static str>,
    // A repeater's.
    counts: Option<Counts>,
}

/// How many items a form without a value starts a repeater with, and the most that it takes.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Counts {
    pub(crate) start: usize,
    pub(crate) max: Option<usize>,
}

pub(crate) struct ItemKind<'a> {
    pub(crate) block: Option<&'static str>,
    pub(crate) form: &'a FormSpec,
}

pub(crate) struct ItemAt<'a> {
    pub(crate) form: &'a FormSpec,
    pub(crate) values: &'a Map<String, Value>,
    pub(crate) access: &'a FieldAccess,
    pub(crate) path: String,
}

impl Items {
    pub(super) fn new(form: Arc<dyn ItemForm>, max_items_for_processing: usize) -> Self {
        Self {
            form,
            max_items_for_processing: Some(max_items_for_processing),
            has_many: None,
            links: None,
            counts: None,
        }
    }

    // The one record of `relation`, whose fields `form` holds.
    pub(crate) fn one(form: Arc<FormSpec>, relation: Relation) -> Self {
        Self {
            has_many: Some(HasMany {
                is_one: true,
                ..HasMany::of(relation, &form)
            }),
            form: Arc::new(ItemsOf(form)),
            max_items_for_processing: None,
            links: None,
            counts: None,
        }
    }

    pub(crate) fn counts(&self) -> Option<Counts> {
        self.counts
    }

    pub(crate) fn has_many(&self) -> Option<&HasMany> {
        self.has_many.as_ref()
    }

    /// What each item of a list of related records holds its record's key under: `None` for a list that a column holds
    /// and for the one record of a layout.
    pub(crate) fn key(&self) -> Option<&'static str> {
        match &self.has_many {
            Some(has_many) => (!has_many.is_one()).then_some(has_many.key()),
            None => self.links,
        }
    }

    /// The item of `values`, of the type `block` in a builder's.
    pub(crate) fn item_of(&self, block: Option<&str>, values: Map<String, Value>) -> Value {
        match (self.form.values_key(), block) {
            (Some(key), Some(block)) => json!({ "type": block, key: values }),
            _ => Value::Object(values),
        }
    }

    // Whether the value is the one record of a related record's layout, rather than a list of items.
    pub(crate) fn is_one(&self) -> bool {
        self.has_many.as_ref().is_some_and(HasMany::is_one)
    }

    pub(crate) fn entries<'v>(&self, value: &'v Value) -> &'v [Value] {
        entries(value, self.is_one())
    }

    pub(crate) fn entries_mut<'v>(&self, value: &'v mut Value) -> &'v mut [Value] {
        entries_mut(value, self.is_one())
    }

    pub(crate) fn json_schema(&self, list: &str, operation: Operation, access: &FieldAccess) -> Schema {
        let values_key = self.form.values_key();
        let kinds: Vec<Schema> = self
            .kinds()
            .into_iter()
            .map(|kind| {
                let values = kind
                    .form
                    .object_json_schema(operation, access.items(&item_key(list, kind.block)), false);
                match (values_key, kind.block) {
                    (Some(key), Some(block)) => schema(json!({
                        "type": "object",
                        "properties": { "type": { "const": block }, key: values },
                        "required": ["type"],
                    })),
                    _ => values,
                }
            })
            .collect();
        let item = match <[Schema; 1]>::try_from(kinds) {
            Ok([item]) => item,
            Err(kinds) if kinds.is_empty() => Schema::from(false),
            Err(kinds) => schema(json!({ "oneOf": kinds })),
        };
        if self.is_one() { item } else { array_of(item) }
    }

    pub(crate) fn kinds(&self) -> Vec<ItemKind<'_>> {
        self.form.kinds()
    }

    pub(crate) fn kind_of<'a>(&'a self, item: &'a Value) -> Option<(ItemKind<'a>, &'a Map<String, Value>)> {
        let item = item.as_object()?;
        let kind = self.form.kind_of(item)?;
        let values = match self.form.values_key() {
            Some(key) => item.get(key)?.as_object()?,
            None => item,
        };
        Some((kind, values))
    }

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

    /// The names that the items read of the form around them, by that form's own.
    pub(crate) fn names_read_around(&self) -> BTreeSet<&str> {
        self.kinds()
            .into_iter()
            .flat_map(|kind| {
                let own = kind.form.fields().flat_map(Field::names_read);
                own.chain(kind.form.names_read_by_items())
            })
            .filter_map(|name| name.strip_prefix(OUTER))
            .collect()
    }

    pub(crate) fn item_path(&self, list: &str, index: usize) -> String {
        if self.is_one() {
            return list.to_owned();
        }
        match self.form.values_key() {
            Some(key) => format!("{list}.{index}.{key}"),
            None => format!("{list}.{index}"),
        }
    }

    pub(crate) fn item_at<'a, 'p>(
        &'a self,
        name: &str,
        list: &'a Value,
        path: &'p str,
        access: &'a FieldAccess,
    ) -> Option<(ItemAt<'a>, &'p str)> {
        let (index, rest) = if self.is_one() {
            (0, path)
        } else {
            let (index, rest) = path.split_once('.')?;
            (index.parse().ok()?, rest)
        };
        let rest = match self.form.values_key() {
            Some(key) => rest.strip_prefix(key)?.strip_prefix('.')?,
            None => rest,
        };
        let (kind, values) = self.kind_of(self.entries(list).get(index)?)?;
        let item = ItemAt {
            form: kind.form,
            values,
            access: access.items(&item_key(name, kind.block)),
            path: self.item_path(name, index),
        };
        Some((item, rest))
    }

    fn field<'a>(
        &'a self,
        list: &str,
        path: &str,
        access: &'a FieldAccess,
        operation: Operation,
        answers: &dyn Fn(&Field) -> bool,
    ) -> Option<(&'a Field, bool)> {
        let (kind, rest) = match self.form.values_key() {
            Some(_) => {
                let (block, rest) = path.split_once('.')?;
                (self.kinds().into_iter().find(|kind| kind.block == Some(block))?, rest)
            }
            None => (self.kinds().into_iter().next()?, path),
        };
        located(
            kind.form.fields(),
            access.items(&item_key(list, kind.block)),
            rest,
            operation,
            answers,
        )
    }

    // A JSON list is written whole, so a user who may not see or change one of its items' fields may not change the
    // list: it shows read-only.
    pub(crate) async fn access(
        &self,
        field: &Field,
        user: Option<&(dyn Any + Send + Sync)>,
        access: &mut FieldAccess,
    ) -> laravel::Result<()> {
        let mut restricted = false;
        for kind in self.kinds() {
            let mut items = kind.form.access_of(user).await?;
            // A save finds an item's record by its key.
            if let Some(has_many) = &self.has_many {
                items.keep_value(has_many.key());
            }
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

    pub(crate) async fn start_for(
        &self,
        field: &Field,
        user: &(dyn Any + Send + Sync),
        access: &mut FieldAccess,
    ) -> laravel::Result<()> {
        for kind in self.kinds() {
            let key = item_key(field.name(), kind.block);
            let mut items = access.items.remove(&key).unwrap_or_default();
            kind.form.start_for(user, &mut items).await?;
            if items != FieldAccess::default() {
                access.items.insert(key, items);
            }
        }
        Ok(())
    }

    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        for kind in self.kinds() {
            kind.form.list_abilities(list);
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn abilities(&self, name: &str) -> Vec<ComponentAbility> {
        let of_kind = |kind: ItemKind<'_>| {
            let item = item_key(name, kind.block);
            kind.form
                .abilities()
                .into_iter()
                .map(move |ability| ability.within(&item))
        };
        self.kinds().into_iter().flat_map(of_kind).collect()
    }

    pub(crate) fn show_for(&self, name: &str, access: &FieldAccess, props: &mut Map<String, Value>) {
        for kind in self.kinds() {
            let key = item_key(name, kind.block);
            let Some(items) = access.items.get(&key) else {
                continue;
            };
            let children = Value::Array(
                kind.form
                    .to_schema_for(items)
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

    // Before anything reads them, so that a huge list can't hold a worker.
    fn check_count(&self, field: &str, value: Option<&Value>) -> laravel::Result<()> {
        match (self.max_items_for_processing, value) {
            (Some(max), Some(Value::Array(items))) if items.len() > max => Err(laravel::abort_with(
                413,
                format!("The `{field}` field processes at most {max} items."),
            )),
            _ => Ok(()),
        }
    }

    async fn resolve(
        &self,
        field: &Field,
        operation: Operation,
        value: &mut Value,
        around: &Map<String, Value>,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        let one = self.is_one();
        let items = self.entries_mut(value);
        let wording = crate::form::Wording::current().await;
        self.form.check_list(items, field, errors, &wording);
        for (index, item) in items.iter_mut().enumerate() {
            let path = if one {
                field.name().to_owned()
            } else {
                format!("{}.{index}", field.name())
            };
            let values = match item.take() {
                Value::Object(values) => {
                    let values = with_around(values, self.form.values_key(), around);
                    let access = self.item_access(field.name(), &values, access);
                    self.form.validate(operation, values, &path, access, errors).await?
                }
                _ => None,
            };
            match values {
                Some(values) => *item = Value::Object(values),
                None => {
                    let attribute = field.field_rules().attribute(&field.label());
                    let message = with_attribute(&wording.message("validation.item"), &attribute);
                    errors.add(path, message.replace(":position", &(index + 1).to_string()));
                }
            }
        }
        self.check_distinct(field.name(), items, errors, &wording);
        Ok(())
    }

    fn item_access<'a>(&self, list: &str, item: &Map<String, Value>, access: &'a FieldAccess) -> &'a FieldAccess {
        let block = self.form.kind_of(item).and_then(|kind| kind.block);
        access.items(&item_key(list, block))
    }

    fn check_distinct(&self, list: &str, items: &[Value], errors: &mut InvalidInput, wording: &crate::form::Wording) {
        for kind in self.kinds() {
            for field in kind.form.fields().filter(|field| field.is_distinct()) {
                let mut seen: Vec<Cow<'_, Value>> = Vec::new();
                for (index, item) in items.iter().enumerate() {
                    let Some((of, values)) = self.kind_of(item) else {
                        continue;
                    };
                    if of.block != kind.block {
                        continue;
                    }
                    let held: Vec<Cow<'_, Value>> = match values.get(field.name()) {
                        Some(Value::Array(values)) => values.iter().map(Cow::Borrowed).collect(),
                        Some(Value::Bool(false) | Value::Null) | None => Vec::new(),
                        Some(Value::String(text)) if text.trim().is_empty() => Vec::new(),
                        Some(value) if field.field_rules().is_day() => {
                            let day = value
                                .as_str()
                                .and_then(Moment::of)
                                .map(|at| at.compared(true).to_string());
                            vec![day.map_or(Cow::Borrowed(value), |day| Cow::Owned(day.into()))]
                        }
                        Some(value) => vec![Cow::Borrowed(value)],
                    };
                    if held.iter().any(|value| seen.contains(value)) {
                        let attribute = field.field_rules().attribute(&field.label());
                        let key = format!("{}.{}", self.item_path(list, index), field.name());
                        errors.add(key, with_attribute(&wording.message("validation.distinct"), &attribute));
                    }
                    seen.extend(held);
                }
            }
        }
    }

    fn format(&self, field: &str, value: Value) -> laravel::Result<Value> {
        self.check_count(field, Some(&value))?;
        match value {
            Value::Array(items) => Ok(Value::Array(
                items
                    .into_iter()
                    .map(|item| self.form.format(item))
                    .collect::<laravel::Result<_>>()?,
            )),
            value if self.is_one() && value.is_object() => self.form.format(value),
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

pub(crate) fn item_key(list: &str, block: Option<&str>) -> String {
    match block {
        Some(block) => format!("{list}.{block}"),
        None => list.to_owned(),
    }
}

fn is_restricted(access: &FieldAccess) -> bool {
    !access.hidden.is_empty() || !access.read_only.is_empty() || access.items.values().any(is_restricted)
}

/// The field at `path` that `answers`, such as `members.photo`, and whether the user may not write it: of two, the one
/// that `operation`'s page shows.
pub(crate) fn located<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    access: &'a FieldAccess,
    path: &str,
    operation: Operation,
    answers: &dyn Fn(&Field) -> bool,
) -> Option<(&'a Field, bool)> {
    let (name, rest) = match path.split_once('.') {
        Some((name, rest)) => (name, Some(rest)),
        None => (path, None),
    };
    let mut named: Vec<&'a Field> = fields.into_iter().filter(|field| field.name() == name).collect();
    named.sort_by_key(|field| field.is_hidden_on(operation));
    let locked = access.is_locked(name);
    match rest {
        None => named
            .into_iter()
            .find(|field| answers(field))
            .map(|field| (field, locked)),
        Some(rest) => {
            let (found, item_locked) = named
                .into_iter()
                .find_map(|field| field.items()?.field(name, rest, access, operation, answers))?;
            Some((found, locked || item_locked))
        }
    }
}

pub(super) trait ItemForm: Send + Sync {
    fn kinds(&self) -> Vec<ItemKind<'_>>;

    fn kind_of(&self, item: &Map<String, Value>) -> Option<ItemKind<'_>>;

    fn values_key(&self) -> Option<&'static str>;

    fn validate<'a>(
        &'a self,
        operation: Operation,
        item: Map<String, Value>,
        path: &'a str,
        access: &'a FieldAccess,
        errors: &'a mut InvalidInput,
    ) -> BoxFuture<'a, Option<Map<String, Value>>>;

    fn format(&self, item: Value) -> laravel::Result<Value>;

    fn check_list(&self, items: &[Value], field: &Field, errors: &mut InvalidInput, wording: &crate::form::Wording) {
        let _ = (items, field, errors, wording);
    }
}

struct ItemsOf(Arc<FormSpec>);

impl ItemForm for ItemsOf {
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

impl FormSpec {
    pub(super) async fn validate_item(
        &self,
        operation: Operation,
        item: Map<String, Value>,
        path: &str,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<Map<String, Value>> {
        let mut item_errors = InvalidInput::new();
        let wording = crate::form::Wording::current().await;
        let item = match self.resolve(operation, item, None, access, &[], &wording) {
            Ok((states, mut item)) => {
                if let Err(invalid) = item_rules(self, operation, &item, &states, &wording)
                    .validate(&item)
                    .await
                {
                    match invalid {
                        ValidationError::Invalid(invalid) => item_errors = invalid,
                        ValidationError::Failed(error) => return Err(error),
                    }
                }
                self.check_disabled_options(&item, access, &mut item_errors, &wording);
                self.resolve_items(operation, &states, &mut item, access, &mut item_errors)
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

    pub(crate) fn check_items_for_processing(&self, input: &Map<String, Value>) -> laravel::Result<()> {
        check_counts(self.fields(), input, "")
    }

    pub(crate) async fn resolve_items(
        &self,
        operation: Operation,
        states: &FieldStates,
        input: &mut Map<String, Value>,
        access: &FieldAccess,
        errors: &mut InvalidInput,
    ) -> laravel::Result<()> {
        for field in self.fields() {
            if let (Some(items), Some(value)) = (field.items(), input.get_mut(field.name())) {
                items
                    .resolve(field, operation, value, &states.around, access, errors)
                    .await?;
            }
        }
        Ok(())
    }

    /// The names that the items of the form's lists read of it, by the form's own.
    pub(crate) fn names_read_by_items(&self) -> BTreeSet<&str> {
        self.fields()
            .filter_map(Field::items)
            .flat_map(Items::names_read_around)
            .collect()
    }
}

// `item` with what it reads of the form around it, whatever a client sent under those names.
fn with_around(
    mut item: Map<String, Value>,
    values_key: Option<&str>,
    around: &Map<String, Value>,
) -> Map<String, Value> {
    let values = match values_key {
        // A block without values has them all empty.
        Some(key) => match item.entry(key).or_insert(Value::Null) {
            data @ Value::Null => {
                *data = Value::Object(Map::new());
                data.as_object_mut()
            }
            data => data.as_object_mut(),
        },
        None => Some(&mut item),
    };
    if let Some(values) = values {
        values.retain(|name, _| !name.starts_with(OUTER));
        values.extend(around.iter().map(|(name, value)| (name.clone(), value.clone())));
    }
    item
}

fn check_counts<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &Map<String, Value>,
    path: &str,
) -> laravel::Result<()> {
    for field in fields {
        let Some(items) = field.items() else {
            continue;
        };
        let list = format!("{path}{}", field.name());
        let value = values.get(field.name());
        items.check_count(&list, value)?;
        for (index, item) in value.map_or(&[][..], |value| items.entries(value)).iter().enumerate() {
            if let Some((kind, item)) = items.kind_of(item) {
                check_counts(kind.form.fields(), item, &format!("{}.", items.item_path(&list, index)))?;
            }
        }
    }
    Ok(())
}

// Only the fields of a layout's related record can be `unique`, which the save checks once the form is valid.
fn item_rules(
    form: &FormSpec,
    operation: Operation,
    item: &Map<String, Value>,
    states: &FieldStates,
    wording: &crate::form::Wording,
) -> Rules {
    form.extend_rules(Rules::new(), operation, item, states, |_| None::<Rule>, wording)
}

pub(crate) fn format_items(field: &Field, value: Value) -> laravel::Result<Value> {
    match field.items() {
        Some(items) => items.format(field.name(), value),
        None => Ok(value),
    }
}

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
            let fields: Vec<&Field> = kind.form.fields().collect();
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

pub(crate) struct ItemField<'a> {
    pub(crate) field: &'a Field,
    pub(crate) path: String,
    pub(crate) item: String,
    pub(crate) values: &'a Map<String, Value>,
    /// The related record whose value it is, or whose list holds it.
    pub(crate) related: Option<RelatedKey>,
    // The item whose list holds this one: none in a list of the form's own.
    around: Option<Arc<ItemAround<'a>>>,
}

struct ItemAround<'a> {
    item: String,
    values: &'a Map<String, Value>,
    related: Option<RelatedKey>,
    around: Option<Arc<ItemAround<'a>>>,
}

/// Which of the related records that a form edits one is: the field and the key of each from the form to it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RelatedKey(Arc<[(String, String)]>);

impl RelatedKey {
    /// The one record of a layout has no key.
    pub(crate) fn new(around: Option<&Self>, field: &str, has_many: &HasMany, key: Option<String>) -> Self {
        let key = key.filter(|_| !has_many.is_one()).unwrap_or_default();
        let outer = around.map_or(&[][..], |around| &around.0);
        Self(outer.iter().cloned().chain([(field.to_owned(), key)]).collect())
    }
}

impl<'a> ItemField<'a> {
    /// The value that the item reads under `name`: its own, or with `../` that of the item around it or of the form,
    /// which `form` gives. A value that an item leaves out is that of its related record, which `stored` finds.
    pub(crate) fn read(
        &self,
        name: &str,
        form: impl Fn(&str) -> Option<&'a Value>,
        stored: impl Fn(&str) -> Option<&'a Map<String, Value>>,
    ) -> Option<&'a Value> {
        let (mut name, mut item, mut values, mut around) = (name, self.item.as_str(), self.values, &self.around);
        while let Some(outer) = name.strip_prefix(OUTER) {
            name = outer;
            let Some(level) = around else {
                return form(name);
            };
            (item, values, around) = (&level.item, level.values, &level.around);
        }
        values.get(name).or_else(|| stored(item)?.get(name))
    }
}

pub(crate) fn item_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
) -> Vec<ItemField<'a>> {
    let mut found = Vec::new();
    collect_item_fields(fields, values, &|fields| fields, "", None, &mut found);
    found
}

/// Those that `operation`'s page shows, of the lists that it shows.
pub(crate) fn shown_item_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    operation: Operation,
) -> Vec<ItemField<'a>> {
    let mut found = Vec::new();
    collect_item_fields(
        fields,
        values,
        &|mut fields| {
            fields.retain(|field| !field.is_hidden_on(operation));
            fields
        },
        "",
        None,
        &mut found,
    );
    found
}

/// Whether an item that the user adds to a list starts with a choice that has a label, or an icon that has a drawing.
pub(crate) fn adds_choices<'a>(fields: impl IntoIterator<Item = &'a Field>) -> bool {
    item_form_fields(fields)
        .iter()
        .any(|(_, field)| field.has_option_labels() && field.has_default())
}

/// `values` with one more item of each kind in each list, as the user of `access` adds it on `operation`'s page, so
/// that the page labels the choices that it starts with.
pub(crate) fn with_new_items<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    operation: Operation,
    access: &FieldAccess,
    mut values: Map<String, Value>,
) -> Map<String, Value> {
    for field in fields {
        let Some(items) = field.items() else {
            continue;
        };
        if field.is_hidden_on(operation) || access.is_hidden(field.name()) {
            continue;
        }
        for kind in items.kinds() {
            let fields: Vec<&Field> = kind.form.fields().collect();
            let access = access.items(&item_key(field.name(), kind.block));
            let held = values.remove(field.name());
            let start = match &held {
                // A layout's one record that is there already starts nothing but its own lists' items.
                Some(Value::Object(record)) if items.is_one() => record.clone(),
                _ => starting_values(fields.iter().copied(), operation, access),
            };
            let item = items.item_of(kind.block, with_new_items(fields, operation, access, start));
            let value = match held {
                _ if items.is_one() => item,
                Some(Value::Array(mut list)) => {
                    list.push(item);
                    Value::Array(list)
                }
                _ => Value::Array(vec![item]),
            };
            values.insert(field.name().to_owned(), value);
        }
    }
    values
}

/// Those that a write of `operation`'s page fills: one for each column, as [`fields_of_page`] chooses it.
pub(crate) fn item_fields_of_page<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    operation: Operation,
) -> Vec<ItemField<'a>> {
    let mut found = Vec::new();
    collect_item_fields(
        fields,
        values,
        &|fields| fields_of_page(fields, operation),
        "",
        None,
        &mut found,
    );
    found
}

fn collect_item_fields<'a>(
    fields: impl IntoIterator<Item = &'a Field>,
    values: &'a Map<String, Value>,
    keep: &dyn Fn(Vec<&'a Field>) -> Vec<&'a Field>,
    path: &str,
    around: Option<&Arc<ItemAround<'a>>>,
    found: &mut Vec<ItemField<'a>>,
) {
    for field in keep(fields.into_iter().collect()) {
        let (Some(items), Some(list)) = (field.items(), values.get(field.name())) else {
            continue;
        };
        let list_path = format!("{path}{}", field.name());
        for (index, value) in items.entries(list).iter().enumerate() {
            let Some((kind, item_values)) = items.kind_of(value) else {
                continue;
            };
            let kind_path = match kind.block {
                Some(block) => format!("{list_path}.{block}."),
                None => format!("{list_path}."),
            };
            let list = match around {
                Some(around) => format!("{}.{}", around.item, field.name()),
                None => field.name().to_owned(),
            };
            let around_it = around.and_then(|around| around.related.as_ref());
            let related = match items.has_many() {
                Some(has_many) => {
                    let key = item_values.get(has_many.key()).and_then(option_text);
                    Some(RelatedKey::new(around_it, field.name(), has_many, key))
                }
                None => around_it.cloned(),
            };
            let item = Arc::new(ItemAround {
                item: items.item_path(&list, index),
                values: item_values,
                related: related.clone(),
                around: around.cloned(),
            });
            for item_field in keep(kind.form.fields().collect()) {
                found.push(ItemField {
                    field: item_field,
                    path: format!("{kind_path}{}", item_field.name()),
                    item: item.item.clone(),
                    values: item_values,
                    related: related.clone(),
                    around: around.cloned(),
                });
            }
            collect_item_fields(kind.form.fields(), item_values, keep, &kind_path, Some(&item), found);
        }
    }
}

#[cfg(test)]
mod tests {
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};
    use serde_json::json;

    use super::*;
    use crate::action::InputField;
    use crate::entries::TextEntry;
    use crate::form::{
        Callout, DatePicker, FileUpload, FormComponentSpec, FormState, Section, Select, Step, TextInput, Toggle,
        Wizard, field, outer_field,
    };
    use crate::model_column::fixtures::{Comment, Post};
    use crate::ready::ready;
    use crate::table::{QueryFilter, TableFilter as _};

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
        const JOINED_AT: InputField<Self, Option<Timestamp>> = InputField::new("joined_at");
    }

    impl Input for Member {}

    impl FormValue for Member {
        type Input = Self;

        fn decode(value: Value) -> Option<Self> {
            serde_json::from_value(value).ok()
        }

        fn encode(input: Self) -> Value {
            serde_json::to_value(input).unwrap()
        }
    }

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
        ready(form.spec.validate(Operation::Create, input(value), None, |_| -> Rule {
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
        let schema = serde_json::to_value(repeater.spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["component"], &schema["name"], &schema["default"]),
            (&json!("Repeater"), &json!("members"), &json!([]))
        );
        assert_eq!(schema["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(
            (&schema["minItems"], &schema["maxItems"], &schema["itemLabel"]),
            (&json!(1), &json!(3), &json!("name"))
        );
        assert_eq!(schema["addActionLabel"], json!("Add member"));
        assert_eq!(
            (
                &schema["withoutReordering"],
                &schema["cloneable"],
                &schema["collapsible"],
                &schema["collapsed"]
            ),
            (&json!(true), &json!(true), &json!(true), &json!(true))
        );
        assert!(schema.get("withoutAdding").is_none() && schema.get("withoutDeleting").is_none());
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
    fn an_item_reads_what_the_form_around_it_submits() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Toggle::new(Post::PUBLISHED).visible_when(field(Post::TITLE).filled()),
            Repeater::new(Members).schema(|item| {
                item.components((
                    TextInput::new(Member::NAME),
                    Select::new(Member::ROLE)
                        .options([("member", "Member"), ("owner", "Owner")])
                        .visible_when(outer_field(Post::TITLE).filled()),
                    TextInput::new(Member::EMAIL).required_when(outer_field(Post::PUBLISHED).is_true()),
                ))
            }),
        ));
        assert_eq!(form.spec.check(&[]), Ok(()));
        let schema = serde_json::to_value(form.spec.components[2].to_schema()).unwrap();
        assert_eq!(
            schema["children"][2]["requiredWhen"],
            json!({ "op": "isTrue", "field": "../published" })
        );
        assert_eq!(
            errors(validate(
                &form,
                json!({ "title": "Hello", "published": true, "members": [member("Ann")] })
            )),
            [(
                "members.0.email".to_owned(),
                vec!["The email field is required.".to_owned()]
            )]
        );
        // A field that a condition hides reads as null, and nothing that a client sends stands in for it.
        let forged = json!({ "name": "Ann", "role": "owner", "../published": true, "../title": "Hello" });
        let written = validate(&form, json!({ "published": true, "members": [forged] })).unwrap();
        assert_eq!(Value::Object(written), json!({ "members": [{ "name": "Ann" }] }));
    }

    #[test]
    fn an_edit_reads_the_records_value_that_it_leaves_out() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Repeater::new(Members).schema(|item| {
                item.components((
                    TextInput::new(Member::NAME),
                    TextInput::new(Member::EMAIL).required_when(outer_field(Post::PUBLISHED).is_true()),
                ))
            }),
        ));
        let record = input(json!({ "published": true, "members": [] }));
        let result = ready(form.spec.validate(
            Operation::Edit,
            input(json!({ "members": [{ "name": "Ann" }] })),
            Some(&record),
            |_| -> Rule { unreachable!("no field is unique") },
        ));
        assert_eq!(errors(result)[0].0, "members.0.email");
    }

    #[test]
    fn a_new_item_of_each_list_starts_at_its_fields_defaults() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).default("Untitled"),
            Repeater::has_many(Post::comments).schema(|comment| {
                comment.components((
                    TextInput::new(Comment::VOTES),
                    Repeater::has_many(Comment::replies).schema(|reply| {
                        reply.components((
                            TextInput::new(Post::TITLE).default("Re:"),
                            TextInput::new(Post::BODY).default("Thanks").hidden_on(Operation::Edit),
                        ))
                    }),
                ))
            }),
        ));
        let record = input(json!({ "title": "Hello", "comments": [{ "votes": 1, "replies": [] }] }));
        let access = FieldAccess::default();
        let started = with_new_items(form.spec.fields(), Operation::Edit, &access, record);
        assert_eq!(
            Value::Object(started),
            json!({
                "title": "Hello",
                "comments": [{ "votes": 1, "replies": [] }, { "replies": [{ "title": "Re:" }] }],
            })
        );
    }

    #[test]
    fn a_nested_item_reads_the_forms_further_out() {
        let form = Form::<Post>::new().components((
            Toggle::new(Post::PUBLISHED),
            Repeater::has_many(Post::comments).schema(|comment| {
                comment.components((
                    TextInput::new(Comment::VOTES),
                    Repeater::has_many(Comment::replies).schema(|reply| {
                        reply.components((
                            TextInput::new(Post::TITLE).required_when(outer_field(Post::PUBLISHED).outer().is_true()),
                            TextInput::new(Post::BODY).required_when(outer_field(Comment::VOTES).gt(1)),
                        ))
                    }),
                ))
            }),
        ));
        assert_eq!(form.spec.check(&[]), Ok(()));
        let fields = |published: bool, votes: i32| -> Vec<String> {
            let reply = json!({ "title": null, "body": null });
            let input = json!({ "published": published, "comments": [{ "votes": votes, "replies": [reply] }] });
            match validate(&form, input) {
                Ok(_) => Vec::new(),
                error => errors(error).into_iter().map(|(field, _)| field).collect(),
            }
        };
        let (title, body) = ("comments.0.replies.0.title", "comments.0.replies.0.body");
        assert_eq!(fields(false, 1), Vec::<String>::new());
        assert_eq!(fields(true, 1), [title]);
        assert_eq!(fields(false, 2), [body]);
        assert_eq!(fields(true, 2), [title, body]);
    }

    #[test]
    fn an_item_reads_a_field_that_the_form_around_it_has() {
        let problem = |form: Form<Post>| form.spec.check(&[]).unwrap_err().to_string();
        let with = |name: TextInput<Member, String>| Repeater::new(Members).schema(|item| item.components((name,)));
        let name = || TextInput::new(Member::NAME);
        assert_eq!(
            problem(Form::new().components((with(name().visible_when(outer_field(Post::PUBLISHED).is_true())),))),
            "`name` reads `../published` with `outer_field`, but the form around it has no such field: read a field \
             of the form that holds the item's list, and call `outer()` once for each form further out"
        );
        let far = name().visible_when(outer_field(Post::PUBLISHED).outer().is_true());
        assert!(
            problem(Form::new().components((Toggle::new(Post::PUBLISHED), with(far))))
                .contains("`../../published` with `outer_field`, but no form is that far around it")
        );
        let own = name().visible_when(outer_field(Members).count_gt(1));
        assert!(
            problem(Form::new().components((with(own),)))
                .contains("`../members` with `outer_field`, but that field holds")
        );
        assert!(
            problem(
                Form::new().components((Toggle::new(Post::PUBLISHED).visible_when(outer_field(Post::TITLE).filled()),))
            )
            .contains("no form is that far around it")
        );
        let callout = Repeater::new(Members).schema(|item| {
            item.components((
                name(),
                Callout::new("Online").visible_when(outer_field(Post::PUBLISHED).is_true()),
            ))
        });
        assert!(problem(Form::new().components((callout,))).starts_with("`members` reads `../published`"));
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
        let error = form
            .spec
            .format_states(json!({ "members": [member("A"), member("B"), member("C")] }));
        assert_eq!(
            error.unwrap_err().status().as_u16(),
            413,
            "nor does the edit page load them"
        );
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
    fn a_distinct_picker_without_a_time_compares_its_days() {
        let form =
            Form::<Post>::new()
                .components((Repeater::new(Members)
                    .schema(|item| item.components((DatePicker::new(Member::JOINED_AT).distinct(),))),));
        let members = json!({ "members": [{ "joined_at": "2026-12-06T10:00:00Z" }, { "joined_at": "2026-12-06" }] });
        assert_eq!(
            errors(validate(&form, members)),
            [(
                "members.1.joined_at".to_owned(),
                vec!["The joined at field has a duplicate value.".to_owned()]
            )]
        );
    }

    #[test]
    fn an_item_field_with_a_policy_locks_a_json_list_for_the_users_it_denies() {
        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                TextInput::new(Member::NAME),
                TextInput::new(Member::EMAIL).visible_for(is_admin),
            ))
        }),));
        let admin = ready(form.spec.access(&Editor { admin: true })).unwrap();
        assert!(!admin.is_locked("members"));
        let editor = ready(form.spec.access(&Editor { admin: false })).unwrap();
        assert!(editor.is_read_only("members") && editor.items("members").is_hidden("email"));

        let schema = serde_json::to_value(form.spec.to_schema_for(&editor)).unwrap();
        let children = schema["components"][0]["children"].as_array().unwrap();
        assert_eq!(children.len(), 1, "the email is left out of the items");
        assert_eq!(schema["components"][0]["readOnly"], json!(true));

        let mut record = input(json!({ "members": [{ "name": "Ann", "email": "ann@example.com" }] }));
        editor.unseen().leave_out_of(&mut record);
        assert_eq!(Value::Object(record), json!({ "members": [{ "name": "Ann" }] }));
    }

    #[test]
    fn a_layout_that_denies_the_user_takes_its_entries_out_of_the_items() {
        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                TextInput::new(Member::NAME),
                Section::new("Contact")
                    .visible_for(is_admin)
                    .schema((TextEntry::new(Member::EMAIL), TextEntry::new(Member::NAME))),
            ))
        }),));
        let sees = |admin: bool| {
            let access = ready(form.spec.access(&Editor { admin })).unwrap();
            assert!(
                !access.is_locked("members"),
                "the items' fields are all the user's to change"
            );
            let mut record = input(json!({ "members": [{ "name": "Ann", "email": "ann@example.com" }] }));
            access.unseen().leave_out_of(&mut record);
            Value::Object(record)
        };
        assert_eq!(
            sees(true),
            json!({ "members": [{ "name": "Ann", "email": "ann@example.com" }] })
        );
        assert_eq!(sees(false), json!({ "members": [{ "name": "Ann" }] }));
    }

    #[test]
    fn each_page_finds_its_own_field_of_two_on_one_column() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).label("Draft").hidden_on(Operation::Edit),
            TextInput::new(Post::TITLE)
                .label("Headline")
                .hidden_on(Operation::Create),
        ));
        let access = FieldAccess::default();
        for (operation, shown) in [(Operation::Create, "Draft"), (Operation::Edit, "Headline")] {
            let (field, _) = located(form.fields(), &access, "title", operation, &|_| true).unwrap();
            assert_eq!(field.label(), shown);
        }
    }

    #[test]
    fn an_item_field_is_found_by_its_path_with_whether_it_is_locked() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE),
            Repeater::new(Members).schema(|item| {
                item.components((
                    TextInput::new(Member::NAME),
                    FileUpload::new(Member::PHOTO).image().editable_for(is_admin),
                ))
            }),
        ));
        let admin = ready(form.spec.access(&Editor { admin: true })).unwrap();
        let at = |access, path| located(form.fields(), access, path, Operation::Create, &|_| true);
        let (photo, locked) = at(&admin, "members.photo").unwrap();
        assert!(photo.upload().is_some() && !locked);
        let editor = ready(form.spec.access(&Editor { admin: false })).unwrap();
        assert!(at(&editor, "members.photo").unwrap().1);
        assert!(!at(&admin, "title").unwrap().1);
        for missing in ["members.missing", "title.name", "members", "gallery.photo"] {
            assert!(
                at(&admin, missing).is_none_or(|(field, _)| field.items().is_some()),
                "{missing}"
            );
        }

        let values = input(json!({ "members": [member("Ann"), { "name": "Bo", "photo": "a.png" }] }));
        let found: Vec<(String, String)> = item_fields(form.fields(), &values)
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
    fn its_modes_and_ordering_reach_the_schema() {
        let repeater = members()
            .table([
                TableColumn::new("Name").mark_as_required().width("40%"),
                TableColumn::new("Role").alignment(Alignment::Center),
                TableColumn::new("Email").hidden_header_label().wrap_header(),
            ])
            .compact()
            .grid(2)
            .default_items(2)
            .max_items(3)
            .item_numbers()
            .add_between()
            .without_reordering_buttons()
            .requires_delete_confirmation()
            .extra_item_actions([ClientAction::copy("Copy email", Member::EMAIL)]);
        let schema = serde_json::to_value(repeater.spec.to_schema()).unwrap();
        assert_eq!(
            schema["table"],
            json!([
                { "label": "Name", "required": true, "width": "40%" },
                { "label": "Role", "alignment": "center" },
                { "label": "Email", "hiddenHeaderLabel": true, "wrapHeader": true },
            ])
        );
        assert_eq!(
            (&schema["compact"], &schema["grid"], &schema["defaultItems"]),
            (&json!(true), &json!({ "default": 1, "md": 2 }), &json!(2))
        );
        assert_eq!(
            (&schema["itemNumbers"], &schema["addBetween"]),
            (&json!(true), &json!(true))
        );
        assert_eq!(
            (
                &schema["withoutReorderingButtons"],
                &schema["requiresDeleteConfirmation"]
            ),
            (&json!(true), &json!(true))
        );
        assert_eq!(
            schema["extraItemActions"][0]["transform"],
            json!({ "type": "copy", "field": "email" })
        );
        assert!(schema.get("withoutReordering").is_none() && schema.get("simple").is_none());
    }

    #[test]
    fn a_simple_repeater_holds_its_one_field() {
        let repeater = Repeater::<Post, Member>::new(Members).simple(TextInput::new(Member::EMAIL).email());
        let schema = serde_json::to_value(repeater.spec.to_schema()).unwrap();
        assert_eq!(schema["simple"], json!(true));
        assert_eq!(schema["children"].as_array().map(Vec::len), Some(1));
        assert_eq!(schema["children"][0]["name"], json!("email"));
    }

    #[test]
    #[should_panic(expected = "the `members` repeater's table has 2 columns for the 3 components of its items")]
    fn a_table_heads_each_component() {
        let _ = members().table([TableColumn::new("Name"), TableColumn::new("Role")]);
    }

    #[test]
    #[should_panic(expected = "the `members` repeater's table has 1 columns for the 3 components of its items")]
    fn a_table_set_first_heads_each_component_of_the_schema() {
        let _ = Repeater::<Post, Member>::new(Members)
            .table([TableColumn::new("Name")])
            .schema(|item| {
                item.components((
                    TextInput::new(Member::NAME),
                    TextInput::new(Member::ROLE),
                    TextInput::new(Member::EMAIL),
                ))
            });
    }

    #[test]
    #[should_panic(
        expected = "the `members` repeater's item action `copy-photo` names the field `photo`, which its items don't hold"
    )]
    fn an_item_action_names_a_field_of_the_items() {
        let _ = members().extra_item_actions([ClientAction::copy("Copy photo", Member::PHOTO)]);
    }

    #[test]
    #[should_panic(expected = "the `members` repeater starts with 4 items, but holds at most 3")]
    fn it_starts_with_no_more_items_than_it_holds() {
        let _ = members().max_items(3).default_items(4);
    }

    #[test]
    #[should_panic(expected = "the `members` repeater starts with 2 items, but holds at most 1")]
    fn it_requires_no_more_items_than_it_holds() {
        let _ = members().min_items(2).max_items(1);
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

    #[test]
    fn a_form_of_its_own_values_shows_no_entrys_html() {
        let form = || Form::<Member>::new().components((TextEntry::new(Member::NAME).markdown(),));
        let refused = |build: &dyn Fn()| {
            let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).unwrap_err();
            panic.downcast_ref::<String>().cloned().unwrap_or_default()
        };
        let item = refused(&|| {
            let _ = Repeater::<Post, Member>::new(Members).schema(|_| form());
        });
        let modal = refused(&|| crate::action::run::check_modal("invite", Some(&form().spec)));
        let filter = QueryFilter::<Post>::new("who").schema(|_: Form<Member>| form());
        let filter = Box::new(filter)
            .into_spec()
            .input()
            .unwrap()
            .form_problems("the `who` filter");
        let shown = "can't show the `name` entry's Markdown or HTML, which only a record's pages render: move the entry \
                     out, or show its text";
        assert_eq!(item, format!("the `members` repeater's items {shown}"));
        assert_eq!(modal, format!("the action `invite`'s modal {shown}"));
        assert_eq!(filter, [format!("the `who` filter {shown}")]);
    }

    async fn assign_role(state: &mut FormState<Member>, _: &()) -> laravel::Result<()> {
        state.set(Member::ROLE, "Speaker".to_owned());
        Ok(())
    }

    #[test]
    #[should_panic(
        expected = "the `members` repeater's items can't run the `after_validation` of the step `Who`: only a form's \
                    own wizard runs it"
    )]
    fn an_items_wizard_runs_no_after_validation() {
        let _ = Repeater::<Post, Member>::new(Members).schema(|item| {
            item.components((Wizard::new()
                .step(
                    Step::new("Who")
                        .schema((TextInput::new(Member::NAME),))
                        .after_validation(assign_role),
                )
                .step(Step::new("Role").schema((TextInput::new(Member::ROLE),))),))
        });
    }

    const ROLES: [&str; 2] = ["member", "owner"];

    fn roles(search: String) -> impl Future<Output = laravel::Result<Vec<(&'static str, &'static str)>>> {
        let found = ROLES
            .into_iter()
            .filter(|role| role.contains(&search))
            .map(|role| (role, role))
            .collect();
        async move { Ok(found) }
    }

    fn role_label(role: String) -> impl Future<Output = laravel::Result<Option<String>>> {
        let known = ROLES.contains(&role.as_str());
        async move { Ok(known.then(|| role.to_uppercase())) }
    }

    #[test]
    fn an_items_search_results_select_finds_labels_and_checks_its_choices() {
        use crate::form::{item_search_result_labels, search_results};

        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                TextInput::new(Member::NAME),
                Select::new(Member::ROLE)
                    .search_results_with(roles)
                    .option_label_with(role_label),
            ))
        }),));
        let access = FieldAccess::default();
        let (select, locked) = located(
            form.fields(),
            &access,
            "members.role",
            Operation::Create,
            &Field::loads_options,
        )
        .expect("the items' select");
        assert!(!locked);
        let found = ready(search_results(select, "own")).unwrap().unwrap();
        let values: Vec<_> = found.iter().map(|option| option.value.as_str()).collect();
        assert_eq!(values, ["owner"]);

        let members = input(json!({ "members": [
            { "name": "Ann", "role": "owner" },
            { "name": "Bob", "role": "member" },
        ] }));
        assert_eq!(
            ready(item_search_result_labels(form.fields(), &members, Operation::Edit)).unwrap(),
            [(
                "members.role".to_owned(),
                json!([{ "value": "owner", "label": "OWNER" }, { "value": "member", "label": "MEMBER" }]),
            )]
        );

        let chosen = input(json!({ "members": [
            { "name": "Ann", "role": "owner" },
            { "name": "Cy", "role": "admiral" },
        ] }));
        let error =
            ready(form.spec.check_search_results(Operation::Create, &chosen, None)).expect_err("an unlabelled role");
        let invalid = error.downcast_ref::<InvalidInput>().expect("field errors");
        assert_eq!(invalid.errors().keys().collect::<Vec<_>>(), ["members.1.role"]);
        // An item that the record holds as it is keeps its role.
        assert!(ready(form.spec.check_search_results(Operation::Edit, &chosen, Some(&chosen))).is_ok());
    }

    #[test]
    fn an_items_choice_is_found_and_checked_by_the_pages_own_select() {
        let of = |role: &'static str| {
            Select::new(Member::ROLE)
                .search_results_with(move |_search: String| async move { Ok([(role, role)]) })
                .option_label_with(move |chosen: String| async move { Ok((chosen == role).then_some(role)) })
        };
        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                of("member").hidden_on(Operation::Edit),
                of("owner").hidden_on(Operation::Create),
            ))
        }),));
        for (operation, own, other) in [
            (Operation::Create, "member", "owner"),
            (Operation::Edit, "owner", "member"),
        ] {
            let chosen = |role: &str| input(json!({ "members": [{ "role": role }] }));
            assert!(ready(form.spec.check_search_results(operation, &chosen(own), None)).is_ok());
            assert!(ready(form.spec.check_search_results(operation, &chosen(other), None)).is_err());
        }

        let form = Form::<Post>::new().components((Repeater::new(Members).schema(|item| {
            item.components((
                Select::new(Member::ROLE)
                    .options([("member", "Member")])
                    .hidden_on(Operation::Edit),
                of("owner").hidden_on(Operation::Create),
            ))
        }),));
        for operation in [Operation::Create, Operation::Edit] {
            let access = FieldAccess::default();
            let (select, _) = located(form.fields(), &access, "members.role", operation, &Field::loads_options)
                .expect("the one select that finds its options");
            assert!(select.search_options().is_some());
        }
    }
}
