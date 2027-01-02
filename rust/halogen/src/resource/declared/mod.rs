//! A resource that `#[halogen::resource]` or `#[halogen::relation_manager]` declares: what the declaration
//! built, and the typed code that reads the model, behind one set of the resource's capabilities.

mod access;
mod actions;
mod activity;
mod added;
mod discussed;
mod identity;
mod parts;
mod policy;
mod reads;
mod reorder;
mod schema;
mod scopes;
mod typed;
mod writes;

use std::collections::BTreeSet;
use std::fmt;
use std::iter;
use std::ops::Deref;
use std::sync::{Arc, OnceLock};

use serde_json::Value;

pub use parts::{NavigationFacts, RecordPages, ResourceFacts, ResourceParts};
pub use policy::{Missing, OptionalMethod, OptionalMethods, Policy, RecordMethod, UserMethod};
pub use typed::{Declared, Related, TypedResource};

use self::added::Additions;
#[cfg(feature = "dev-mcp")]
use super::capabilities::ResourceDevelopment;
use super::capabilities::Sealed;
use super::capabilities::{
    ResourceActions, ResourceActivityLog, ResourceAuthorization, ResourceCapabilities, ResourceDiscussions,
    ResourceExports, ResourceGlobalSearch, ResourceIdentity, ResourceImports, ResourceNavigation, ResourceReads,
    ResourceSchema, ResourceTenancy, ResourceWrites,
};
use super::engine::ResourceEngine;
use super::engine::writes::EditForm;
use super::{AiOpening, ErasedRecord, Exposure, LensSpec, ParentRecord, Resource, ResourceAdditions, Revisions};
use crate::PanelUser;
use crate::action::RecordAction;
use crate::form::{Operation, TranslationDriver, translatable};
use crate::macro_support::untrashed_condition;
use crate::schema::{Breadcrumb, BuiltinActionName};
use crate::site::within;
use crate::table::TableSpec;

/// A declared resource: its parts, its typed code, and where it stands, as a resource of its own, one of
/// its lenses, nested under a parent record, or a relation manager's view of a related resource.
pub struct DeclaredResource<'a, U> {
    parts: Arc<ResourceParts<U>>,
    typed: Arc<dyn TypedResource<U> + 'a>,
    place: Place<'a, U>,
    filtered: Option<Arc<Filtered>>,
    added: Option<Arc<Additions<U>>>,
    // What the panel opens to AI in place of the parts' own access.
    ai: Option<Arc<Exposure>>,
    // The panel's, which its boot gives to the resource and so to its lenses and nested copies. A relation manager reads
    // its related resource's.
    translations: Arc<OnceLock<Arc<dyn TranslationDriver>>>,
    // A nested resource's under every parent, for the reads of those that relate its records. Its own pages, and each
    // write, need the one parent in the URL.
    under_any: Arc<OnceLock<Arc<dyn TypedResource<U>>>>,
}

// The list's table and its lenses' with the filters that the panel adds, in place of the parts', each with the
// revisions of its schema.
struct Filtered {
    table: TableSpec,
    revisions: Revisions,
    lenses: Vec<(TableSpec, Revisions)>,
}

enum Place<'a, U> {
    Own,
    // The lens's place in the parts.
    Lens(usize),
    Nested { slug: String, breadcrumbs: Vec<Breadcrumb> },
    Related(&'a dyn Resource<U>),
}

impl<'a, U: PanelUser> DeclaredResource<'a, U> {
    /// The resource of `parts`, whose model `typed` reads.
    pub fn new(mut parts: ResourceParts<U>, typed: impl TypedResource<U> + 'a) -> Self {
        for lens in &mut parts.lenses {
            lens.table.withhold_as(&parts.table);
        }
        let mut problems = replica_problems(&parts);
        problems.extend(infolist_problems(&parts));
        problems.extend(page_problems(&parts));
        problems.extend(delete_problem(&parts));
        problems.extend(move_problem(&parts));
        problems.extend(discussed::problems(&parts, typed.has_own_title()));
        parts.problems.extend(problems);
        Self {
            parts: Arc::new(parts.placed()),
            typed: Arc::new(typed),
            place: Place::Own,
            filtered: None,
            added: None,
            ai: None,
            translations: Arc::default(),
            under_any: Arc::default(),
        }
    }

