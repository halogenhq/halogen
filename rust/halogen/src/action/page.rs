//! The actions in a page's header, schema or custom, which run on no record.

use std::any::type_name;
use std::collections::BTreeMap;
use std::future::Future;
use std::marker::PhantomData;

use laravel::auth::Access;
use serde_json::{Map, Value};

use super::record_less::{RecordLessAction, Runner};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use super::{
    ActionDefinition, ActionName, ActionResult, Input, Relationships, assert_not_builtin, assert_same_panel, overlaps,
    shows_in,
};
use crate::form::{FileRules, Form};
use crate::page::PanelPage;
use crate::panel_id::PanelKey;
use crate::resource::exposed::{ActionTarget, ExposedAction};
use crate::resource::{BoxFuture, PageHeader};
use crate::schema::{self, DropdownPlacement};
use crate::{PanelId, Width};

/// An action in the header of the page `P`, a schema [`Page`](crate::Page) or a
/// [`CustomPage`](crate::custom::CustomPage), such as sending a test email from a settings page. It
/// runs on no record: `authorize` decides whether the user may run it, and `handle` runs it
/// with the input its modal collects.
///
/// ```ignore
/// #[derive(Action)]
/// pub struct RegenerateApiToken;
///
/// impl PageAction<ProfilePage> for RegenerateApiToken {
///     type Input = ();
///
///     fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
///         definition.icon(Icon::KeyRound).requires_confirmation()
///     }
///
///     async fn authorize(_user: &User) -> laravel::Result<Access> {
///         Ok(Access::allow())
///     }
///
///     async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
///         user.clone().update().api_token(Some(laravel::str::random(40))).await?;
///         Ok(ActionResult::none())
///     }
/// }
/// ```
///
/// The page lists it in `fn header_actions(actions: PageActions<Self>) -> PageActions<Self>`, as
/// `actions.add::<RegenerateApiToken>()`, or in a [`PageActionGroup`]'s menu there. It runs in a
/// database transaction when the panel's [`database_transactions`](crate::Panel::database_transactions)
/// is on, as the page's submit does.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an action of the page `{P}`",
    label = "no `impl halogen::action::PageAction<{P}>` for this type",
    note = "implement `halogen::action::PageAction<{P}>` for `{Self}`, and add it to the page's `header_actions`"
)]
pub trait PageAction<P: PanelPage>: ActionName + Send + Sync + 'static {
    /// What the action's modal collects, which `handle` receives: `()` for no modal, or a struct
    /// that derives `halogen::Input`.
    type Input: Input;

    /// How the action shows, built on `definition`. Its `visible` and `disabled` closures receive `&()`.
    fn definition(definition: ActionDefinition<(), Self::Input>) -> ActionDefinition<(), Self::Input>;

    /// Whether `user` may run the action. A user it denies doesn't see the action, and a request that
    /// runs it anyway gets a `403` with the denial's message.
    fn authorize(user: &P::User) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Runs the action, with the modal's validated `input`.
    fn handle(user: &P::User, input: Self::Input) -> impl Future<Output = laravel::Result<ActionResult>> + Send;
}

/// The actions in the header of the page `P`, schema or custom, in their order, each on its own or in
/// a [`PageActionGroup`]'s menu. Those that [`in_panel`](Self::in_panel) adds show in one panel only.
pub struct PageActions<P: PanelPage> {
    entries: Vec<(Option<PanelKey>, Entry<P>)>,
}

impl<P: PanelPage> std::fmt::Debug for PageActions<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageActions").finish_non_exhaustive()
    }
}

impl<P: PanelPage> PageActions<P> {
    /// No actions.
    pub fn new() -> Self {
        Self { entries: Vec::new() }
    }

    /// Adds the action `A`.
    ///
    /// # Panics
    ///
    /// When the page has an action of the same name, when `A` takes the name of a built-in action, or
    /// when the action's modal can't be submitted: its fields' conditions read one another in a
    /// cycle, or a field is `unique`, or a relationship select, which needs a resource of its records.
    pub fn add<A: PageAction<P>>(self) -> Self {
        self.add_with::<A>(|definition| definition)
    }

