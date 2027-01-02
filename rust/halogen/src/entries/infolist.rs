use std::any::{Any, TypeId};
use std::collections::{BTreeMap, BTreeSet};
use std::marker::PhantomData;
use std::sync::LazyLock;

use serde::Serialize;
use serde_json::{Map, Value};

use super::{
    EntryPeek, EntryRelation, EntryRelationSpec, EntrySpec, ItemReader, ShownAction, SuffixAction, entry_states,
    resolve_states, translate_states,
};
use crate::action::ActionsSpec;
#[cfg(feature = "dev-mcp")]
use crate::dev_mcp::ComponentAbility;
use crate::form::field::FieldAbility;
use crate::form::{IntoComponents, Shown, positions, tuples};
use crate::icon_nodes;
use crate::model_column::RelationValue;
use crate::panel::AbilityList;
use crate::panel_user::PanelUser;
use crate::resource::unseen::Unseen;
use crate::resource::{BoxFuture, ErasedRecord, RecordFn, Related, Resource};
use crate::schema::{self, Operation, Responsive, Visibility};

/// A component of an `Infolist<M>`: an entry, a layout that holds entries, or content such as a
/// [`Callout`](crate::form::Callout).
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a component of an `Infolist<{M}>`",
    label = "an infolist holds entries and layouts of them, such as `TextEntry::new(Post::title)`",
    note = "an infolist shows the record and writes nothing, so it holds no fields"
)]
pub trait InfolistComponent<M>: Send + Sync + 'static {
    /// The component without its model, as the panel reads it.
    fn into_spec(self: Box<Self>) -> Box<dyn InfolistComponentSpec>;
}

impl<M: 'static> InfolistComponent<M> for Box<dyn InfolistComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn InfolistComponentSpec> {
        (*self).into_spec()
    }
}

/// What the panel reads of a component of an infolist: an entry, or a layout that holds entries.
pub trait InfolistComponentSpec: Send + Sync + 'static {
    /// The entry's or layout's schema.
    fn to_schema(&self) -> schema::Component;

    /// The component as one user may see it on one record, by their `access`: an entry with its
    /// suffix action, or a layout with what it keeps of its components and a section's header
    /// actions. `None` when it hides the component, or every component of a layout.
    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component>;

    /// The layouts in the component, the component itself included, which `visible_for`,
    /// `visible_with` and a section's header actions apply to.
    fn layouts(&self) -> Vec<InfolistLayout<'_>> {
        Vec::new()
    }

    /// Hides the component wherever `layout`, the visibility of a layout that holds it, hides that
    /// layout.
    fn hide_with(&mut self, layout: &Visibility);

    /// Gives the component's relationship entries the names and values of their relations.
    ///
    /// # Panics
    ///
    /// When `relations` miss a relationship entry's relation, which `#[halogen::resource]` reads from
    /// its path in `infolist()`, so that the panel fails to boot.
    fn bind_relations(&mut self, relations: &[EntryRelationSpec]);

    /// The entries the component shows: the entry itself, or a layout's entries.
    fn entries(&self) -> Vec<InfolistEntry<'_>>;
}

/// An entry of an infolist, with the key of the lazy section that loads its state, if any.
pub struct InfolistEntry<'a> {
    /// The key of the innermost lazy section that holds the entry. `None` when the View page
    /// receives the entry's state with the record.
    pub lazy: Option<&'a str>,
    /// The entry.
    pub entry: &'a dyn EntrySpec,
}

impl std::fmt::Debug for InfolistEntry<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("InfolistEntry").finish_non_exhaustive()
    }
}

/// A layout of an infolist, which [`InfolistComponent::layouts`] gives: where it shows, the names of
/// the entries it holds, which it hides with it, and a section's heading and header actions.
pub struct InfolistLayout<'a> {
    shown: &'a Shown,
    entries: Vec<&'static str>,
    header: Option<(&'a str, &'a [ShownAction])>,
    // Whether the record decides if it shows, which a place without one can't ask, and whether it shows form actions.
    pub(super) asks_record: bool,
    pub(super) has_form_actions: bool,
}

impl<'a> InfolistLayout<'a> {
    pub(crate) fn new(
        shown: &'a Shown,
        entries: Vec<InfolistEntry<'a>>,
        header: Option<(&'a str, &'a [ShownAction])>,
    ) -> Self {
        Self {
            shown,
            entries: entries.into_iter().map(|shown| shown.entry.base().name()).collect(),
            header,
            asks_record: false,
            has_form_actions: false,
        }
    }

    // A callout, a text or another component without entries.
    pub(crate) fn content(shown: &'a Shown, has_form_actions: bool) -> Self {
        Self {
            asks_record: shown.visible_with.is_some(),
            has_form_actions,
            ..Self::new(shown, Vec::new(), None)
        }
    }
}

impl std::fmt::Debug for InfolistLayout<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("InfolistLayout")
            .field("entries", &self.entries)
            .finish_non_exhaustive()
    }
}

impl<E: EntrySpec> InfolistComponentSpec for E {
    fn to_schema(&self) -> schema::Component {
        self.to_builtin()
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        let name = self.base().name();
        if access.is_hidden(name) {
            return None;
        }
        let mut component = self.to_builtin_for(access.items(name));
        if let Some(action) = access.actions.get(name) {
            let action = serde_json::to_value(action).unwrap_or(Value::Null);
            component.props.insert("suffixAction".into(), action);
        }
        Some(component)
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.base_mut().hide_with(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelationSpec]) {
        self.bind(relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_>> {
        vec![InfolistEntry {
            lazy: None,
            entry: self,
        }]
    }
}

/// What the View page of the model `M` shows of a record: entries, laid out in sections, grids,
/// groups, fieldsets and tabs. Without one, the View page shows each field of the form read-only.
///
/// ```ignore
/// Infolist::new().components((
///     TextEntry::new(Post::title),
///     TextEntry::new(Post::fee).money("VND").visible_for(PostPolicy::view_fee),
///     Section::new("Activity").lazy().schema([TextEntry::computed("comments", |post: &Post| post.comment_count())]),
/// ))
/// ```
///
/// The page receives the states of its entries with the record, except a lazy section's, which it
/// loads once the section shows (see [`Section::lazy`](crate::form::Section::lazy)). An entry that
/// its `visible_for` or `visible` hides from the user or the record is left out of both the page's
/// infolist and its states (see [`InfolistAccess`]).
///
/// A relationship entry, as in `TextEntry::relationship(Post::user, User::name)`, shows a relation
/// that the page loads with the record. Its relation's name comes from its path in the `infolist()`
/// of a `#[halogen::resource]`, which builds the infolist with [`with_relations`](Self::with_relations).
pub struct Infolist<M> {
    pub(crate) spec: InfolistSpec,
    model: PhantomData<fn() -> M>,
}

/// What the panel reads of an infolist.
pub struct InfolistSpec {
    columns: Responsive<u8>,
    relations: Vec<EntryRelationSpec>,
    components: Vec<Box<dyn InfolistComponentSpec>>,
}

impl<M> From<Infolist<M>> for InfolistSpec {
    fn from(infolist: Infolist<M>) -> Self {
        infolist.spec
    }
}

impl std::fmt::Debug for InfolistSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("InfolistSpec").finish_non_exhaustive()
    }
}

