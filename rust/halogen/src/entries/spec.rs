use std::any::{Any, TypeId};
use std::collections::BTreeSet;
use std::fmt;

use serde_json::{Map, Value};

use super::relation::RelatedColumn;
use super::{EntryRelationSpec, InfolistAccess, InfolistComponentSpec, PeekSpec};
use crate::action::{ActionName, UrlAction, UrlActionSpec};
use crate::form::field::FieldAbility;
use crate::form::{Field, FileStorage, FormComponentSpec, OPERATIONS, hide_within, translatable};
use crate::i18n::Label;
use crate::model_column::RelationValue;
use crate::panel::AbilityList;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn};
use crate::schema::{self, Alignment, Color, ColumnSpan, Icon, Operation, Responsive, Visibility};
use crate::site::Site;
use crate::sparkline::RelatedTrend;
use crate::url::is_safe_url;

/// What the engine reads of an entry: a component that shows a value of the record. The page
/// receives the value in the record, under the entry's name.
pub trait EntrySpec: Send + Sync + 'static {
    /// What every entry has.
    fn base(&self) -> &EntryBase;

    /// What every entry has.
    fn base_mut(&mut self) -> &mut EntryBase;

    /// The entry's schema.
    fn to_builtin(&self) -> schema::Component;

    /// The value the entry shows of `record`, whose `attributes` are the record as its model
    /// serializes it. A repeatable entry fails with a `413` when it holds more items than it
    /// processes.
    fn state(&self, record: &ErasedRecord<'_>, attributes: &Map<String, Value>) -> laravel::Result<Value> {
        Ok(self.base().value(record, attributes))
    }

    /// The value that fills the entry's bar on `record`, for an entry whose maximum is the record's own,
    /// unless `is_withheld` keeps the column that holds it from the user.
    fn max_value(&self, record: &ErasedRecord<'_>, is_withheld: &dyn Fn(&str) -> bool) -> Option<Value> {
        let _ = (record, is_withheld);
        None
    }

    /// The currency of `record`'s own amount, for a text entry with `money_with`.
    fn currency_of(&self, record: &ErasedRecord<'_>) -> Option<String> {
        let _ = record;
        None
    }

    /// Whether the entry opens files over the page, which only the View page's infolist has.
    fn opens_files(&self) -> bool {
        false
    }

    /// Whether the entry's value names the icon that it shows, as an icon picker stores it.
    fn names_icon(&self) -> bool {
        false
    }

    /// The column that fills the entry's bar, if any.
    fn max_column(&self) -> Option<&'static str> {
        None
    }

    /// The components of each item of a repeatable entry, which holds more than one value.
    fn items(&self) -> &[Box<dyn InfolistComponentSpec>] {
        &[]
    }

    /// The entry's schema as one user may see it, by their `access` to its [`items`](Self::items).
    fn to_builtin_for(&self, access: &InfolistAccess) -> schema::Component {
        let _ = access;
        self.to_builtin()
    }

    /// The entry's [`state`](Self::state) as one user may see it, by their `access` to its
    /// [`items`](Self::items).
    fn state_for(
        &self,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<Value> {
        let _ = access;
        self.state(record, attributes)
    }

    /// Leaves out of `value`, what a program reads under the entry's name of the record that
    /// `attributes` are of, what the `visible_with` of the entry's [`items`](Self::items) refuses.
    fn leave_out_rejected(&self, attributes: &Map<String, Value>, value: &mut Value) -> laravel::Result<()> {
        let _ = (attributes, value);
        Ok(())
    }

    /// Whether [`resolve`](Self::resolve) renders the text as HTML.
    fn renders_html(&self) -> bool {
        false
    }

    /// Turns `state`, what [`state`](Self::state) gave, into what the page shows,
    /// as the URLs of an image entry's files in place of their paths, and its private ones as
    /// `private_files` says.
    fn resolve<'a>(&'a self, state: &'a mut Value, private_files: PrivateFiles) -> BoxFuture<'a, ()> {
        let _ = (state, private_files);
        Box::pin(async { Ok(()) })
    }

    /// The files that the entry shows from a disk, if any.
    fn files(&self) -> Option<ShownFiles<'_>> {
        None
    }

    /// [`resolve`](Self::resolve) for the state of `record`.
    fn resolve_for<'a>(&'a self, state: &'a mut Value, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, ()> {
        self.resolve(state, PrivateFiles::of(record))
    }

    /// Whether `reader` may view each of the related records of `record` that the entry repeats, when it shows
    /// their private files.
    fn viewable_items<'a>(
        &'a self,
        record: &'a ErasedRecord<'a>,
        reader: &'a dyn ItemReader,
    ) -> BoxFuture<'a, Vec<bool>> {
        let _ = (record, reader);
        Box::pin(async { Ok(Vec::new()) })
    }

    /// Whether the entry shows files by signed URLs.
    fn has_private_files(&self) -> bool {
        self.files().is_some_and(|files| !files.storage.is_public())
    }

    /// Whether the entry shows, under `name`, a state that a closure computes from the record rather
    /// than a column's value.
    fn computes(&self, name: &str) -> bool {
        let base = self.base();
        base.name() == name && base.state.is_some() && self.relation().is_none()
    }

    /// Gives a relationship entry the name and the values of its relation.
    fn bind(&mut self, relations: &[EntryRelationSpec]) {
        let _ = relations;
    }

    /// What keeps the entry, as its setters left it, from showing, which the boot of the resource that
    /// holds it reports. None by default.
    fn problems(&self) -> Vec<String> {
        Vec::new()
    }

    /// The problems, each with the line in front of it that makes the entry.
    fn placed_problems(&self) -> Vec<String> {
        let site = self.base().site();
        self.problems().into_iter().map(|problem| site.of(problem)).collect()
    }

    /// The relation that the entry shows, which the View page loads with the record: a relationship
    /// entry's relation method, by its type.
    fn relation(&self) -> Option<TypeId> {
        None
    }

    /// The aggregate of a relation's records that the entry shows, which the View page's query
    /// computes with the record: the relation method, by its type, and what it computes.
    fn aggregate(&self) -> Option<(TypeId, RelationValue)> {
        None
    }

    /// The trend of related records that a sparkline entry draws, which the View page reads beside the
    /// record; none for any other entry.
    fn trend(&self) -> Option<&RelatedTrend> {
        None
    }

    /// What a relationship entry peeks at; none for any other entry.
    fn peek(&self) -> Option<&EntryPeek> {
        None
    }
}

