use std::collections::BTreeMap;
use std::marker::PhantomData;

use laravel::auth::Access;
#[cfg(feature = "dev-mcp")]
use schemars::Schema;
use serde_json::{Map, Value};

use super::badges::ActionBadges;
use super::group::{ActionGroup, ActionGroupSpec};
use super::record::{Kind, RecordAction};
use super::record_less::{RecordLessAction, ResourceAction};
use super::run::ActionsAccess;
use super::url::{ResourceUrlAction, UrlAction};
use super::{Action, ActionDefinition, ActionOf, Definition, Replica};
use crate::form::FormSpec;
use crate::panel::AbilityList;
use crate::panel_id::PanelKey;
use crate::resource::{ErasedRecord, ModelResource};
use crate::schema::BuiltinActionName;
use crate::{PanelId, schema};

/// The actions of the resource `R` in one place, such as its rows or a page's header, in the order
/// they show: record actions, groups of them in a dropdown menu, and actions that run on no record.
/// Those that [`in_panel`](Self::in_panel) adds show in one panel only.
pub struct Actions<R: ModelResource> {
    spec: ActionsSpec<R::User>,
    resource: PhantomData<fn() -> R>,
}

/// The [`Actions`] of a resource as its panel shows and runs them, for the users `U`.
pub struct ActionsSpec<U> {
    entries: Vec<(Option<PanelKey>, Entry<U>)>,
}

impl<R: ModelResource> From<Actions<R>> for ActionsSpec<R::User> {
    fn from(actions: Actions<R>) -> Self {
        actions.spec
    }
}

impl<U> std::fmt::Debug for ActionsSpec<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ActionsSpec").finish_non_exhaustive()
    }
}

impl<U> Default for ActionsSpec<U> {
    fn default() -> Self {
        Self { entries: Vec::new() }
    }
}

impl<R: ModelResource> std::fmt::Debug for Actions<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Actions").finish_non_exhaustive()
    }
}

pub(super) enum Entry<U> {
    Action(Box<RecordAction<U>>),
    Group(Box<ActionGroupSpec<U>>),
    RecordLess(Box<RecordLessAction<U>>),
}

impl<U: Send + Sync + 'static> Entry<U> {
    pub(super) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        match self {
            Self::Action(action) => action.list_abilities(list),
            Self::Group(group) => group.list_abilities(list),
            Self::RecordLess(action) => action.list_abilities(list),
        }
    }

    pub(super) fn actions(&self) -> Vec<&RecordAction<U>> {
        match self {
            Self::Action(action) => vec![action],
            Self::Group(group) => group.actions(),
            Self::RecordLess(_) => Vec::new(),
        }
    }

    pub(super) fn ids(&self) -> Vec<(&str, &str)> {
        match self {
            Self::RecordLess(action) => vec![(action.name(), action.source())],
            entry => entry.actions().into_iter().map(RecordAction::id).collect(),
        }
    }

    pub(super) fn to_schema(&self) -> schema::ActionItem {
        match self {
            Self::Action(action) => action.localized_schema().into(),
            Self::Group(group) => schema::ActionItem::Group(group.to_schema()),
            Self::RecordLess(action) => action.localized_schema().into(),
        }
    }
}

impl<R: ModelResource> Actions<R> {
    /// No actions.
    pub fn new() -> Self {
        Self {
            spec: ActionsSpec::default(),
            resource: PhantomData,
        }
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, when `A` takes the name of a built-in action
    /// that it isn't, or when the action's modal can't be submitted: its fields' conditions read one
    /// another in a cycle, or a field is `unique` without the column that `unique_in` names, since an
    /// action's input has no table of its own to check against.
    #[track_caller]
    pub fn add<A>(self) -> Self
    where
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        self.add_with::<A>(|definition| definition)
    }

    /// Adds the action `A`, with its definition as `configure` changes it, such as a built-in
    /// action's: `actions.add_with::<ViewAction>(|definition| definition.in_modal())`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, and when the definition opens a page in a modal for an action
    /// other than `ViewAction`.
    #[track_caller]
    pub fn add_with<A>(mut self, configure: impl FnOnce(Definition<A, R>) -> Definition<A, R>) -> Self
    where
        A: ActionOf<R, Model = R::Model, User = R::User>,
    {
        let action = RecordAction::new::<A, R>(configure);
        self.spec.add(None, Entry::Action(Box::new(action)));
        self
    }