    /// Adds the action `A`, with its definition as `configure` changes it, such as its label or its
    /// icon on this page: `actions.add_with::<PitchTalk>(|action| action.label("Pitch a talk"))`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does.
    pub fn add_with<A: PageAction<P>>(
        mut self,
        configure: impl FnOnce(ActionDefinition<(), A::Input>) -> ActionDefinition<(), A::Input>,
    ) -> Self {
        let action = typed::<A, P>(configure);
        assert_new(self.actions_in(None), &action);
        self.entries.push((None, Entry::Action(Box::new(action))));
        self
    }

    /// Adds `group`, whose actions show together in one menu.
    ///
    /// # Panics
    ///
    /// When the page has an action of the same name as one of the group's.
    pub fn group(mut self, group: PageActionGroup<P>) -> Self {
        for action in group.actions() {
            assert_new(self.actions_in(None), action);
        }
        self.entries.push((None, Entry::Group(Box::new(group))));
        self
    }

    /// Adds the actions that `actions` adds, to show and run in the panel `P2` alone, for a page that
    /// several panels register, as [`Actions::in_panel`](super::Actions::in_panel) does for a
    /// resource's: another panel neither shows them nor runs them, and a run posted there is a `404`.
    ///
    /// # Panics
    ///
    /// As [`add`](Self::add) does, when an action of the same name shows in `P2` already, and when
    /// `actions` adds an action for another panel with a nested `in_panel`.
    pub fn in_panel<P2: PanelId>(mut self, actions: impl FnOnce(Self) -> Self) -> Self {
        let panel = PanelKey::of::<P2>();
        for (inner, entry) in actions(Self::new()).entries {
            assert_same_panel(inner, panel);
            for action in entry.actions() {
                assert_new(self.actions_in(Some(panel)), action);
            }
            self.entries.push((Some(panel), entry));
        }
        self
    }

    /// The actions that show in `panel` too, or every action without one.
    fn actions_in(&self, panel: Option<PanelKey>) -> Vec<&RecordLessAction<P::User>> {
        self.entries
            .iter()
            .filter(|(other, _)| overlaps(*other, panel))
            .flat_map(|(_, entry)| entry.actions())
            .collect()
    }

    /// The entries that the panel serving the request shows, or every entry outside a panel's request.
    fn shown(&self) -> Vec<&Entry<P>> {
        self.entries
            .iter()
            .filter(|(panel, _)| shows_in(*panel))
            .map(|(_, entry)| entry)
            .collect()
    }

    /// The actions as the schema has them, with every field of their modals.
    pub(crate) fn to_schema(&self) -> Vec<schema::ActionItem> {
        self.shown().into_iter().map(Entry::to_schema).collect()
    }

    /// The header as `user` sees it: the actions that the page shows them, with their modals as they
    /// may see them, and the groups that keep one of them at least, and what each action is for them,
    /// disabled with its tooltip or denied with its notification, by name.
    pub(crate) async fn header_for(&self, user: &P::User) -> laravel::Result<PageHeader> {
        let mut states = BTreeMap::new();
        let actions = items_for(self.shown(), user, &mut states).await?;
        Ok(PageHeader { actions, states })
    }

    /// Runs the action named `name` for `user` with the modal's `input` on the page at `path`, once it
    /// checks that the page offers it to `user`: an unknown action is a `404`, and one that is hidden,
    /// disabled or denied a `403`. A run over the action's rate limit is a `429`.
    pub(crate) async fn run(
        &self,
        user: &P::User,
        path: &str,
        name: &str,
        input: Map<String, Value>,
    ) -> laravel::Result<ActionResult> {
        let action = self.find(name)?;
        action.authorize(user).await?;
        action.throttle(user, &format!("page:{}", P::SLUG)).await?;
        action
            .run(user, input, &Relationships::for_page_action(path, name))
            .await
    }

    /// The rules of the file field at `path` of the modal of the action named `name`, for which
    /// `user` uploads a file, once it checks that the page offers the action to them, as a run does.
    pub(crate) async fn upload_rules(&self, user: &P::User, name: &str, path: &str) -> laravel::Result<FileRules> {
        self.find(name)?.upload_rules(user, path).await
    }