    /// The relation manager of `parts` over the records of `related`, which it reads and writes through.
    pub fn related(
        parts: &Arc<ResourceParts<U>>,
        typed: Arc<dyn TypedResource<U> + 'a>,
        related: &'a dyn Resource<U>,
    ) -> Self {
        Self {
            parts: Arc::clone(parts),
            typed,
            place: Place::Related(related),
            filtered: None,
            added: None,
            ai: None,
            translations: Arc::default(),
            under_any: Arc::default(),
        }
    }

    /// The parts that the resource shares with its nested and related copies.
    pub fn shared(&self) -> &Arc<ResourceParts<U>> {
        &self.parts
    }

    /// The resource's slug where it stands.
    pub fn slug(&self) -> &str {
        match &self.place {
            Place::Own | Place::Lens(_) => &self.parts.labels.slug,
            Place::Nested { slug, .. } => slug,
            Place::Related(related) => related.identity().slug(),
        }
    }

    /// The table of the resource's list, or of its lens's.
    pub fn table(&self) -> &TableSpec {
        match (&self.filtered, &self.place) {
            (Some(filtered), Place::Lens(index)) => &filtered.lenses[*index].0,
            (Some(filtered), _) => &filtered.table,
            (None, _) => self.shown_lens().map_or(&self.parts.table, LensSpec::table),
        }
    }

    // The resource's own, then its lenses'.
    fn tables(&self) -> Vec<&TableSpec> {
        match &self.filtered {
            Some(filtered) => iter::once(&filtered.table)
                .chain(filtered.lenses.iter().map(|(table, _)| table))
                .collect(),
            None => iter::once(&self.parts.table)
                .chain(self.parts.lenses.iter().map(LensSpec::table))
                .collect(),
        }
    }

    /// The engine that reads and writes the model's records for `user`, or a guest.
    pub fn engine<'e>(&'e self, user: Option<&'e U>) -> Box<dyn ResourceEngine + 'e> {
        self.typed.engine(self, user)
    }

    // The engine of the records that another resource relates.
    fn relating_engine<'e>(&'e self, user: Option<&'e U>) -> Box<dyn ResourceEngine + 'e> {
        self.relating().engine(self, user)
    }

    fn relating(&self) -> &(dyn TypedResource<U> + 'a) {
        match self.under_any.get() {
            Some(typed) => &**typed,
            None => &*self.typed,
        }
    }