impl<M> std::fmt::Debug for Infolist<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Infolist").finish_non_exhaustive()
    }
}

/// What a peek shows of an infolist: its schema, the names of its entries, and the keys of the lazy
/// sections that load some of them.
pub(crate) struct PeekedInfolist<'a> {
    pub(crate) schema: schema::Infolist,
    pub(crate) sections: BTreeSet<&'a str>,
    entries: BTreeSet<&'static str>,
}

impl PeekedInfolist<'_> {
    /// Adds to `states` what `values`, a record's, and `urls` hold of the peek's entries.
    pub(crate) fn add_states(
        &self,
        states: &mut schema::EntryStates,
        values: Map<String, Value>,
        urls: BTreeMap<String, String>,
    ) {
        for (name, value) in values {
            match value {
                Value::Object(mut beside)
                    if [
                        schema::RECORD_LOCALES,
                        schema::MAX_VALUES,
                        schema::CURRENCIES,
                        schema::ENTRY_STATES,
                    ]
                    .contains(&name.as_str()) =>
                {
                    beside.retain(|entry, _| self.entries.contains(entry.as_str()));
                    if let Some(kept) = states.values.get_mut(&name).and_then(Value::as_object_mut) {
                        kept.extend(beside);
                    } else if !beside.is_empty() {
                        states.values.insert(name, Value::Object(beside));
                    }
                }
                value if self.entries.contains(name.as_str()) => {
                    states.values.insert(name, value);
                }
                _ => {}
            }
        }
        let urls = urls
            .into_iter()
            .filter(|(name, _)| self.entries.contains(name.as_str()));
        states.urls.extend(urls);
    }
}

/// What one user may see of an infolist, on one record or on every record: the entries and layouts that their
/// `visible_for` and `visible_with` hide, with the entries of those layouts, and on a record, the
/// entries' suffix actions and the sections' header actions with their states.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct InfolistAccess {
    // The entries hidden whole. Those of a repeatable entry's items are their own access's.
    #[serde(skip_serializing_if = "Unseen::is_empty")]
    hidden: Unseen,
    // Each with its layout's position in the infolist, by which a resource's `SchemaAnswer` names it.
    #[serde(skip_serializing_if = "Vec::is_empty", serialize_with = "positions")]
    denied: Vec<(usize, FieldAbility)>,
    #[serde(skip_serializing_if = "Vec::is_empty", serialize_with = "positions")]
    rejected: Vec<(usize, RecordFn<bool>)>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    actions: BTreeMap<&'static str, schema::EntryAction>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    header_actions: BTreeMap<String, schema::EntryAction>,
    // What the user may see of each repeatable entry's items, by the entry's name, where it hides some of it.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    items: BTreeMap<&'static str, InfolistAccess>,
    // The entries that show a related record's column which the panel's driver translates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    translated: Vec<&'static str>,
}

impl InfolistAccess {
    pub(crate) fn hiding(hidden: Unseen) -> Self {
        Self {
            hidden,
            ..Self::default()
        }
    }

    /// Whether the page leaves out the entry named `entry`, with its value.
    pub fn is_hidden(&self, entry: &str) -> bool {
        self.hidden.hides(entry)
    }

    pub(crate) fn hides(&self, shown: &Shown) -> bool {
        shown
            .visible_for
            .as_ref()
            .is_some_and(|ability| self.denied.iter().any(|(_, denied)| denied == ability))
            || shown
                .visible_with
                .as_ref()
                .is_some_and(|check| self.rejected.iter().any(|(_, rejected)| rejected == check))
    }

    // The same access to every entry, whose suffix actions and sections' header actions a peek leaves out.
    fn without_actions(&self) -> Self {
        Self {
            actions: BTreeMap::new(),
            header_actions: BTreeMap::new(),
            ..self.clone()
        }
    }

    pub(crate) fn header_action(&self, action: &str) -> Option<&schema::EntryAction> {
        self.header_actions.get(action)
    }

    pub(crate) fn items(&self, entry: &str) -> &Self {
        static ANYTHING: LazyLock<InfolistAccess> = LazyLock::new(InfolistAccess::default);
        self.items.get(entry).unwrap_or(&ANYTHING)
    }

    // Hides what the `visible_with` of `components` hides on `record`.
    pub(crate) fn reject(&mut self, components: &[Box<dyn InfolistComponentSpec>], record: &ErasedRecord<'_>) {
        for (position, layout) in layouts_of(components).enumerate() {
            let Some(check) = &layout.shown.visible_with else {
                continue;
            };
            if !self.hides(layout.shown) && !check.call(record) {
                self.rejected.push((position, check.clone()));
                self.hide(&layout);
            }
        }
        for shown in entries_of(components) {
            let base = shown.entry.base();
            if !self.is_hidden(base.name()) && !base.is_visible_on(record) {
                self.hidden.hide(base.name());
            }
        }
    }

    fn hide(&mut self, layout: &InfolistLayout<'_>) {
        for entry in &layout.entries {
            self.hidden.hide(entry);
        }
    }

    // Two repeatable entries of one name share their states, so each hides what the other does.
    fn join(&mut self, other: Self) {
        self.hidden.add(other.hidden);
        self.denied.extend(other.denied);
        for (name, items) in other.items {
            self.items.entry(name).or_default().join(items);
        }
    }
}

fn entries_of(components: &[Box<dyn InfolistComponentSpec>]) -> impl Iterator<Item = InfolistEntry<'_>> {
    components.iter().flat_map(|component| component.entries())
}

// The items of a repeatable entry hold their own values, by entry name.
fn named_icons<'v>(
    components: &[Box<dyn InfolistComponentSpec>],
    values: &'v Map<String, Value>,
    names: &mut Vec<&'v str>,
) {
    let states = values.get(schema::ENTRY_STATES).and_then(Value::as_object);
    let states = states.into_iter().flat_map(Map::values);
    names.extend(states.filter_map(|state| state.get("icon")?.as_str()));
    for shown in entries_of(components) {
        let Some(value) = values.get(shown.entry.base().name()) else {
            continue;
        };
        if shown.entry.names_icon() {
            names.extend(icon_nodes::names_in(value));
        }
        let items = shown.entry.items();
        if items.is_empty() {
            continue;
        }
        for item in value.as_array().into_iter().flatten() {
            if let Some(values) = item.get("values").and_then(Value::as_object) {
                named_icons(items, values, names);
            }
        }
    }
}