    /// The action named `name` as a client outside the panel's pages runs it, with the JSON Schema
    /// of the input that `user` gives it. An unknown action is a `404`.
    pub(crate) async fn exposed(&self, user: &P::User, name: &str) -> laravel::Result<ExposedAction> {
        let action = self.find(name)?;
        let input = action.input_json_schema(user).await?.map(schemars::Schema::to_value);
        Ok(ExposedAction::of(
            action.localized_schema(),
            ActionTarget::Resource,
            action.is_destructive(),
            input,
        ))
    }

    fn find(&self, name: &str) -> laravel::Result<&RecordLessAction<P::User>> {
        self.shown()
            .into_iter()
            .flat_map(Entry::actions)
            .find(|action| action.name() == name)
            .ok_or_else(|| laravel::abort(404))
    }
}

impl<P: PanelPage> Default for PageActions<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// Actions of a page's header shown together in one menu, whose trigger is an icon button unless
/// [`button`](Self::button) or [`link`](Self::link) shows it otherwise. A group added to the group
/// with [`group`](Self::group) is a section of the menu, set apart from the others by a divider.
///
/// ```ignore
/// actions.add::<InviteStaff>().group(
///     PageActionGroup::new()
///         .label("Upkeep")
///         .icon(Icon::Wrench)
///         .button()
///         .add::<PurgeCache>()
///         .add::<RebuildSearchIndex>(),
/// )
/// ```
///
/// The menu shows the actions that the user may see, and a group that hides every action from the
/// user doesn't show.
pub struct PageActionGroup<P: PanelPage> {
    trigger: Trigger,
    dropdown_placement: Option<DropdownPlacement>,
    dropdown_width: Option<Width>,
    entries: Vec<Entry<P>>,
}

impl<P: PanelPage> std::fmt::Debug for PageActionGroup<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PageActionGroup").finish_non_exhaustive()
    }
}

impl<P: PanelPage> PageActionGroup<P> {
    /// A group with no actions.
    pub fn new() -> Self {
        Self {
            trigger: Trigger::default(),
            dropdown_placement: None,
            dropdown_width: None,
            entries: Vec::new(),
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// Adds the action `A` to the menu.
    ///
    /// # Panics
    ///
    /// As [`PageActions::add`] does.
    pub fn add<A: PageAction<P>>(self) -> Self {
        self.add_with::<A>(|definition| definition)
    }

    /// Adds the action `A` to the menu, with its definition as `configure` changes it.
    ///
    /// # Panics
    ///
    /// As [`PageActions::add`] does.
    pub fn add_with<A: PageAction<P>>(
        mut self,
        configure: impl FnOnce(ActionDefinition<(), A::Input>) -> ActionDefinition<(), A::Input>,
    ) -> Self {
        let action = typed::<A, P>(configure);
        assert_new(self.actions(), &action);
        self.entries.push(Entry::Action(Box::new(action)));
        self
    }

    /// Adds `section`'s actions to the menu as a section of their own, set apart from the actions
    /// around them by a divider, under its label when it has one.
    ///
    /// # Panics
    ///
    /// When the group has an action of the same name as one of the section's.
    pub fn group(mut self, section: PageActionGroup<P>) -> Self {
        for action in section.actions() {
            assert_new(self.actions(), action);
        }
        self.entries.push(Entry::Group(Box::new(section)));
        self
    }

    /// Where the menu opens beside its trigger. It opens below the trigger, up to its end, by default.
    pub fn dropdown_placement(mut self, placement: DropdownPlacement) -> Self {
        self.dropdown_placement = Some(placement);
        self
    }

    /// How wide the menu is, which defaults to its longest label.
    pub fn dropdown_width(mut self, width: Width) -> Self {
        self.dropdown_width = Some(width);
        self
    }

    fn actions(&self) -> Vec<&RecordLessAction<P::User>> {
        self.entries.iter().flat_map(Entry::actions).collect()
    }

    fn to_schema(&self, group: Vec<schema::ActionItem>) -> schema::ActionGroup {
        schema::ActionGroup {
            group,
            dropdown_placement: self.dropdown_placement,
            dropdown_width: self.dropdown_width,
            ..self.trigger.to_group()
        }
    }
}

impl<P: PanelPage> Default for PageActionGroup<P> {
    fn default() -> Self {
        Self::new()
    }
}

/// An action of a page's header, or a menu of them.
enum Entry<P: PanelPage> {
    Action(Box<RecordLessAction<P::User>>),
    Group(Box<PageActionGroup<P>>),
}

impl<P: PanelPage> Entry<P> {
    fn actions(&self) -> Vec<&RecordLessAction<P::User>> {
        match self {
            Self::Action(action) => vec![action.as_ref()],
            Self::Group(group) => group.actions(),
        }
    }

    fn to_schema(&self) -> schema::ActionItem {
        match self {
            Self::Action(action) => action.schema.clone().into(),
            Self::Group(group) => {
                schema::ActionItem::Group(group.to_schema(group.entries.iter().map(Self::to_schema).collect()))
            }
        }
    }
}

/// The items of `entries` that `user` sees: the actions the page shows them, whose `states` it adds
/// by name, and the groups that keep one of them at least.
fn items_for<'a, P: PanelPage>(
    entries: Vec<&'a Entry<P>>,
    user: &'a P::User,
    states: &'a mut BTreeMap<String, schema::RecordActionState>,
) -> BoxFuture<'a, Vec<schema::ActionItem>> {
    Box::pin(async move {
        let mut items = Vec::new();
        for entry in entries {
            match entry {
                Entry::Action(action) => {
                    if let Some(state) = action.page_state(user).await? {
                        items.push(action.schema_for(user).await?.into());
                        states.insert(action.name().to_owned(), state);
                    }
                }
                Entry::Group(group) => {
                    let section = items_for(group.entries.iter().collect(), user, &mut *states).await?;
                    if !section.is_empty() {
                        items.push(schema::ActionItem::Group(group.to_schema(section)));
                    }
                }
            }
        }
        Ok(items)
    })
}