    /// The form that the edit page reads and saves.
    pub fn edit_form(&self) -> EditForm<'_> {
        EditForm {
            form: &self.parts.form,
            attributes: self.parts.edit_attributes.as_deref(),
            record: &self.parts.record,
            model: self.parts.model,
            writes: self.parts.writes,
            join_row: self.typed.join_row(),
            versions: self.typed.versions(),
            untrashed: untrashed_condition::<U>,
        }
    }

    /// The title of `record` as its write events carry it.
    pub fn reported_title(&self, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        if !self.typed.has_own_title()
            && let Some(column) = self.typed.reported_column()
            && let Some(title) = self.translated(record, column)?
        {
            return Ok(Some(title).filter(|title| !title.is_empty()));
        }
        self.typed.reported_title(record)
    }

    /// `record`'s value of `column` in the content locale that the request shows, as text, with the panel's driver's
    /// fallback, or an empty text without one. None for a column that the driver doesn't translate.
    pub fn translated(&self, record: &ErasedRecord<'_>, column: &str) -> laravel::Result<Option<String>> {
        match self.translation_driver() {
            Some(driver) => {
                translatable::text_of(&*driver, record, column, || self.parts.record.attribute(record, column))
            }
            None => Ok(None),
        }
    }

    // The title of `record`, of which a page shows `values`, when those hold a value of the title column for each content
    // locale. `mutate_before_fill` may have changed them, and then the title is the changed value.
    fn title_in(&self, values: &Value, record: &ErasedRecord<'_>) -> laravel::Result<Option<String>> {
        let Some(column) = self.parts.facts.title_attribute.filter(|_| !self.typed.has_own_title()) else {
            return Ok(None);
        };
        let (Some(driver), Some(shown @ Value::Object(locales))) = (self.translation_driver(), values.get(column))
        else {
            return Ok(None);
        };
        if !driver.is_translatable(record.model(), column) {
            return Ok(None);
        }
        if *shown == self.parts.record.attribute(record, column)? {
            return self.translated(record, column);
        }
        Ok(Some(translatable::text_in(
            &*driver,
            &translatable::shown_or_own(),
            locales,
        )))
    }

    fn translation_driver(&self) -> Option<Arc<dyn TranslationDriver>> {
        match &self.place {
            Place::Related(related) => related.identity().translation_driver(),
            _ => self.translations.get().cloned(),
        }
    }

    /// The resource nested under `parent`, whose records are those of the parent record.
    pub fn nested(&self, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        if !matches!(self.place, Place::Own) {
            return Err(laravel::abort(404));
        }
        let typed = self.typed.nest(parent.record)?;
        Ok(Arc::new(DeclaredResource {
            parts: Arc::clone(&self.parts),
            typed,
            place: Place::Nested {
                slug: format!("{}/{}", parent.path, self.parts.labels.slug),
                breadcrumbs: parent.breadcrumbs,
            },
            filtered: if parent.is_managed {
                self.without_trashed_filter()
            } else {
                self.filtered.clone()
            },
            added: self.added.clone(),
            ai: self.ai.clone(),
            translations: Arc::clone(&self.translations),
            under_any: Arc::default(),
        }))
    }

    // A nested resource has no lenses.
    fn without_trashed_filter(&self) -> Option<Arc<Filtered>> {
        if !self.table().has_trashed_filter() {
            return self.filtered.clone();
        }
        let mut table = self.table().clone();
        table.remove_trashed_filter();
        Some(Arc::new(Filtered {
            table,
            revisions: Revisions::default(),
            lenses: Vec::new(),
        }))
    }

    fn breadcrumbs(&self) -> Vec<Breadcrumb> {
        match &self.place {
            Place::Nested { breadcrumbs, .. } => breadcrumbs.clone(),
            Place::Own | Place::Lens(_) | Place::Related(_) => Vec::new(),
        }
    }

    // The resource whose records a relation manager manages.
    fn related_resource(&self) -> Option<&'a dyn Resource<U>> {
        match self.place {
            Place::Related(related) => Some(related),
            Place::Own | Place::Lens(_) | Place::Nested { .. } => None,
        }
    }

    fn shown_lens(&self) -> Option<&LensSpec> {
        match self.place {
            Place::Lens(index) => self.parts.lenses.get(index),
            _ => None,
        }
    }

    // Of the schema of the list that it shows.
    fn revisions(&self) -> &Revisions {
        match (&self.filtered, &self.place) {
            (Some(filtered), Place::Lens(index)) => &filtered.lenses[*index].1,
            (Some(filtered), _) => &filtered.revisions,
            (None, _) => self.shown_lens().map_or(&self.parts.revisions, |lens| &lens.revisions),
        }
    }

    fn policy(&self) -> laravel::Result<&Policy<U>> {
        self.parts
            .policy
            .as_ref()
            .ok_or_else(|| laravel::Error::msg(format!("the resource `{}` has no policy", self.slug())))
    }
}

impl<U: PanelUser> DeclaredResource<'static, U> {
    /// The resource with its lens `name` in place of its list.
    pub fn lens(&self, name: &str) -> Option<Arc<dyn Resource<U>>> {
        if !matches!(self.place, Place::Own) {
            return None;
        }
        let index = self.parts.lenses.iter().position(|lens| lens.name() == name)?;
        Some(Arc::new(DeclaredResource {
            parts: Arc::clone(&self.parts),
            typed: Arc::clone(&self.typed),
            place: Place::Lens(index),
            filtered: self.filtered.clone(),
            added: self.added.clone(),
            ai: self.ai.clone(),
            translations: Arc::clone(&self.translations),
            under_any: Arc::clone(&self.under_any),
        }))
    }

    /// The resource with what the panel adds to it: its filters after its list's own and each of its lenses', its
    /// actions, its columns and what it opens to AI. None but for a resource of its own, and for one that a filter can't
    /// narrow, as a store's isn't.
    pub fn add(&self, additions: ResourceAdditions<U>) -> Option<Self> {
        if !matches!(self.place, Place::Own) {
            return None;
        }
        let ResourceAdditions {
            actions,
            columns,
            filters,
            ai,
        } = additions;
        let filtered = if filters.0.is_empty() {
            self.filtered.clone()
        } else if self.parts.model.is_none() {
            return None;
        } else {
            let filtered = |table: &TableSpec| {
                let mut table = table.clone();
                table.add_filters(&filters.0);
                table
            };
            let lenses = self.parts.lenses.iter();
            Some(Arc::new(Filtered {
                table: filtered(&self.parts.table),
                revisions: Revisions::default(),
                lenses: lenses
                    .map(|lens| (filtered(lens.table()), Revisions::default()))
                    .collect(),
            }))
        };
        let added = (!actions.is_empty() || !columns.is_empty()).then(|| Arc::new(Additions { actions, columns }));
        let ai = match ai {
            AiOpening::Declared => self.ai.clone(),
            AiOpening::Opened => Some(Arc::new(self.parts.ai.opened())),
            AiOpening::Closed => Some(Arc::new(Exposure::none())),
        };
        Some(DeclaredResource {
            parts: Arc::clone(&self.parts),
            typed: Arc::clone(&self.typed),
            place: Place::Own,
            filtered,
            added,
            ai,
            translations: Arc::clone(&self.translations),
            under_any: Arc::clone(&self.under_any),
        })
    }
}