    /// Adds the URL action `action`, which opens a page rather than running on the server.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, or when `action` has no URL.
    #[track_caller]
    pub fn add_url(mut self, action: UrlAction<R::Model>) -> Self {
        let action = RecordAction::from_url(action.into_spec());
        self.spec.add(None, Entry::Action(Box::new(action)));
        self
    }

    /// Adds `group`, whose actions show in one dropdown menu.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name as one of the group's.
    #[track_caller]
    pub fn group(mut self, group: ActionGroup<R>) -> Self {
        self.spec.add(None, Entry::Group(Box::new(group.spec)));
        self
    }

    /// Adds the actions that `actions` adds, to show and run in the panel `P` alone, for a resource
    /// that several panels share and that each shows its own way:
    ///
    /// ```ignore
    /// actions
    ///     .in_panel::<Admin>(|actions| actions.add::<SubmitForReview>())
    ///     .in_panel::<Write>(|actions| {
    ///         actions.add_with::<SubmitForReview>(|action| action.label("Submit for review").button())
    ///     })
    /// ```
    ///
    /// Another panel neither shows them nor runs them: a run posted there is a `404`, as for an action
    /// that the place doesn't have. So one action may be added once for each panel, with a label, an
    /// icon, a color or a visibility of its own in each.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, when an action of the same name shows in `P` already, and when
    /// `actions` adds an action for another panel with a nested `in_panel`.
    #[track_caller]
    pub fn in_panel<P: PanelId>(mut self, actions: impl FnOnce(Self) -> Self) -> Self {
        let panel = PanelKey::of::<P>();
        for (inner, entry) in actions(Self::new()).spec.entries {
            assert_same_panel(inner, panel);
            self.spec.add(Some(panel), entry);
        }
        self
    }

    /// Adds the resource action `A`, which runs on no record.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    #[track_caller]
    pub fn add_resource_action<A: ResourceAction<R>>(self) -> Self {
        self.add_record_less(RecordLessAction::resource::<A, R>())
    }

    /// Adds the URL action `action`, which opens a page on no record rather than running on the
    /// server, such as the list's tab of the records that wait for the user.
    ///
    /// # Panics
    ///
    /// When the resource has an action of the same name, or when `action` has no URL.
    #[track_caller]
    pub fn add_resource_url(self, action: ResourceUrlAction<R>) -> Self {
        self.add_record_less(RecordLessAction::resource_url(action))
    }

    /// Adds the export that the resource's `fn export` configures, which downloads the records that
    /// the list's search, filters, tab and sort select. Only the list's header and the table's
    /// toolbar may show it: the panel fails to boot when another place does, or when the resource
    /// has no `fn export`.
    ///
    /// # Panics
    ///
    /// When the place shows the export already.
    #[track_caller]
    pub fn add_export(self) -> Self {
        self.add_export_with(|definition| definition)
    }

    /// Adds the export as [`add_export`](Self::add_export) does, with its trigger and its dialog's words as `configure`
    /// changes them: `actions.add_export_with(|definition| definition.label("Download the list"))`.
    ///
    /// # Panics
    ///
    /// When the place shows the export already.
    #[track_caller]
    pub fn add_export_with(self, configure: impl FnOnce(ActionDefinition<()>) -> ActionDefinition<()>) -> Self {
        self.add_record_less(RecordLessAction::builtin_with(BuiltinActionName::Export, configure))
    }

    /// Adds the import that the resource's `fn import` configures, whose dialog writes records from a
    /// CSV file. Only the list's header and the table's toolbar may show it, as
    /// [`add_export`](Self::add_export) says of the export.
    ///
    /// # Panics
    ///
    /// When the place shows the import already.
    #[track_caller]
    pub fn add_import(self) -> Self {
        self.add_import_with(|definition| definition)
    }