/// The files of a field or an entry, as its value names them by their paths.
#[derive(Debug, Clone, Copy)]
pub struct ShownFiles<'a> {
    pub(crate) storage: &'a FileStorage,
    /// The column that keeps the files' names, if any.
    pub(crate) names: Option<&'static str>,
    /// Whether the value lists each file with its name, size and type.
    pub(crate) lists_details: bool,
    /// Whether a file that the disk lacks is left out.
    pub(crate) checks_existence: bool,
}

/// The peek of a relationship entry, with the related record that the page loaded.
#[derive(Debug)]
pub struct EntryPeek {
    pub(crate) spec: PeekSpec,
    pub(crate) relates_one: bool,
    related: Option<RecordFn<Value>>,
}

impl EntryPeek {
    pub(super) fn new(spec: PeekSpec) -> Self {
        Self {
            spec,
            relates_one: true,
            related: None,
        }
    }

    pub(super) fn bind(&mut self, shown: &RelatedColumn) {
        self.relates_one = shown.relates_one;
        self.related = Some(shown.related.clone());
    }

    /// The value that the related record of `record` holds under `name`, or `null` without one.
    pub(crate) fn related_value(&self, record: &ErasedRecord<'_>, name: &str) -> Value {
        match self.related.as_ref().map(|related| related.call(record)) {
            Some(Value::Object(mut related)) => related.remove(name).unwrap_or(Value::Null),
            _ => Value::Null,
        }
    }
}