impl<U> Sealed for DeclaredResource<'_, U> {}

impl<U> Deref for DeclaredResource<'_, U> {
    type Target = ResourceParts<U>;

    fn deref(&self) -> &ResourceParts<U> {
        &self.parts
    }
}

impl<U> fmt::Debug for DeclaredResource<'_, U> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeclaredResource")
            .field("parts", &self.parts)
            .finish_non_exhaustive()
    }
}

impl<U: PanelUser> Resource<U> for DeclaredResource<'_, U> {
    fn identity(&self) -> &dyn ResourceIdentity<U> {
        self
    }
}

impl<U: PanelUser> ResourceCapabilities<U> for DeclaredResource<'_, U> {
    fn navigation(&self) -> &dyn ResourceNavigation<U> {
        self
    }

    fn schema(&self) -> &dyn ResourceSchema<U> {
        self
    }

    fn reads(&self) -> &dyn ResourceReads<U> {
        self
    }

    fn authorization(&self) -> &dyn ResourceAuthorization<U> {
        self
    }

    fn actions(&self) -> &dyn ResourceActions<U> {
        self
    }

    fn writes(&self) -> Option<&dyn ResourceWrites<U>> {
        Some(self)
    }

    fn exports(&self) -> Option<&dyn ResourceExports<U>> {
        self.parts.export.is_some().then_some(self)
    }

    fn imports(&self) -> Option<&dyn ResourceImports<U>> {
        self.parts.import.is_some().then_some(self)
    }

    fn global_search(&self) -> Option<&dyn ResourceGlobalSearch<U>> {
        self.parts.facts.has_global_search.then_some(self)
    }

    fn tenancy(&self) -> Option<&dyn ResourceTenancy> {
        Some(self)
    }

    fn activity_log(&self) -> Option<&dyn ResourceActivityLog<U>> {
        self.parts.facts.has_activity_log.then_some(self)
    }

    fn discussions(&self) -> Option<&dyn ResourceDiscussions<U>> {
        self.parts.facts.has_discussions.then_some(self)
    }

    #[cfg(feature = "dev-mcp")]
    fn development(&self) -> Option<&dyn ResourceDevelopment<U>> {
        self.parts.facts.has_development.then_some(self)
    }

    fn nest(&self, parent: ParentRecord) -> laravel::Result<Arc<dyn Resource<U>>> {
        self.nested(parent)
    }
}

fn infolist_problems<U: Send + Sync + 'static>(parts: &ResourceParts<U>) -> Vec<String> {
    let Some(infolist) = &parts.infolist else {
        return Vec::new();
    };
    let runs = |name: &str| parts.record_actions.offers(name) || parts.view_actions.offers(name);
    let mut problems = infolist.problems();
    problems.extend(infolist.action_problems(runs));
    let slug = &parts.labels.slug;
    problems
        .into_iter()
        .map(|problem| within(&problem, |problem| format!("the resource `{slug}`: {problem}")))
        .collect()
}

fn page_problems<U: Send + Sync + 'static>(parts: &ResourceParts<U>) -> Vec<String> {
    let (slug, pages) = (&parts.labels.slug, parts.facts.record_pages);
    if !parts.facts.has_pages {
        return Vec::new();
    }
    let lists = [&parts.record_actions, &parts.edit_actions, &parts.view_actions];
    [
        (BuiltinActionName::Edit, "EditAction", pages.edit, "without_edit_page"),
        (BuiltinActionName::View, "ViewAction", pages.view, "without_view_page"),
    ]
    .into_iter()
    .filter(|(builtin, _, has_page, _)| !has_page && lists.iter().any(|actions| actions.has_builtin(*builtin)))
    .map(|(_, action, _, opt_out)| {
        format!(
            "the resource `{slug}` lists `{action}`, which opens the page that `{opt_out}` leaves out: remove the \
             action, or the opt-out"
        )
    })
    .collect()
}