    /// Adds the import as [`add_import`](Self::add_import) does, with its trigger and its dialog's words as `configure`
    /// changes them: `actions.add_import_with(|definition| definition.label("Add from a file"))`.
    ///
    /// # Panics
    ///
    /// When the place shows the import already.
    #[track_caller]
    pub fn add_import_with(self, configure: impl FnOnce(ActionDefinition<()>) -> ActionDefinition<()>) -> Self {
        self.add_record_less(RecordLessAction::builtin_with(BuiltinActionName::Import, configure))
    }

    #[track_caller]
    fn add_record_less(mut self, action: RecordLessAction<R::User>) -> Self {
        self.spec.add(None, Entry::RecordLess(Box::new(action)));
        self
    }

    /// The actions as the place shows them, such as the table's `recordActions`, with every field of
    /// their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.spec.to_schema()
    }
}

impl<U: Send + Sync + 'static> ActionsSpec<U> {
    /// Lists in `list` each action's own `authorize` and each URL action's `visible_for`, in every panel.
    pub(crate) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>) {
        for (_, entry) in &self.entries {
            entry.list_abilities(list);
        }
    }

    /// Adds the action `A`, whatever the resource whose record it runs on.
    #[track_caller]
    pub(crate) fn add_action<A: Action<User = U>>(&mut self) {
        let action = RecordAction::new::<A, ()>(|definition| definition);
        self.add(None, Entry::Action(Box::new(action)));
    }

    #[track_caller]
    pub(crate) fn add_url<M>(&mut self, action: UrlAction<M>) {
        let action = RecordAction::from_url(action.into_spec());
        self.add(None, Entry::Action(Box::new(action)));
    }

    /// The names of the actions, in every panel.
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.entries
            .iter()
            .flat_map(|(_, entry)| entry.ids())
            .map(|(name, _)| name)
    }

    #[track_caller]
    fn add(&mut self, panel: Option<PanelKey>, entry: Entry<U>) {
        for id in entry.ids() {
            assert_new("action", self.ids_in(panel), id);
        }
        self.entries.push((panel, entry));
    }

    fn ids_in(&self, panel: Option<PanelKey>) -> impl Iterator<Item = (&str, &str)> {
        self.entries
            .iter()
            .filter(move |(other, _)| overlaps(*other, panel))
            .flat_map(|(_, entry)| entry.ids())
    }

    fn shown(&self) -> impl Iterator<Item = &Entry<U>> {
        self.entries
            .iter()
            .filter(|(panel, _)| shows_in(*panel))
            .map(|(_, entry)| entry)
    }

    /// The actions as the place shows them, such as the table's `recordActions`, with every field of
    /// their modals.
    pub fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.shown().map(Entry::to_schema).collect()
    }

    /// The actions as `user` sees them, which the pages receive: their modals without the fields that
    /// `visible_for` hides from the user, and with those that `editable_for` keeps them from changing
    /// read-only.
    pub async fn schema_for(&self, user: &U) -> laravel::Result<Vec<schema::ActionItem>> {
        Ok(self.to_schema_for(&self.access(user).await?))
    }

    /// The actions of a page's header that `user` sees, which are those that `states` holds.
    pub(crate) async fn header_for(
        &self,
        user: &U,
        states: &BTreeMap<String, schema::RecordActionState>,
    ) -> laravel::Result<Vec<schema::ActionItem>> {
        Ok(with_state(self.schema_for(user).await?, states))
    }

    /// What `user` may do in the modals of the actions, by the policy methods of their fields'
    /// `visible_for` and `editable_for`: everything that [`schema_for`](Self::schema_for) asks of the
    /// user.
    pub async fn access(&self, user: &U) -> laravel::Result<ActionsAccess> {
        let mut modals = Vec::with_capacity(self.entries.len());
        for entry in self.shown() {
            if let Entry::RecordLess(action) = entry {
                modals.push(action.access(user).await?);
            }
            for action in entry.actions() {
                modals.push(action.access(user).await?);
            }
        }
        Ok(ActionsAccess(modals))
    }

    /// The actions as one user sees them, by their `access`.
    pub fn to_schema_for(&self, access: &ActionsAccess) -> Vec<schema::ActionItem> {
        let mut modal = access.modals();
        self.shown()
            .map(|entry| {
                if let Entry::RecordLess(action) = entry {
                    return action.schema_with(modal()).into();
                }
                let mut item = entry.to_schema();
                for (action, schema) in entry.actions().into_iter().zip(item.actions_mut()) {
                    *schema = action.schema_with(modal());
                }
                item
            })
            .collect()
    }

    /// The action named `name`, which runs on a record on the server, or the footer action that its modal
    /// offers, named after it as `publish.schedule-post`. A name that no such action has, such as a
    /// URL action's, is a `404`.
    pub fn find(&self, name: &str) -> laravel::Result<&RecordAction<U>> {
        let mut path = name.split('.');
        let first = path.next().unwrap_or_default();
        let action = self
            .actions()
            .find(|action| action.name() == first && matches!(action.kind, Kind::Run(..)))
            .ok_or_else(|| laravel::abort(404))?;
        path.try_fold(action, |action, footer| action.footer(footer))
    }

    /// What the modal of the action named `name` shows of `record` to `user`, which the modal reads
    /// as it opens: the input its fields start from, with the labels of
    /// the choices that its selects make there, its heading and description, and its
    /// content's entries. `attributes` is the record as its model serializes it.
    ///
    /// A footer action, named after its parent as `publish.schedule-post`, starts from what its
    /// [`FooterAction::fill`] reads of `input`, the parent's input, which is validated first: an
    /// invalid one is the `422` that a run would get. Each action on the way must be one that the
    /// record offers the user, or the modal is the `403` that a run would get.
    ///
    /// [`FooterAction::fill`]: super::FooterAction::fill
    pub async fn modal(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        attributes: &Value,
        name: &str,
        input: Option<Map<String, Value>>,
    ) -> laravel::Result<schema::ActionModal> {
        let action = self.offered(user, record, name).await?;
        let fill = match name.rsplit_once('.') {
            Some((parent, footer)) => {
                let input = input.unwrap_or_default();
                let parent = self.find(parent)?;
                Some(parent.footer_fill(footer, user, record, input).await?)
            }
            None => None,
        };
        let attributes = attributes.as_object().cloned().unwrap_or_default();
        action.modal(user, record, &attributes, fill).await
    }

    /// The forms of the actions' modals, their footer actions' included, by the action's name.
    pub fn modal_forms(&self) -> Vec<(&str, &FormSpec)> {
        let mut forms = Vec::new();
        for action in self.actions() {
            action.modal_forms(&mut forms);
        }
        forms.extend(
            self.record_less()
                .filter_map(|action| Some((action.name(), action.form()?))),
        );
        forms
    }

    /// The form of the modal of the action named `name`, which a request about the modal's fields
    /// reads, such as an upload's. The action, and each action on the way to a footer action such as
    /// `publish.schedule-post`, must be one that `record` offers `user`, as for its
    /// [`modal`](Self::modal): a `403` otherwise, and a `404` for an action without a form.
    pub async fn form(&self, user: &U, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<&FormSpec> {
        self.offered(user, record, name).await?.form()
    }

    async fn offered(&self, user: &U, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<&RecordAction<U>> {
        let parents = name.match_indices('.').map(|(end, _)| &name[..end]);
        for parent in parents {
            self.find(parent)?.authorize(user, record).await?;
        }
        let action = self.find(name)?;
        action.authorize(user, record).await?;
        Ok(action)
    }

    /// What each action is on `record` for `user`, by name, as the page receives it beside the
    /// record: the actions that the record hides are left out, and so are the actions that run on no
    /// record and that the user may not run. `update` is what a relation manager's related policy
    /// answers of an update of the record, which the actions that change it need too.
    pub async fn states(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        update: Option<&Access>,
    ) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
        let mut states = self.record_less_states(user).await?;
        for action in self.actions() {
            if let Some(state) = action.record_state(user, record, update).await? {
                states.insert(action.name().to_owned(), state);
            }
        }
        Ok(states)
    }

    pub(crate) fn offers(&self, name: &str) -> bool {
        self.record_less().any(|action| action.name() == name) || self.actions().any(|action| action.name() == name)
    }

    // The action named `name` as the place shows it to `user`, with its state on `record`: the policy answers for no
    // other action of the place.
    pub(crate) async fn entry_action(
        &self,
        user: &U,
        record: &ErasedRecord<'_>,
        name: &str,
        version: Option<&str>,
    ) -> laravel::Result<Option<schema::EntryAction>> {
        if let Some(action) = self.record_less().find(|action| action.name() == name) {
            return Ok(Some(schema::EntryAction {
                action: action.schema_with(&action.access(user).await?),
                state: action.page_state(user).await?,
            }));
        }
        let Some(action) = self.actions().find(|action| action.name() == name) else {
            return Ok(None);
        };
        let mut state = action.record_state(user, record, None).await?;
        if let Some(state) = state.as_mut().filter(|_| action.requires_version) {
            state.version = version.map(str::to_owned);
        }
        Ok(Some(schema::EntryAction {
            action: action.schema_with(&action.access(user).await?),
            state,
        }))
    }

    /// Whether an action of the place runs on the record as the user saw it (see
    /// [`ActionDefinition::requires_version`]), so that its state carries the record's version.
    ///
    /// [`ActionDefinition::requires_version`]: super::ActionDefinition::requires_version
    pub fn requires_version(&self) -> bool {
        self.actions().any(RecordAction::requires_version)
    }

    /// Adds `version`, the entity tag of the record's version, to the `states` of the actions
    /// that require it, which [`states`](Self::states) gave, so that their runs send it back.
    pub fn set_version(&self, states: &mut BTreeMap<String, schema::RecordActionState>, version: &str) {
        for action in self.actions().filter(|action| action.requires_version) {
            if let Some(state) = states.get_mut(action.name()) {
                state.version = Some(version.to_owned());
            }
        }
    }

    /// What each action that runs on no record is for `user`, by name, as a page without a record,
    /// such as the list, receives it: those that the user may not run are left out.
    pub async fn record_less_states(&self, user: &U) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
        record_less_states(self.record_less(), user).await
    }

    /// The badges that the actions that run on no record read for `user`, of those that the page
    /// shows, which `states` holds, as [`states`](Self::states) or
    /// [`record_less_states`](Self::record_less_states) gave them.
    pub fn badges(&self, user: &U, states: &BTreeMap<String, schema::RecordActionState>) -> ActionBadges
    where
        U: Clone,
    {
        ActionBadges::of(self.record_less(), user, states)
    }

    /// Whether one of the actions that run on no record reads a badge for the user.
    pub fn has_count_badges(&self) -> bool {
        self.record_less().any(RecordLessAction::has_count_badge)
    }

    /// The action named `name` that runs on no record and on the server. Any other name, such as a
    /// record action's or the export's, is a `404`.
    pub fn find_record_less(&self, name: &str) -> laravel::Result<&RecordLessAction<U>> {
        find_record_less(self.record_less(), name)
    }

    /// The names of the actions that run on a record, which a page without one, such as the list,
    /// can't show.
    pub fn record_action_names(&self) -> Vec<&str> {
        self.actions().map(RecordAction::name).collect()
    }

    /// What its `ReplicateAction`s leave out of their copies and take for them, in every panel, each with the action's
    /// name.
    pub(crate) fn replicas(&self) -> impl Iterator<Item = (&str, &Replica)> {
        let actions = self.entries.iter().flat_map(|(_, entry)| entry.actions());
        actions.filter_map(|action| Some((action.name(), action.replica()?)))
    }

    /// The names of the actions that run on no record, which a row can't show.
    pub fn record_less_names(&self) -> Vec<&str> {
        self.record_less().map(RecordLessAction::name).collect()
    }

    /// Whether the place shows a [`ReplicateAction`](super::ReplicateAction).
    pub(crate) fn copies_records(&self) -> bool {
        self.actions().any(|action| action.replica().is_some())
    }

    pub(crate) fn offers_impersonation(&self) -> bool {
        self.actions().any(RecordAction::impersonates)
    }

    #[cfg(feature = "dev-mcp")]
    pub(crate) fn declared_inputs(&self) -> impl Iterator<Item = (&str, Schema)> {
        let records = self
            .actions()
            .filter_map(|action| Some((action.name(), action.declared_input()?)));
        records.chain(
            self.record_less()
                .filter_map(|action| Some((action.name(), action.declared_input()?))),
        )
    }

    /// Whether the place shows the built-in action `name`, such as the export.
    pub fn has_builtin(&self, name: BuiltinActionName) -> bool {
        self.shown()
            .flat_map(Entry::ids)
            .any(|(action, _)| action == name.as_str())
    }

    /// Whether the place shows a [`DeleteAction`](super::DeleteAction) that deletes through the
    /// resource's own write, which [`delete_with`](super::DeleteAction::delete_with) replaces.
    pub(crate) fn deletes_records(&self) -> bool {
        self.actions()
            .any(|action| action.name() == BuiltinActionName::Delete.as_str() && action.replaced_delete().is_none())
    }

    fn actions(&self) -> impl Iterator<Item = &RecordAction<U>> {
        self.shown().flat_map(Entry::actions)
    }

    fn record_less(&self) -> impl Iterator<Item = &RecordLessAction<U>> {
        self.shown().filter_map(|entry| match entry {
            Entry::RecordLess(action) => Some(&**action),
            _ => None,
        })
    }
}