impl<E: EntrySpec> FormComponentSpec for E {
    fn to_schema(&self) -> schema::Component {
        self.base().assert_in_form();
        assert!(
            self.peek().is_none(),
            "the `{}` entry's `peek` applies on the View page: put it in the resource's `infolist()`, or drop it",
            self.base().name()
        );
        self.to_builtin()
    }

    fn fields(&self) -> Vec<&Field> {
        Vec::new()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.base_mut().hide_with(layout);
    }

    fn entries(&self) -> Vec<&dyn EntrySpec> {
        vec![self]
    }
}

/// What an entry's suffix action is on a record.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SuffixAction {
    /// An action of the resource, by name, which the View page finds among the resource's record
    /// actions and its header's, with its state on the record.
    Named(&'static str),
    /// A URL action, with its state on the record.
    Shown(Box<schema::EntryAction>),
}

/// The states of `entries`, those of `all` that the page of `operation` asks for.
pub(crate) fn entry_states(
    entries: &[&dyn EntrySpec],
    all: &[&dyn EntrySpec],
    operation: Operation,
    record: &ErasedRecord<'_>,
    attributes: &Map<String, Value>,
    access: &InfolistAccess,
) -> laravel::Result<schema::EntryStates> {
    let mut states = schema::EntryStates::default();
    let (mut max_values, mut currencies, mut peeks) = (Map::new(), Map::new(), Map::new());
    let mut on_record = Map::new();
    for entry in entries {
        let (base, name) = (entry.base(), entry.base().name());
        if base.is_hidden_on(operation) || access.is_hidden(name) {
            continue;
        }
        if let Some(url) = base.url(record) {
            states.urls.insert(name.to_owned(), url);
        }
        if let Some(max) = entry.max_value(record, &|column| access.is_hidden(column)) {
            max_values.insert(name.to_owned(), max);
        }
        if let Some(currency) = entry.currency_of(record) {
            currencies.insert(name.to_owned(), currency.into());
        }
        if let Some(url) = record.peek(name) {
            peeks.insert(name.to_owned(), url.into());
        }
        if let Some(state) = base.on_record.of(record) {
            on_record.insert(name.to_owned(), serde_json::to_value(state)?);
        }
        let shown = html_entry(all, name, operation).unwrap_or(*entry);
        let state = shown.state_for(record, attributes, access.items(name))?;
        states.values.insert(name.to_owned(), state);
    }
    if !max_values.is_empty() {
        states
            .values
            .insert(schema::MAX_VALUES.to_owned(), Value::Object(max_values));
    }
    if !currencies.is_empty() {
        states
            .values
            .insert(schema::CURRENCIES.to_owned(), Value::Object(currencies));
    }
    if !peeks.is_empty() {
        states.values.insert(schema::PEEKS.to_owned(), Value::Object(peeks));
    }
    if !on_record.is_empty() {
        states
            .values
            .insert(schema::ENTRY_STATES.to_owned(), Value::Object(on_record));
    }
    Ok(states)
}

// The entries are the whole infolist's, whose entries of one name share a state. A translatable one shows `record`'s value
// in the request's content locale, and a relationship entry the related records' values of a column that the panel's
// driver translates.
pub(crate) async fn translate_states<'a>(
    entries: impl IntoIterator<Item = &'a dyn EntrySpec>,
    record: &ErasedRecord<'_>,
    states: &mut schema::EntryStates,
) -> laravel::Result<()> {
    let entries: Vec<&EntryBase> = entries
        .into_iter()
        .map(EntrySpec::base)
        .filter(|entry| entry.translatable || entry.related.is_some())
        .collect();
    if entries.is_empty() {
        return Ok(());
    }
    let Some((driver, locale)) = translatable::shown_in().await else {
        return Ok(());
    };
    for entry in &entries {
        if let Some((model, column)) = entry.related
            && driver.is_translatable(model, column)
            && let Some(value) = states.values.get_mut(entry.name)
        {
            *value = translatable::related_text(&*driver, &locale, value.take());
        }
    }
    let names: Vec<&str> = entries
        .iter()
        .filter(|entry| entry.translatable)
        .map(|entry| entry.name)
        .collect();
    translatable::translate(&mut states.values, record, &names, &*driver, &locale)
}