pub(super) fn layouts_of(components: &[Box<dyn InfolistComponentSpec>]) -> impl Iterator<Item = InfolistLayout<'_>> {
    components.iter().flat_map(|component| component.layouts())
}

fn computed_paths_of(components: &[Box<dyn InfolistComponentSpec>]) -> Vec<Vec<&'static str>> {
    let mut paths = Vec::new();
    for shown in entries_of(components) {
        let name = shown.entry.base().name();
        if shown.entry.computes(name) {
            paths.push(vec![name]);
        }
        for mut path in computed_paths_of(shown.entry.items()) {
            path.insert(0, name);
            paths.push(path);
        }
    }
    paths
}

// Leaves out of `values`, what a program reads of `record` in place of the page's states, what a `visible_with` refuses
// there. `attributes` is the record as its model serializes it.
pub(super) fn leave_out_rejected(
    components: &[Box<dyn InfolistComponentSpec>],
    record: &ErasedRecord<'_>,
    attributes: &Map<String, Value>,
    values: &mut Map<String, Value>,
) -> laravel::Result<()> {
    let mut access = InfolistAccess::default();
    access.reject(components, record);
    values.retain(|name, _| !access.is_hidden(name));
    for shown in entries_of(components) {
        if let Some(value) = values.get_mut(shown.entry.base().name()) {
            shown.entry.leave_out_rejected(attributes, value)?;
        }
    }
    Ok(())
}

// Leaves out of `values` each name that a `visible_with` may refuse, without a record to ask it about.
pub(super) fn leave_out_rejectable(components: &[Box<dyn InfolistComponentSpec>], values: &mut Map<String, Value>) {
    for layout in layouts_of(components).filter(|layout| layout.shown.visible_with.is_some()) {
        values.retain(|name, _| !layout.entries.contains(&name.as_str()));
    }
    for shown in entries_of(components) {
        let base = shown.entry.base();
        if base.has_record_check() {
            values.remove(base.name());
        }
        let items = values.get_mut(base.name()).and_then(Value::as_array_mut);
        for item in items.into_iter().flatten().filter_map(Value::as_object_mut) {
            leave_out_rejectable(shown.entry.items(), item);
        }
    }
}

fn access_of<'a>(
    components: &'a [Box<dyn InfolistComponentSpec>],
    user: Option<&'a (dyn Any + Send + Sync)>,
) -> BoxFuture<'a, InfolistAccess> {
    Box::pin(async move {
        let mut access = InfolistAccess::default();
        for (position, layout) in layouts_of(components).enumerate() {
            let Some(ability) = &layout.shown.visible_for else {
                continue;
            };
            if !ability.allows(user).await? {
                access.denied.push((position, ability.clone()));
                access.hide(&layout);
            }
        }
        for shown in entries_of(components) {
            let name = shown.entry.base().name();
            if access.is_hidden(name) {
                continue;
            }
            if !shown.entry.base().is_visible_for(user).await? {
                access.hidden.hide(name);
                continue;
            }
            let items = access_of(shown.entry.items(), user).await?;
            if items != InfolistAccess::default() {
                access.items.entry(name).or_default().join(items);
            }
        }
        Ok(access)
    })
}

impl<M: 'static> Infolist<M> {
    /// An infolist with no entries.
    pub fn new() -> Self {
        Self {
            spec: InfolistSpec {
                columns: schema::Columns::from(4).into_responsive(),
                relations: Vec::new(),
                components: Vec::new(),
            },
            model: PhantomData,
        }
    }

    /// An infolist whose relationship entries show `relations`.
    pub fn with_relations(relations: impl IntoIterator<Item = EntryRelation<M>>) -> Self {
        let mut infolist = Self::new();
        infolist.spec.relations = relations.into_iter().map(Into::into).collect();
        infolist
    }

    /// Adds components after the ones the infolist already has. Pass a tuple of up to 32 to mix
    /// component types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a relationship entry's relation has no name, because the infolist isn't a
    /// `#[halogen::resource]`'s, or its `infolist()` doesn't write the relation as a path.
    pub fn components(mut self, components: impl IntoComponents<dyn InfolistComponent<M>>) -> Self {
        for mut component in components.into_components() {
            component.bind_relations(&self.spec.relations);
            self.spec.components.push(component);
        }
        self
    }

    /// Sets the columns that the infolist lays its components out in, as
    /// [`Form::columns`](crate::form::Form::columns) does. A short fact, such as a text, an icon or a progress
    /// bar, takes one of them unless it sets its `column_span`. Rich text, a list, clamped text, code, key-value
    /// pairs, repeated records and a layout take the whole row.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// The infolist's schema, with every entry.
    pub fn to_schema(&self) -> schema::Infolist {
        self.spec.to_schema()
    }
}

impl InfolistSpec {
    /// The infolist's schema, with every entry.
    pub fn to_schema(&self) -> schema::Infolist {
        schema::Infolist {
            columns: self.columns,
            components: self.components.iter().map(|component| component.to_schema()).collect(),
            locales: self.locales(),
        }
    }

    /// What keeps its entries, as their setters left them, from showing, which the boot of the
    /// resource that holds the infolist reports.
    pub(crate) fn problems(&self) -> Vec<String> {
        let mut problems: Vec<String> = self
            .all_entries()
            .flat_map(|shown| shown.entry.placed_problems())
            .collect();
        let mut trends = BTreeSet::new();
        for shown in self.all_entries().filter(|shown| shown.entry.trend().is_some()) {
            let name = shown.entry.base().name();
            if !trends.insert(name) {
                problems.push(shown.entry.base().site().of(format!(
                    "the infolist has two sparklines of `{name}`: keep one, or give the other a name and its numbers \
                     with `SparklineEntry::loaded`"
                )));
            }
        }
        let mut names = BTreeSet::new();
        let mut shared = BTreeSet::new();
        for name in self.all_entries().map(|shown| shown.entry.base().name()) {
            if !names.insert(name) {
                shared.insert(name);
            }
        }
        problems.extend(
            self.all_entries()
                .filter(|shown| shown.entry.opens_files() && shared.contains(shown.entry.base().name()))
                .map(|shown| {
                    let name = shown.entry.base().name();
                    shown.entry.base().site().of(format!(
                        "the infolist has two entries of `{name}`, one of which opens its files: keep one"
                    ))
                }),
        );
        if self.all_layouts().any(|layout| layout.has_form_actions) {
            problems.push(
                "the infolist has a callout with form actions, which run beside a form's fields: show a record action \
                 with an entry's `suffix_action`"
                    .into(),
            );
        }
        problems
    }