#[track_caller]
pub(super) fn assert_new<'a>(
    kind: &str,
    mut added: impl Iterator<Item = (&'a str, &'a str)>,
    (id, source): (&str, &str),
) {
    let Some((_, other)) = added.find(|(other, _)| *other == id) else {
        return;
    };
    assert!(other != source, "the {kind} `{id}` is added twice: add it once");
    let advice = if [other, source].iter().any(|source| source.contains("UrlAction::new(")) {
        "give the URL action another label, or declare another ID with `#[action(id = \"..\")]` on the other"
    } else {
        "declare another for one of them with `#[action(id = \"..\")]`"
    };
    panic!("the {kind}s `{other}` and `{source}` share the ID `{id}`: {advice}");
}

pub(crate) fn shows_in(panel: Option<PanelKey>) -> bool {
    let Some(panel) = panel else {
        return true;
    };
    crate::panel::current_id().is_none_or(|current| current == panel.name)
}

pub(crate) fn overlaps(first: Option<PanelKey>, second: Option<PanelKey>) -> bool {
    first.is_none() || second.is_none() || first == second
}

#[track_caller]
pub(crate) fn assert_same_panel(inner: Option<PanelKey>, panel: PanelKey) {
    if let Some(inner) = inner.filter(|inner| *inner != panel) {
        panic!(
            "`in_panel::<{}>` adds an action that `in_panel::<{}>` shows in another panel",
            panel.name, inner.name
        );
    }
}