tokio::task_local! {
    static READS_PATHS: PrivateFiles;
}

/// Who reads the related records that an entry repeats.
pub trait ItemReader: Send + Sync {
    /// Whether the policy of their resource lets the reader view `item`.
    fn can_view<'a>(&'a self, item: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool>;
}

/// How the entries show the files of a private disk, and those of any disk with [`EveryPath`](Self::EveryPath).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivateFiles {
    Links,
    /// The path that the column holds, as a program reads it.
    Paths,
    /// The path, of a public file too, as a program that downloads it asks for it.
    EveryPath,
    /// Nothing, to a user who may not view the record.
    Hidden,
}

impl PrivateFiles {
    pub(crate) fn of(record: &ErasedRecord<'_>) -> Self {
        Self::shown(record.shows_private_files())
    }

    pub(crate) fn shown(is_shown: bool) -> Self {
        if !is_shown {
            Self::Hidden
        } else {
            READS_PATHS.try_with(|files| *files).unwrap_or(Self::Links)
        }
    }

    pub(crate) fn is_path(self, storage: &FileStorage) -> bool {
        self == Self::EveryPath || self == Self::Paths && !storage.is_public()
    }
}

/// Runs `read`, whose entries show the path of a private file in place of a link.
pub(crate) async fn reading_paths<T>(read: impl Future<Output = T>) -> T {
    READS_PATHS.scope(PrivateFiles::Paths, read).await
}

/// Runs `read`, whose entries show the path of every file in place of a link.
pub(crate) async fn reading_every_path<T>(read: impl Future<Output = T>) -> T {
    READS_PATHS.scope(PrivateFiles::EveryPath, read).await
}

pub(crate) async fn resolve_states(
    entries: &[&dyn EntrySpec],
    all: &[&dyn EntrySpec],
    states: &mut schema::EntryStates,
    record: &ErasedRecord<'_>,
) -> laravel::Result<()> {
    for entry in resolving(entries, all, Operation::View) {
        if let Some(state) = states.values.get_mut(entry.base().name()) {
            entry.resolve_for(state, record).await?;
        }
    }
    Ok(())
}

/// The entry of `all` that gives every entry named `name` its state on `operation`'s page: the last that renders HTML there.
pub(crate) fn html_entry<'a>(all: &[&'a dyn EntrySpec], name: &str, operation: Operation) -> Option<&'a dyn EntrySpec> {
    all.iter()
        .rev()
        .find(|entry| entry.renders_html() && entry.base().name() == name && !entry.base().is_hidden_on(operation))
        .copied()
}

/// What resolves the states of `entries`, some of `all`: each of them, or once for a name that an entry of `all` renders
/// as HTML, that entry.
pub(crate) fn resolving<'a>(
    entries: &[&'a dyn EntrySpec],
    all: &[&'a dyn EntrySpec],
    operation: Operation,
) -> Vec<&'a dyn EntrySpec> {
    let mut rendered = BTreeSet::new();
    entries
        .iter()
        .filter_map(|entry| match html_entry(all, entry.base().name(), operation) {
            Some(html) => rendered.insert(html.base().name()).then_some(html),
            None => Some(*entry),
        })
        .collect()
}

/// An action that an infolist shows, of the resource or a URL.
#[derive(Debug)]
pub enum ShownAction {
    /// An action of the resource, by name.
    Named(&'static str),
    /// A URL action.
    Url(Box<UrlActionSpec>),
}

impl ShownAction {
    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        if let Self::Url(action) = self {
            action.list_abilities(list);
        }
    }