    /// What it can't show outside the View page, as `place` is.
    pub(crate) fn page_problems(&self, place: &str) -> Vec<String> {
        let files = self
            .all_entries()
            .filter(|shown| shown.entry.opens_files())
            .map(|shown| {
                let name = shown.entry.base().name();
                shown.entry.base().site().of(format!(
                    "{place} opens the files of its `{name}` entry: open them on the View page"
                ))
            });
        let conditions = self.all_layouts().any(|layout| layout.asks_record).then(|| {
            format!(
                "{place} has a component with `visible_with`, `visible_when` or `hidden_when`, which read the record \
                 of a View page: show it in the resource's `infolist()`"
            )
        });
        files.chain(conditions).collect()
    }

    /// What keeps its suffix and header actions from running: each names a record action of the
    /// resource, which `runs` knows by name.
    pub(crate) fn action_problems(&self, runs: impl Fn(&str) -> bool) -> Vec<String> {
        let unknown = |action: &ShownAction| match action {
            ShownAction::Named(name) if !runs(name) => Some(*name),
            _ => None,
        };
        let entries = self.all_entries().filter_map(|shown| {
            let base = shown.entry.base();
            let action = base.shown_suffix().and_then(unknown)?;
            Some(base.site().of(unknown_action(
                &format!("the `{}` entry's suffix action", base.name()),
                action,
            )))
        });
        let layouts = self
            .all_layouts()
            .filter_map(|layout| layout.header)
            .flat_map(|(heading, header)| {
                header
                    .iter()
                    .filter_map(unknown)
                    .map(move |action| unknown_action(&format!("the `{heading}` section's header action"), action))
            });
        entries.chain(layouts).collect()
    }

    /// The infolist as one user may see it on one record, by their `access`: without the entries and
    /// layouts that it hides, and without a layout that it empties, with the suffix actions of the
    /// entries and the header actions of the sections that it keeps.
    pub fn to_schema_for(&self, access: &InfolistAccess) -> schema::Infolist {
        schema::Infolist {
            columns: self.columns,
            components: self
                .components
                .iter()
                .filter_map(|component| component.to_schema_for(access))
                .collect(),
            locales: if access.translated.iter().any(|entry| !access.is_hidden(entry)) {
                crate::form::translatable::current()
            } else {
                self.locales()
            },
        }
    }