fn with_state(
    items: Vec<schema::ActionItem>,
    states: &BTreeMap<String, schema::RecordActionState>,
) -> Vec<schema::ActionItem> {
    items
        .into_iter()
        .filter_map(|item| match item {
            schema::ActionItem::Action(action) => states.contains_key(&action.name).then(|| (*action).into()),
            schema::ActionItem::Group(mut group) => {
                group.group = with_state(group.group, states);
                (!group.group.is_empty()).then_some(schema::ActionItem::Group(group))
            }
        })
        .collect()
}

pub(super) async fn record_less_states<'a, U: Send + Sync + 'static>(
    actions: impl Iterator<Item = &'a RecordLessAction<U>>,
    user: &U,
) -> laravel::Result<BTreeMap<String, schema::RecordActionState>> {
    let mut states = BTreeMap::new();
    for action in actions {
        if let Some(state) = action.page_state(user).await? {
            states.insert(action.name().to_owned(), state);
        }
    }
    Ok(states)
}

pub(super) fn find_record_less<'a, U: Send + Sync + 'static>(
    mut actions: impl Iterator<Item = &'a RecordLessAction<U>>,
    name: &str,
) -> laravel::Result<&'a RecordLessAction<U>> {
    actions
        .find(|action| action.name() == name && action.runs_here())
        .ok_or_else(|| laravel::abort(404))
}

impl<R: ModelResource> Default for Actions<R> {
    fn default() -> Self {
        Self::new()
    }
}