#[track_caller]
fn assert_new<U: Send + Sync + 'static>(actions: Vec<&RecordLessAction<U>>, action: &RecordLessAction<U>) {
    super::actions::assert_new(
        "action",
        actions.into_iter().map(|other| (other.name(), other.source())),
        (action.name(), action.source()),
    );
}

/// The page action `A`, typed for its page.
///
/// # Panics
///
/// As [`PageActions::add`] does.
#[track_caller]
fn typed<A: PageAction<P>, P: PanelPage>(
    configure: impl FnOnce(ActionDefinition<(), A::Input>) -> ActionDefinition<(), A::Input>,
) -> RecordLessAction<P::User> {
    assert_not_builtin::<A>(A::NAME);
    let (action, form) = RecordLessAction::defined(
        A::NAME,
        type_name::<A>(),
        configure(A::definition(ActionDefinition::new())),
    );
    if let Some(field) = form
        .iter()
        .flat_map(Form::fields)
        .find(|field| field.relationship().is_some())
    {
        panic!(
            "the action `{}` can't show the relationship select `{}`: a page has no resource of its records",
            A::NAME,
            field.name(),
        );
    }
    action.with_runner(Box::new(Typed::<A, P> {
        form,
        action: PhantomData,
    }))
}

struct Typed<A: PageAction<P>, P: PanelPage> {
    form: Option<Form<A::Input>>,
    action: PhantomData<fn() -> (A, P)>,
}

impl<A: PageAction<P>, P: PanelPage> Runner<P::User> for Typed<A, P> {
    fn authorize<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Access> {
        Box::pin(A::authorize(user))
    }

    fn modal_for<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, Option<Vec<schema::Component>>> {
        Box::pin(super::run::modal_for(self.form.as_ref(), user))
    }

    fn input_json_schema<'a>(&'a self, user: &'a P::User) -> BoxFuture<'a, schemars::Schema> {
        Box::pin(super::run::input_json_schema(self.form.as_ref(), user))
    }

    fn run<'a>(
        &'a self,
        user: &'a P::User,
        input: Map<String, Value>,
        relationships: &'a Relationships<'a, P::User>,
    ) -> BoxFuture<'a, ActionResult> {
        Box::pin(async move {
            let (input, files) =
                super::run::validate_with_files(self.form.as_ref(), user, input, relationships).await?;
            // The run is inside the page's transaction, so its uploads go once that commits.
            let ran = A::handle(user, input).await;
            crate::model_database::settle(files, ran.is_ok()).await?;
            ran
        })
    }

    fn upload_rules<'a>(&'a self, user: &'a P::User, path: &'a str) -> BoxFuture<'a, FileRules> {
        Box::pin(super::run::modal_upload_rules(self.form.as_ref(), user, path))
    }
}