    /// What a peek shows of the infolist by `access`, the user's on the record: the entries that `chosen`
    /// names, in their order and out of their layouts, or else those outside the lazy sections.
    pub(crate) fn peeked(&self, access: &InfolistAccess, chosen: Option<&[String]>) -> PeekedInfolist<'_> {
        let mut access = access.without_actions();
        let Some(chosen) = chosen else {
            for shown in self.all_entries().filter(|shown| shown.lazy.is_some()) {
                access.hidden.hide(shown.entry.base().name());
            }
            let entries = self.all_entries().filter(|shown| shown.lazy.is_none());
            return PeekedInfolist {
                entries: entries.map(|shown| shown.entry.base().name()).collect(),
                sections: BTreeSet::new(),
                schema: schema::Infolist {
                    locales: None,
                    ..self.to_schema_for(&access)
                },
            };
        };
        let mut shown: Vec<InfolistEntry<'_>> = Vec::new();
        for name in chosen {
            let known = shown.iter().any(|shown| shown.entry.base().name() == name);
            if !known && !access.is_hidden(name) {
                shown.extend(self.all_entries().find(|shown| shown.entry.base().name() == name));
            }
        }
        PeekedInfolist {
            entries: shown.iter().map(|shown| shown.entry.base().name()).collect(),
            sections: shown.iter().filter_map(|shown| shown.lazy).collect(),
            schema: schema::Infolist {
                columns: schema::Columns::from(1).into_responsive(),
                components: shown
                    .iter()
                    .map(|shown| shown.entry.to_builtin_for(access.items(shown.entry.base().name())))
                    .collect(),
                locales: None,
            },
        }
    }

    fn locales(&self) -> Option<schema::FormLocales> {
        self.translatable_entries()
            .next()
            .and_then(|_| crate::form::translatable::current())
    }

    /// The names of the entries that show a translatable column in the request's content locale.
    pub(crate) fn translatable_entries(&self) -> impl Iterator<Item = &'static str> {
        self.all_entries()
            .filter(|shown| shown.entry.base().is_translatable())
            .map(|shown| shown.entry.base().name())
    }

    /// The keys of the lazy sections that one user may see, by their `access`.
    pub fn lazy_sections(&self, access: &InfolistAccess) -> Vec<String> {
        let shown = self.to_schema_for(access);
        shown.lazy_sections().into_iter().map(str::to_owned).collect()
    }

    /// What `user`, or a guest when `user` is `None`, may see of the infolist on every record, as the
    /// pages without a record receive it: the entries and layouts that their `visible_for` hides,
    /// with the entries of those layouts. A `visible_with` closure needs a record, so this leaves
    /// its entry or layout in.
    ///
    /// # Errors
    ///
    /// When a policy method fails, or checks another user type than the panel's.
    pub async fn access<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<InfolistAccess> {
        let user = user.map(|user| -> &(dyn Any + Send + Sync) { user });
        let mut access = access_of(&self.components, user).await?;
        for shown in self.all_entries() {
            let base = shown.entry.base();
            if base.shows_related_translation().await {
                access.translated.push(base.name());
            }
        }
        Ok(access)
    }

    /// What `user`, or a guest when `user` is `None`, may see of the infolist on `record`: the entries
    /// and layouts that their `visible_for` or `visible_with` hide, without the suffix and header
    /// actions of the others, as an action's modal, a lazy section and a guest's View page receive
    /// it.
    ///
    /// # Errors
    ///
    /// When a policy method fails, or checks another user type than the panel's.
    pub async fn access_to<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        record: &ErasedRecord<'_>,
    ) -> laravel::Result<InfolistAccess> {
        let mut access = self.access(user).await?;
        access.reject(&self.components, record);
        Ok(access)
    }

    /// What `user` may see of the infolist on `record`: the entries and layouts that their
    /// `visible_for` or `visible_with` hide, and the suffix actions of the other entries and the
    /// header actions of the other sections, as `record` offers them to the user. An entry's
    /// [`suffix_action`](super::TextEntry::suffix_action) and a section's
    /// [`InfolistActions`](super::InfolistActions) are the actions of their names among `actions`, the places of the
    /// resource's record actions, such as its rows' and its View page's header's, whichever has
    /// them first. Their states carry `version`, the entity tag of the record's version, when the action
    /// requires it, as a row's and the header's do.
    ///
    /// # Errors
    ///
    /// When a policy method or an action's `authorize` fails, and a `500` when no place of
    /// `actions` has a suffix or header action.
    pub async fn access_on<U: Clone + Send + Sync + 'static>(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        actions: &[&ActionsSpec<U>],
        version: Option<&str>,
    ) -> laravel::Result<InfolistAccess> {
        let mut access = self.access_to(Some(user), record).await?;
        let mut places = Places::new(user, record, actions, version);
        for shown in self.all_entries() {
            let name = shown.entry.base().name();
            if access.is_hidden(name) {
                continue;
            }
            let found = places
                .resolve(shown.entry.base().suffix_action(user, record).await?, || {
                    format!("the `{name}` entry's suffix action")
                })
                .await?;
            if let Some(action) = found {
                access.actions.insert(name, action);
            }
        }
        for layout in self.all_layouts() {
            let Some((heading, header)) = layout.header else {
                continue;
            };
            if access.hides(layout.shown) {
                continue;
            }
            for action in header.iter() {
                let found = places
                    .resolve(action.on_record(user, record).await?, || {
                        format!("the `{heading}` section's header action")
                    })
                    .await?;
                if let Some(found) = found {
                    access.header_actions.insert(action.name().to_owned(), found);
                }
            }
        }
        Ok(access)
    }

    /// What the View page receives with `record`: the states of the entries it shows outside lazy
    /// sections, without those that `access` hides. `attributes` is the record as its model
    /// serializes it, and `record` holds the relations that the relationship entries show.
    ///
    /// # Errors
    ///
    /// When a repeatable entry holds more items than it processes, which is a `413`, or a disk
    /// can't give an image's URL.
    pub async fn entry_states(
        &self,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(None, record, attributes, access).await
    }

    /// The states of the entries of the lazy section whose key is `section`, which the View page
    /// loads once the section shows, without those that `access` hides.
    ///
    /// # Errors
    ///
    /// As [`entry_states`](Self::entry_states).
    pub async fn lazy_entry_states(
        &self,
        section: &str,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(Some(section), record, attributes, access).await
    }

    /// Whether an entry shows `relation`, a relation method of the model, among those that the View
    /// page receives with the record, or with `section` when it is the key of a lazy section. The page
    /// loads the relation for them.
    pub fn shows_relation<R: 'static>(&self, _relation: R, section: Option<&str>) -> bool {
        let relation = Some(TypeId::of::<R>());
        self.all_entries()
            .any(|shown| shown.lazy == section && shown.entry.relation() == relation)
    }

    /// Whether an entry shows `value` of `relation`, such as the count of its records, among those
    /// that the View page receives with the record, or with `section` when it is the key of a lazy
    /// section. The page's query computes it with the record.
    pub fn shows_aggregate<R: 'static>(&self, _relation: R, value: RelationValue, section: Option<&str>) -> bool {
        let aggregate = Some((TypeId::of::<R>(), value));
        self.all_entries()
            .any(|shown| shown.lazy == section && shown.entry.aggregate() == aggregate)
    }

    /// `records` with the values of the sparkline entries that the View page receives with a record, or
    /// with `section` when it is the key of a lazy section, over the related records that the resources
    /// in `related` let `user` reach, and whether the user may view the records of each. One query
    /// reads an entry's values for all of `records`.
    ///
    /// # Errors
    ///
    /// When a policy or a query fails.
    pub async fn with_trends<'r, U: PanelUser>(
        &self,
        records: Vec<ErasedRecord<'r>>,
        section: Option<&str>,
        user: Option<&U>,
        related: Related<'_, U>,
    ) -> laravel::Result<(Vec<ErasedRecord<'r>>, bool)> {
        let mut found = vec![Map::new(); records.len()];
        let mut is_loaded = true;
        for shown in self.all_entries().filter(|shown| shown.lazy == section) {
            let Some(trend) = shown.entry.trend() else {
                continue;
            };
            let resource = related.iter().find(|(relation, _)| *relation == trend.relation());
            let authorization = resource.map(|(_, resource)| resource.authorization());
            let values = match authorization {
                Some(authorization) if !authorization.can_view_any(user).await? => {
                    is_loaded = false;
                    continue;
                }
                Some(authorization) => trend.values(&records, |query| authorization.scope(user, query)).await?,
                None => trend.values(&records, |query| query).await?,
            };
            for (found, values) in found.iter_mut().zip(values) {
                found.insert(shown.entry.base().name().to_owned(), values);
            }
        }
        let records = records.into_iter().zip(found);
        Ok((
            records.map(|(record, trends)| record.with_trends(trends)).collect(),
            is_loaded,
        ))
    }

    /// `record` as [`with_trends`](Self::with_trends) gives it, with the URL of the peek of each entry
    /// that shows a related record which `user` may view, and whether they may view each of those whose private files
    /// a repeatable entry shows, which asks the policy of a related resource once for each.
    ///
    /// # Errors
    ///
    /// As [`with_trends`](Self::with_trends).
    pub async fn with_related_states<'r, U: PanelUser>(
        &self,
        record: ErasedRecord<'r>,
        section: Option<&str>,
        user: Option<&U>,
        related: Related<'_, U>,
    ) -> laravel::Result<ErasedRecord<'r>> {
        let (mut records, _) = self.with_trends(vec![record], section, user, related).await?;
        let record = records.remove(0);
        let peeks = self.peeks_of(&record, section, user, related).await?;
        let item_files = self.item_files_of(&record, section, user, related).await?;
        Ok(record.with_peeks(peeks).with_item_files(item_files))
    }

    // Those of an entry whose related records have no resource in the panel show as the record's own.
    async fn item_files_of<U: PanelUser>(
        &self,
        record: &ErasedRecord<'_>,
        section: Option<&str>,
        user: Option<&U>,
        related: Related<'_, U>,
    ) -> laravel::Result<BTreeMap<&'static str, Vec<bool>>> {
        let mut item_files = BTreeMap::new();
        for shown in self.all_entries().filter(|shown| shown.lazy == section) {
            let (entry, name) = (shown.entry, shown.entry.base().name());
            if entry.relation().is_none() || !entry.has_private_files() {
                continue;
            }
            if let Some((_, resource)) = related.iter().find(|(relation, _)| *relation == name) {
                let reader = RelatedReader {
                    resource: *resource,
                    user,
                };
                item_files.insert(name, entry.viewable_items(record, &reader).await?);
            }
        }
        Ok(item_files)
    }

    async fn peeks_of<U: PanelUser>(
        &self,
        record: &ErasedRecord<'_>,
        section: Option<&str>,
        user: Option<&U>,
        related: Related<'_, U>,
    ) -> laravel::Result<BTreeMap<&'static str, String>> {
        let mut peeks = BTreeMap::new();
        let Some(user) = user else {
            return Ok(peeks);
        };
        for (name, relation, peek) in self
            .peeks()
            .filter(|(shown, ..)| shown.lazy == section)
            .map(|(shown, relation, peek)| (shown.entry.base().name(), relation, peek))
        {
            let resource = related
                .iter()
                .find(|(known, _)| *known == relation)
                .map(|(_, resource)| resource);
            let Some((resource, infolist)) =
                resource.and_then(|resource| Some((resource, resource.schema().infolist()?)))
            else {
                continue;
            };
            let key = peek.related_value(record, resource.identity().record_key_name());
            if key.is_null() {
                continue;
            }
            if let Some(Some(page)) = resource.reads().peek_links(user, &[key]).await?.pop() {
                peeks.insert(name, peek.spec.url(&page, infolist));
            }
        }
        Ok(peeks)
    }

    /// The entries that peek at their related record, each with its relation's name.
    pub(crate) fn peeks(&self) -> impl Iterator<Item = (InfolistEntry<'_>, &'static str, &EntryPeek)> {
        self.all_entries().filter_map(|shown| {
            let (entry, name) = (shown.entry, shown.entry.base().name());
            let (relation, _) = name.split_once("__")?;
            Some((shown, relation, entry.peek()?))
        })
    }

    /// Lists in `list` the `visible_for` of the infolist's layouts, entries and URL actions.
    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        for layout in self.all_layouts() {
            list.field(layout.shown.visible_for.as_ref());
            for action in layout.header.into_iter().flat_map(|(_, actions)| actions) {
                action.list_abilities(list);
            }
        }
        for shown in self.all_entries() {
            let base = shown.entry.base();
            list.field(base.visible_ability());
            if let Some(action) = base.shown_suffix() {
                action.list_abilities(list);
            }
        }
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn abilities(&self) -> Vec<ComponentAbility> {
        let layouts = self.all_layouts().flat_map(|layout| {
            let ability = layout.shown.visible_for.as_ref().and_then(FieldAbility::ability);
            layout.entries.into_iter().map(move |name| (name, ability))
        });
        let entries = self.all_entries().map(|shown| {
            let base = shown.entry.base();
            (base.name(), base.visible_ability().and_then(FieldAbility::ability))
        });
        layouts
            .chain(entries)
            .filter_map(|(name, ability)| Some(ComponentAbility::entry(name, ability?)))
            .collect()
    }

    // The names that the entries compute, each behind those of the repeatable entries that hold it, as in
    // `["speakers", "email"]`.
    pub(crate) fn computed_paths(&self) -> Vec<Vec<&'static str>> {
        computed_paths_of(&self.components)
    }

    /// Leaves out of `values`, what a program reads of `record` in place of the page's states, what a
    /// `visible_with` refuses there, of a list's items too. `attributes` is the record as its model
    /// serializes it.
    pub(crate) fn leave_out_rejected(
        &self,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        values: &mut Map<String, Value>,
    ) -> laravel::Result<()> {
        leave_out_rejected(&self.components, record, attributes, values)
    }

    /// Leaves out of `values` each name that a `visible_with` may refuse, for a record that has no
    /// answer to one.
    pub(crate) fn leave_out_rejectable(&self, values: &mut Map<String, Value>) {
        leave_out_rejectable(&self.components, values);
    }

    /// Whether a `visible_with` decides on which records an entry or a layout shows.
    pub(crate) fn has_record_checks(&self) -> bool {
        self.all_layouts().any(|layout| layout.shown.visible_with.is_some())
            || self.all_entries().any(|shown| shown.entry.base().has_record_check())
    }

    /// Whether an entry shows files by signed URLs.
    pub(crate) fn has_private_files(&self) -> bool {
        self.all_entries().any(|shown| shown.entry.has_private_files())
    }

    /// The drawings of the icons that `values`, a record's by entry name, name in the icon entries, and of those that the
    /// entries have on the record.
    pub(crate) fn value_icons(&self, values: &Map<String, Value>) -> schema::IconNodes {
        let mut names = Vec::new();
        named_icons(&self.components, values, &mut names);
        icon_nodes::of_names(names)
    }

    /// Whether a layout of the entry `name` keeps it from some users or on some records.
    pub(crate) fn is_conditional(&self, name: &str) -> bool {
        self.all_layouts().any(|layout| {
            (layout.shown.visible_for.is_some() || layout.shown.visible_with.is_some())
                && layout.entries.contains(&name)
        })
    }

    pub(crate) fn all_entries(&self) -> impl Iterator<Item = InfolistEntry<'_>> {
        entries_of(&self.components)
    }

    fn all_layouts(&self) -> impl Iterator<Item = InfolistLayout<'_>> {
        layouts_of(&self.components)
    }

    async fn states_of(
        &self,
        lazy: Option<&str>,
        record: &ErasedRecord<'_>,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        let all: Vec<_> = self.all_entries().map(|shown| shown.entry).collect();
        let entries: Vec<_> = self
            .all_entries()
            .filter(|shown| shown.lazy == lazy)
            .map(|shown| shown.entry)
            .collect();
        let mut states = entry_states(&entries, &all, Operation::View, record, attributes, access)?;
        translate_states(all.iter().copied(), record, &mut states).await?;
        resolve_states(&entries, &all, &mut states, record).await?;
        states.icon_nodes = self.value_icons(&states.values);
        Ok(states)
    }
}