    pub(crate) fn name(&self) -> &str {
        match self {
            Self::Named(name) => name,
            Self::Url(action) => &action.name,
        }
    }

    pub(crate) fn on_record<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        record: &ErasedRecord<'_>,
    ) -> BoxFuture<'a, Option<SuffixAction>> {
        let (action, shown) = match self {
            Self::Named(name) => {
                let name = *name;
                return Box::pin(async move { Ok(Some(SuffixAction::Named(name))) });
            }
            Self::Url(action) => (action, action.on_record(record)),
        };
        Box::pin(async move {
            let Some(shown) = shown else {
                return Ok(None);
            };
            let is_visible = action.is_visible_for(user).await?;
            Ok(is_visible.then(|| SuffixAction::Shown(Box::new(shown))))
        })
    }
}

/// What an entry's closures give a record in place of the entry's own props.
#[derive(Default)]
struct OnRecord {
    color: Option<RecordFn<Option<Color>>>,
    icon: Option<RecordFn<Option<Icon>>>,
    tooltip: Option<RecordFn<Option<String>>>,
}

impl OnRecord {
    fn of(&self, record: &ErasedRecord<'_>) -> Option<schema::EntryState> {
        let state = schema::EntryState {
            color: self.color.as_ref().and_then(|color| color.call(record)),
            icon: self.icon.as_ref().and_then(|icon| icon.call(record)),
            tooltip: self.tooltip.as_ref().and_then(|tooltip| tooltip.call(record)),
        };
        (state != schema::EntryState::default()).then_some(state)
    }
}