// A move in the table's tree saves the parent as the edit page's field does, with its rules and its lock.
fn move_problem<U>(parts: &ResourceParts<U>) -> Option<String> {
    let tree = parts.table.shown_tree().filter(|_| parts.table.is_reorderable())?;
    let writes_parent = parts.form.fields().any(|field| {
        field.name() == tree.parent
            && field
                .relationship()
                .is_some_and(|options| options.parent().is_some() && options.is_ignoring_record())
    });
    (!writes_parent).then(|| {
        format!(
            "the resource `{}`: its table's `tree(..)` writes `{}` through the form's field of the same column, which \
             the form doesn't have: add a `Select::tree(..)` with `ignore_record()`, or drop `reorderable(..)` for a \
             tree to read",
            parts.labels.slug, tree.parent
        )
    })
}

// `POST {resource}/{record}/actions/delete` names no button, so it can't tell two writes apart. The macro gives a
// resource without an Edit page the default header of one, which no page shows.
fn delete_problem<U: Send + Sync + 'static>(parts: &ResourceParts<U>) -> Option<String> {
    let pages = parts.facts.record_pages;
    let mut writes = [
        (true, &parts.record_actions),
        (pages.edit, &parts.edit_actions),
        (pages.view, &parts.view_actions),
    ]
    .into_iter()
    .filter(|(is_shown, _)| *is_shown)
    .filter_map(|(_, actions)| actions.find(BuiltinActionName::Delete.as_str()).ok())
    .map(RecordAction::replaced_delete);
    let first = writes.next()?;
    let differs = writes.any(|write| match (first, write) {
        (None, None) => false,
        (Some(first), Some(write)) => !first.is_same_as(write),
        _ => true,
    });
    differs.then(|| {
        format!(
            "the resource `{}`'s `DeleteAction`s share one URL, and their `delete_with` differs: give each the same \
             function, without captured values, or give the resource a `delete_record`. A resource that declares no \
             `edit_header_actions` has a `DeleteAction` on its Edit page",
            parts.labels.slug
        )
    })
}

// A copy leaves out a related value, and takes the items of a repeater, by its field's name, which the form must keep.
fn replica_problems<U: Send + Sync + 'static>(parts: &ResourceParts<U>) -> Vec<String> {
    let slug = &parts.labels.slug;
    let keeps = |name: &str| {
        parts
            .form
            .fields()
            .any(|field| field.name() == name && field.related_value().is_some())
    };
    let repeats = |name: &str| {
        parts.form.fields().any(|field| {
            field.name() == name
                && field.is_writable_on(Operation::Create)
                && field.items().is_some_and(|items| items.key().is_some())
        })
    };
    let places = [
        &parts.record_actions,
        &parts.edit_actions,
        &parts.view_actions,
        &parts.hidden_actions,
    ];
    let mut problems = BTreeSet::new();
    for (action, replica) in places.into_iter().flat_map(|actions| actions.replicas()) {
        for (hook, exposure) in [("ai", &parts.ai), ("api", &parts.api)] {
            if exposure.actions().contains(&action) {
                problems.insert(format!(
                    "the resource `{slug}`'s `{hook}` opens the action `{action}`, which only the panel's pages run: open \
                     creating a record, which takes the values of the copy"
                ));
            }
        }
        for name in replica.excluded_related_values().iter().filter(|name| !keeps(name)) {
            problems.insert(format!(
                "the resource `{slug}`'s `{action}` action leaves the related value `{name}` out of its copies, but no \
                 field of its form keeps one under that name: name a field that `CustomField::related` declares"
            ));
        }
        for name in replica.copied_items() {
            if !repeats(name) {
                problems.insert(format!(
                    "the resource `{slug}`'s `{action}` action copies the items of `{name}`, which the create form has \
                     no repeater of: add one, or leave it out of `copied_items`"
                ));
            }
            if replica.excludes(name) {
                problems.insert(format!(
                    "the resource `{slug}`'s `{action}` action both copies `{name}` and leaves it out: name it in \
                     `copied_items` or in `excluded_attributes`"
                ));
            }
        }
    }
    problems.into_iter().collect()
}