struct RelatedReader<'a, U> {
    resource: &'a dyn Resource<U>,
    user: Option<&'a U>,
}

impl<U: PanelUser> ItemReader for RelatedReader<'_, U> {
    fn can_view<'a>(&'a self, item: &'a ErasedRecord<'a>) -> BoxFuture<'a, bool> {
        self.resource.authorization().can_view(self.user, item)
    }
}

struct Places<'a, U> {
    user: &'a U,
    record: &'a ErasedRecord<'a>,
    places: &'a [&'a ActionsSpec<U>],
    version: Option<&'a str>,
    found: BTreeMap<&'static str, Option<schema::EntryAction>>,
}

impl<'a, U: Clone + Send + Sync + 'static> Places<'a, U> {
    fn new(
        user: &'a U,
        record: &'a ErasedRecord<'a>,
        places: &'a [&'a ActionsSpec<U>],
        version: Option<&'a str>,
    ) -> Self {
        Self {
            user,
            record,
            places,
            version,
            found: BTreeMap::new(),
        }
    }

    async fn resolve(
        &mut self,
        action: Option<SuffixAction>,
        what: impl FnOnce() -> String,
    ) -> laravel::Result<Option<schema::EntryAction>> {
        let name = match action {
            None => return Ok(None),
            Some(SuffixAction::Shown(action)) => return Ok(Some(*action)),
            Some(SuffixAction::Named(name)) => name,
        };
        if let Some(action) = self.found.get(name) {
            return Ok(action.clone());
        }
        let Some(action) = self.find(name).await? else {
            return Err(laravel::abort_with(500, unknown_action(&what(), name)));
        };
        let shown = Some(action).filter(|action| action.state.is_some());
        self.found.insert(name, shown.clone());
        Ok(shown)
    }

    async fn find(&self, name: &str) -> laravel::Result<Option<schema::EntryAction>> {
        for place in self.places {
            let found = place.entry_action(self.user, self.record, name, self.version).await?;
            if found.is_some() {
                return Ok(found);
            }
        }
        Ok(None)
    }
}