/// What every entry has: its name, its words, where and to whom it shows, and its place.
pub struct EntryBase {
    name: &'static str,
    site: Site,
    label: Option<Label>,
    hidden_label: bool,
    inline_label: bool,
    hidden_on: Vec<Operation>,
    visible_on: Vec<Operation>,
    visible_for: Option<FieldAbility>,
    visible: Option<RecordFn<bool>>,
    placeholder: Option<Label>,
    helper_text: Option<Label>,
    tooltip: Option<Label>,
    on_record: OnRecord,
    alignment: Option<Alignment>,
    url: Option<RecordFn<Option<String>>>,
    open_url_in_new_tab: bool,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    state: Option<RecordFn<Value>>,
    suffix: Option<ShownAction>,
    translatable: bool,
    // The related model's column that a relationship entry shows.
    related: Option<(TypeId, &'static str)>,
    // Whether an expression over a form's values shows or hides a layout that holds it.
    conditional: bool,
}

impl fmt::Debug for EntryBase {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("EntryBase")
            .field("name", &self.name)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl EntryBase {
    #[track_caller]
    pub(crate) fn new(name: &'static str) -> Self {
        Self {
            name,
            site: Site::here(),
            label: None,
            hidden_label: false,
            inline_label: false,
            hidden_on: Vec::new(),
            visible_on: Vec::new(),
            visible_for: None,
            visible: None,
            placeholder: None,
            helper_text: None,
            tooltip: None,
            on_record: OnRecord::default(),
            alignment: None,
            url: None,
            open_url_in_new_tab: false,
            column_span: Responsive::default(),
            column_start: Responsive::default(),
            column_order: Responsive::default(),
            state: None,
            suffix: None,
            translatable: false,
            related: None,
            conditional: false,
        }
    }

    pub(crate) fn set_translatable(&mut self) {
        self.translatable = true;
    }

    // Whether the entry shows a related record's column that the panel's driver translates.
    pub(super) async fn shows_related_translation(&self) -> bool {
        match self.related {
            Some((model, column)) => translatable::title_locale(model, column).await.is_some(),
            None => false,
        }
    }

    pub(super) fn set_related(&mut self, model: TypeId, column: &'static str) {
        self.related = Some((model, column));
    }

    pub(crate) fn is_translatable(&self) -> bool {
        self.translatable
    }

    #[track_caller]
    pub(crate) fn computed(name: &'static str, state: RecordFn<Value>) -> Self {
        Self {
            state: Some(state),
            ..Self::new(name)
        }
    }

    pub(crate) fn set_name(&mut self, name: &'static str) {
        self.name = name;
    }

    pub(crate) fn set_state(&mut self, state: RecordFn<Value>) {
        self.state = Some(state);
    }

    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    pub(crate) fn site(&self) -> Site {
        self.site
    }

    pub(crate) fn label(&self) -> String {
        self.label
            .as_ref()
            .map_or_else(|| Label::attribute(self.name).text(), Label::text)
    }

    pub(crate) fn set_label(&mut self, label: Label) {
        self.label = Some(label);
    }

    pub(crate) fn hide_label(&mut self) {
        self.hidden_label = true;
    }

    pub(crate) fn set_inline_label(&mut self) {
        self.inline_label = true;
    }

    pub(crate) fn hide_on(&mut self, operation: Operation) {
        push_once(&mut self.hidden_on, operation);
    }

    pub(crate) fn show_on(&mut self, operation: Operation) {
        push_once(&mut self.visible_on, operation);
    }

    pub(crate) fn set_visible_to<U, A, Mk>(&mut self, ability: A)
    where
        U: Send + Sync + 'static,
        A: crate::IntoAbility<U, (), Mk>,
    {
        self.visible_for = Some(FieldAbility::new(ability));
    }

    pub(crate) fn set_visible(&mut self, visible: RecordFn<bool>) {
        self.visible = Some(visible);
    }

    pub(crate) fn set_placeholder(&mut self, placeholder: Label) {
        self.placeholder = Some(placeholder);
    }

    pub(crate) fn set_helper_text(&mut self, text: Label) {
        self.helper_text = Some(text);
    }

    pub(crate) fn set_tooltip(&mut self, tooltip: Label) {
        self.tooltip = Some(tooltip);
    }

    pub(crate) fn set_record_tooltip(&mut self, tooltip: RecordFn<Option<String>>) {
        self.on_record.tooltip = Some(tooltip);
    }

    pub(crate) fn set_record_color(&mut self, color: RecordFn<Option<Color>>) {
        self.on_record.color = Some(color);
    }

    pub(crate) fn set_record_icon(&mut self, icon: RecordFn<Option<Icon>>) {
        self.on_record.icon = Some(icon);
    }

    pub(crate) fn set_alignment(&mut self, alignment: Alignment) {
        self.alignment = Some(alignment);
    }

    pub(crate) fn set_url(&mut self, url: RecordFn<Option<String>>) {
        self.url = Some(url);
    }

    /// What keeps an entry that opens files from linking its value too, as one press can't do both.
    pub(crate) fn link_problem(&self) -> Option<String> {
        let name = self.name();
        self.url
            .is_some()
            .then(|| format!("the `{name}` entry opens its files and links to a URL: remove its `url_with`"))
    }

    pub(crate) fn open_url_in_new_tab(&mut self) {
        self.open_url_in_new_tab = true;
    }

    pub(crate) fn set_column_span(&mut self, span: Responsive<ColumnSpan>) {
        self.column_span = span;
    }

    pub(crate) fn set_column_start(&mut self, start: Responsive<u8>) {
        self.column_start = start;
    }

    pub(crate) fn set_column_order(&mut self, order: Responsive<i16>) {
        self.column_order = order;
    }

    pub(crate) fn set_suffix_action<A: ActionName>(&mut self) {
        self.suffix = Some(ShownAction::Named(A::NAME));
    }

    #[track_caller]
    pub(crate) fn set_suffix_url_action<M>(&mut self, action: UrlAction<M>) {
        let action = action.into_spec();
        assert!(
            action.has_url(),
            "the `{}` entry's suffix action `{}` has no URL: give it one with `url_with`",
            self.name,
            action.name
        );
        self.suffix = Some(ShownAction::Url(Box::new(action)));
    }

    pub(crate) fn is_hidden_on(&self, operation: Operation) -> bool {
        self.hidden_on.contains(&operation) || (!self.visible_on.is_empty() && !self.visible_on.contains(&operation))
    }

    pub(crate) fn hide_with(&mut self, layout: &Visibility) {
        hide_within(&mut self.hidden_on, &mut None, &mut None, layout);
        self.conditional |= layout.visible_when.is_some() || layout.hidden_when.is_some();
    }

    /// Whether a rule of its own, or in a form of its layouts, keeps it from some users or on some records.
    pub(crate) fn is_conditional(&self) -> bool {
        self.conditional || self.visible_for.is_some() || self.visible.is_some()
    }

    pub(crate) async fn is_visible_for(&self, user: Option<&(dyn Any + Send + Sync)>) -> laravel::Result<bool> {
        match &self.visible_for {
            Some(ability) => ability.allows(user).await,
            None => Ok(true),
        }
    }

    pub(crate) fn visible_ability(&self) -> Option<&FieldAbility> {
        self.visible_for.as_ref()
    }

    pub(crate) fn shown_suffix(&self) -> Option<&ShownAction> {
        self.suffix.as_ref()
    }

    pub(crate) fn is_visible_on(&self, record: &ErasedRecord<'_>) -> bool {
        self.visible.as_ref().is_none_or(|visible| visible.call(record))
    }

    pub(crate) fn has_record_check(&self) -> bool {
        self.visible.is_some()
    }

    // A form shows its entries to every user who opens it, so an entry for the View page alone panics.
    #[track_caller]
    pub(crate) fn assert_in_form(&self) {
        assert!(
            self.visible_for.is_none() && self.visible.is_none() && self.suffix.is_none(),
            "the `{}` entry's `visible_for`, `visible_with` and suffix action apply on the View page: put it in the \
             resource's `infolist()`, or hide it from a form with a layout's `visible_for`",
            self.name
        );
        assert!(
            self.on_record.icon.is_none(),
            "the `{}` entry's `icon_with` applies on the View page: put it in the resource's `infolist()`, or name each \
             value's icon with `icons`",
            self.name
        );
    }

    pub(crate) fn value(&self, record: &ErasedRecord<'_>, attributes: &Map<String, Value>) -> Value {
        match &self.state {
            Some(state) => state.call(record),
            None => attributes.get(self.name).cloned().unwrap_or(Value::Null),
        }
    }

    pub(crate) fn url(&self, record: &ErasedRecord<'_>) -> Option<String> {
        self.url
            .as_ref()
            .and_then(|url| url.call(record))
            .filter(|url| is_safe_url(url))
    }

    pub(crate) fn suffix_action<'a>(
        &'a self,
        user: &'a (dyn Any + Send + Sync),
        record: &ErasedRecord<'_>,
    ) -> BoxFuture<'a, Option<SuffixAction>> {
        match &self.suffix {
            Some(action) => action.on_record(user, record),
            None => Box::pin(async { Ok(None) }),
        }
    }

    pub(crate) fn to_schema(&self) -> schema::EntryBase {
        schema::EntryBase {
            name: self.name.into(),
            label: self.label(),
            hidden_label: self.hidden_label,
            inline_label: self.inline_label,
            hidden_on: OPERATIONS
                .into_iter()
                .filter(|operation| self.is_hidden_on(*operation))
                .collect(),
            placeholder: self.placeholder.as_ref().map(Label::text),
            helper_text: self.helper_text.as_ref().map(Label::text),
            tooltip: self.tooltip.as_ref().map(Label::text),
            alignment: self.alignment,
            open_url_in_new_tab: self.open_url_in_new_tab,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            suffix_action: None,
        }
    }
}

fn push_once(operations: &mut Vec<Operation>, operation: Operation) {
    if !operations.contains(&operation) {
        operations.push(operation);
    }
}