fn unknown_action(what: &str, name: &str) -> String {
    format!(
        "{what} `{name}` isn't one of the resource's record actions: add it to `record_actions` or \
         `view_header_actions`"
    )
}

impl<M: 'static> Default for Infolist<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static, C: InfolistComponent<M>, const N: usize> IntoComponents<dyn InfolistComponent<M>> for [C; N] {
    fn into_components(self) -> Vec<Box<dyn InfolistComponentSpec>> {
        Vec::from(self).into_components()
    }
}

impl<M: 'static, C: InfolistComponent<M>> IntoComponents<dyn InfolistComponent<M>> for Vec<C> {
    fn into_components(self) -> Vec<Box<dyn InfolistComponentSpec>> {
        self.into_iter()
            .map(|component| Box::new(component).into_spec())
            .collect()
    }
}

macro_rules! tuple_components {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: InfolistComponent<M>),+> IntoComponents<dyn InfolistComponent<M>> for ($($c,)+) {
            fn into_components(self) -> Vec<Box<dyn InfolistComponentSpec>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c).into_spec()),+]
            }
        }
    };
}

tuples!(tuple_components);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::action::{ActionName, UrlAction};
    use crate::entries::tests::record;
    use crate::entries::{InfolistActions, TextEntry};
    use crate::form::prime::Text;
    use crate::form::{Callout, Fieldset, Grid, Group, Section, Tab, Tabs, field};
    use crate::model_column::ModelColumn;
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;
    use crate::schema::{Color, Icon};

    fn attributes() -> Map<String, Value> {
        let Value::Object(attributes) = json!({ "title": "Hello", "created_at": "2026-12-02T10:00:00Z", "views": 7 })
        else {
            unreachable!()
        };
        attributes
    }

    fn infolist() -> Infolist<Post> {
        Infolist::new().columns(3).components((
            TextEntry::new(Post::TITLE).url_with(|_: &Post| "/blog/hello".to_owned()),
            TextEntry::computed("secret", |_: &Post| "hush").hidden_on(Operation::View),
            Grid::new().schema((TextEntry::new(Post::VIEWS),)),
            Group::new()
                .hidden_on(Operation::View)
                .schema((TextEntry::computed("hidden", |_: &Post| 1),)),
            Section::new("Activity").lazy().schema((
                TextEntry::new(Post::CREATED_AT),
                Fieldset::new("Inner").schema((TextEntry::computed("words", |_: &Post| 3),)),
                Section::new("Deeper")
                    .lazy()
                    .schema((TextEntry::computed("deep", |_: &Post| true),)),
            )),
            Tabs::new().tab(Tab::new("More").schema((TextEntry::computed("tabbed", |_: &Post| "yes"),))),
        ))
    }

    fn everything() -> InfolistAccess {
        InfolistAccess::default()
    }

    #[test]
    fn a_guest_sees_the_entries_whose_ability_takes_one() {
        struct Reader;
        fn staff(_reader: &Reader) -> bool {
            true
        }
        fn anyone(_reader: Option<&Reader>) -> bool {
            true
        }
        let infolist = Infolist::new().components((
            TextEntry::new(Post::TITLE).visible_for(anyone),
            TextEntry::new(Post::VIEWS).visible_for(staff),
        ));
        let guest = ready(infolist.spec.access_to(None::<&Reader>, &record(&Post))).unwrap();
        assert!(!guest.is_hidden("title") && guest.is_hidden("views"));
        let reader = ready(infolist.spec.access_to(Some(&Reader), &record(&Post))).unwrap();
        assert!(!reader.is_hidden("title") && !reader.is_hidden("views"));
    }

    #[test]
    fn the_page_receives_the_states_it_shows_outside_lazy_sections() {
        let states = ready(
            infolist()
                .spec
                .entry_states(&record(&Post), &attributes(), &everything()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "title": "Hello", "views": 7, "tabbed": "yes" }),
            "hidden entries send nothing, and lazy sections' entries wait"
        );
        assert_eq!(states.urls, [("title".to_owned(), "/blog/hello".to_owned())].into());
    }

    #[test]
    fn a_lazy_section_loads_its_own_entries_but_not_a_nested_lazy_sections() {
        let infolist = infolist();
        let activity = ready(
            infolist
                .spec
                .lazy_entry_states("activity", &record(&Post), &attributes(), &everything()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(activity.values),
            json!({ "created_at": "2026-12-02T10:00:00Z", "words": 3 })
        );
        let deeper = ready(
            infolist
                .spec
                .lazy_entry_states("deeper", &record(&Post), &attributes(), &everything()),
        )
        .unwrap();
        assert_eq!(Value::Object(deeper.values), json!({ "deep": true }));
        let missing = ready(
            infolist
                .spec
                .lazy_entry_states("missing", &record(&Post), &attributes(), &everything()),
        )
        .unwrap();
        assert!(missing.values.is_empty());
    }

    #[test]
    fn an_infolist_serializes_its_layouts_and_entries() {
        let schema = serde_json::to_value(infolist().to_schema()).unwrap();
        assert_eq!(schema["columns"], json!({ "default": 1, "md": 2, "2xl": 3 }));
        let components = &schema["components"];
        assert_eq!(
            components[0],
            json!({ "component": "TextEntry", "name": "title", "label": "Title" })
        );
        assert_eq!(components[3]["hiddenOn"], json!(["view"]));
        assert_eq!(components[3]["children"][0]["hiddenOn"], json!(["view"]));
        let activity = &components[4];
        assert_eq!(
            (&activity["component"], &activity["lazy"]),
            (&json!("Section"), &json!("activity"))
        );
        assert_eq!(activity["children"][1]["component"], json!("Fieldset"));
        assert_eq!(activity["children"][2]["lazy"], json!("deeper"));
        assert_eq!(components[5]["children"][0]["children"][0]["name"], json!("tabbed"));
    }

    #[test]
    fn a_record_gives_an_entry_its_color_its_icon_and_its_tooltip() {
        let infolist = Infolist::new().components((
            TextEntry::new(Post::TITLE)
                .color_with(|_: &Post| Some(Color::Danger))
                .icon_with(|_: &Post| Some(Icon::Pin))
                .tooltip_with(|_: &Post| "Pinned".to_owned()),
            TextEntry::new(Post::VIEWS).tooltip_with(|_: &Post| None::<String>),
        ));
        let states =
            |access: &InfolistAccess| ready(infolist.spec.entry_states(&record(&Post), &attributes(), access)).unwrap();
        let shown = states(&InfolistAccess::default());
        assert_eq!(
            shown.values[schema::ENTRY_STATES],
            json!({ "title": { "color": "danger", "icon": "pin", "tooltip": "Pinned" } })
        );
        assert!(shown.icon_nodes.contains_key("pin"));

        let mut values = shown.values.clone();
        Unseen::hiding(&["title"]).leave_out_of(&mut values);
        assert_eq!(values[schema::ENTRY_STATES], json!({}));

        let access = InfolistAccess {
            hidden: Unseen::hiding(&["title"]),
            ..InfolistAccess::default()
        };
        assert!(!states(&access).values.contains_key(schema::ENTRY_STATES));
    }

    #[test]
    fn a_hidden_entry_leaves_the_schema_and_the_states_with_a_layout_it_empties() {
        let infolist = infolist();
        let access = InfolistAccess {
            hidden: Unseen::hiding(&["views", "title", "tabbed"]),
            ..InfolistAccess::default()
        };
        let states = ready(infolist.spec.entry_states(&record(&Post), &attributes(), &access)).unwrap();
        assert!(states.values.is_empty() && states.urls.is_empty());
        let schema = serde_json::to_value(infolist.spec.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(
            components
                .iter()
                .map(|component| component["component"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["TextEntry", "Group", "Section"],
            "the grid and the tabs empty out, and the group's entry stays for its page"
        );
        assert_eq!(components[0]["name"], json!("secret"));
    }

    #[test]
    fn a_layout_hidden_from_the_user_or_the_record_leaves_with_its_entries() {
        struct Reader;
        fn staff(_reader: &Reader) -> bool {
            false
        }
        let infolist = Infolist::new().components((
            TextEntry::new(Post::TITLE),
            Section::new("Money")
                .visible_for(staff)
                .schema((TextEntry::computed("fee", |_: &Post| 12),)),
            Grid::new()
                .visible_with(|_: &Post| false)
                .schema((TextEntry::new(Post::VIEWS),)),
            Tabs::new().tab(
                Tab::new("Hidden")
                    .visible_for(staff)
                    .schema((TextEntry::computed("tabbed", |_: &Post| "yes"),)),
            ),
        ));
        let every_record = ready(infolist.spec.access(Some(&Reader))).unwrap();
        assert!(every_record.is_hidden("fee") && every_record.is_hidden("tabbed"));
        assert!(!every_record.is_hidden("views"), "a record decides `visible_with`");
        let access = ready(infolist.spec.access_to(Some(&Reader), &record(&Post))).unwrap();
        assert!(access.is_hidden("views") && !access.is_hidden("title"));
        let schema = serde_json::to_value(infolist.spec.to_schema_for(&access)).unwrap();
        assert_eq!(
            schema["components"],
            json!([{ "component": "TextEntry", "name": "title", "label": "Title" }]),
            "the section, the grid and the tabs leave with their entries"
        );
        let states = ready(infolist.spec.entry_states(&record(&Post), &attributes(), &access)).unwrap();
        assert_eq!(Value::Object(states.values), json!({ "title": "Hello" }));
    }

    #[test]
    fn a_callout_shows_while_its_condition_holds_on_the_record() {
        struct Reader;
        #[derive(Clone, Copy)]
        struct Body;
        #[derive(Serialize)]
        struct Note {
            body: &'static str,
        }
        impl ModelColumn<Note> for Body {
            type Value = String;

            fn name(&self) -> &'static str {
                "body"
            }
        }
        let infolist = Infolist::new().components((
            Callout::new("Empty").hidden_when(field(Body).filled()),
            Section::new("Notes").schema((Text::new("Written").visible_when(field(Body).filled()),)),
            Callout::new("Long")
                .visible_with(|note: &Note| note.body.len() > 5)
                .hidden_when(field(Body).eq("Hidden")),
            Callout::new("Private").visible_for(|_: &Reader| false),
        ));
        let shown = |body| {
            let note = Note { body };
            let access = ready(
                infolist
                    .spec
                    .access_to(None::<&Reader>, &ErasedRecord::new("notes", &note)),
            )
            .unwrap();
            let schema = serde_json::to_value(infolist.spec.to_schema_for(&access)).unwrap();
            schema["components"].as_array().unwrap().clone()
        };
        assert_eq!(shown(""), [json!({ "component": "Callout", "heading": "Empty" })]);
        let [section] = &shown("Hello")[..] else {
            panic!("the callout leaves")
        };
        assert_eq!(
            section["children"],
            json!([{ "component": "Text", "content": "Written" }])
        );
        assert_eq!(shown("Hello there")[1]["heading"], json!("Long"));
        assert_eq!(shown("Hidden").len(), 1, "both conditions must hold");
        assert!(infolist.spec.problems().is_empty());
        assert_eq!(
            infolist.spec.page_problems("the row expansion"),
            [
                "the row expansion has a component with `visible_with`, `visible_when` or `hidden_when`, which read the \
                 record of a View page: show it in the resource's `infolist()`"
            ]
        );
    }

    #[test]
    fn a_sections_header_shows_its_actions_as_the_record_offers_them() {
        struct Publish;
        impl ActionName for Publish {
            const NAME: &'static str = "publish";
        }
        let infolist = Infolist::new().components((Section::new("Publishing")
            .header_actions(
                InfolistActions::new()
                    .add::<Publish>()
                    .add_url(UrlAction::new("Preview").url_with(|_: &Post| Some("/preview".to_owned()))),
            )
            .schema((TextEntry::new(Post::CREATED_AT),)),));
        let section =
            |access: &InfolistAccess| serde_json::to_value(&infolist.spec.to_schema_for(access).components[0]).unwrap();
        assert_eq!(
            section(&everything()).get("headerActions"),
            None,
            "a page without a record shows none"
        );
        let publish = schema::EntryAction {
            action: schema::Action {
                name: "publish".into(),
                label: "Publish".into(),
                ..schema::Action::default()
            },
            state: Some(schema::RecordActionState::default()),
        };
        let access = InfolistAccess {
            header_actions: [("publish".to_owned(), publish)].into(),
            ..InfolistAccess::default()
        };
        assert_eq!(
            section(&access)["headerActions"],
            json!([{ "action": { "name": "publish", "label": "Publish", "requiresConfirmation": false }, "state": {} }]),
            "an action the record doesn't offer stays out"
        );
        assert!(infolist.to_schema().components[0].props.get("headerActions").is_none());
        assert!(infolist.spec.action_problems(|name| name == "publish").is_empty());
        assert_eq!(
            infolist.spec.action_problems(|_| false),
            [
                "the `Publishing` section's header action `publish` isn't one of the resource's record actions: add it \
                 to `record_actions` or `view_header_actions`"
            ]
        );
    }
}
