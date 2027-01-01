// laravel-rust's `#[policy]` names no ability, so the list comes from what Halogen itself checks.

use std::any::{Any, TypeId};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::{Ability, Access as Allowed};

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::console::doctor::is_any_user;
use crate::form::field::FieldAbility;
use crate::http::user_decisions::decided_by;
use crate::import::Importer;
use crate::panel_id::PanelId;
use crate::resource::engine::managers::ManagesRelation;
use crate::resource::{BoxAbility, BoxFuture, Resource, ResourceAbility};
use crate::schema::names;

pub(crate) struct Access<U> {
    pub(crate) rule: BoxAbility<U>,
    pub(crate) admits_any_user: bool,
    pub(crate) authorize_with: Vec<BoxAuthorizeWith<U>>,
    // How a request's answers name a user, for the checks whose user type no bound names.
    user_key: fn(&U) -> laravel::Result<String>,
}

impl<U: PanelUser> Access<U> {
    pub(crate) fn new<F, M>(rule: F) -> Self
    where
        F: IntoAbility<U, (), M>,
    {
        Self {
            admits_any_user: is_any_user::<U, F>(),
            rule: BoxAbility::new(rule),
            authorize_with: Vec::new(),
            user_key: |user| Ok(serde_json::to_string(&user.auth_id())?),
        }
    }
}

impl<U> Clone for Access<U> {
    fn clone(&self) -> Self {
        Self {
            rule: self.rule.clone(),
            admits_any_user: self.admits_any_user,
            authorize_with: self.authorize_with.clone(),
            user_key: self.user_key,
        }
    }
}

/// An ability that a panel checks, named `Owner::method` where it is declared: the type whose method
/// decides it, such as the policy `PostPolicy` or the action `PublishPost`, or the module of a free
/// function, such as `policies`, and the method, such as `update`. [`ability!`](crate::ability) names
/// a function by its path, a resource's policy by its `policy`'s last segment, a page's `policy` by its
/// path, an action by its type, and a custom page, a dashboard and a handler by their `OWNER`.
/// `conformance/vectors/ability-names.json` holds the rule's cases: the owner is an identifier and the
/// method is in snake case, or the panel fails to boot.
///
/// Two owners of one name in two modules share their abilities' names, so a panel fails to boot when
/// two abilities of one name have different checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PolicyAbility {
    owner: &'static str,
    method: &'static str,
    takes_record: bool,
}

impl PolicyAbility {
    /// The method `method` of `owner` that takes the user alone, such as `PostPolicy::create`.
    pub const fn new(owner: &'static str, method: &'static str) -> Self {
        Self {
            owner,
            method,
            takes_record: false,
        }
    }

    /// The method `method` of `owner` that takes the user and a record, such as `PostPolicy::update`.
    pub const fn of_record(owner: &'static str, method: &'static str) -> Self {
        Self {
            owner,
            method,
            takes_record: true,
        }
    }

    /// The own `authorize` of `owner`, an action's or a page's type, such as `PublishPost::authorize`:
    /// none for an empty `owner`, which leaves the check unnamed.
    pub(crate) fn authorize(owner: &'static str, takes_record: bool) -> Option<Self> {
        (!owner.is_empty()).then_some(Self {
            owner,
            method: "authorize",
            takes_record,
        })
    }

    /// The type or the module whose method decides it, such as `PostPolicy`.
    pub fn owner(&self) -> &'static str {
        self.owner
    }

    /// The method, such as `update`.
    pub fn method(&self) -> &'static str {
        self.method
    }

    /// Its name, `Owner::method`, such as `PostPolicy::update`, which a roles plugin stores its grants by.
    pub fn name(&self) -> String {
        format!("{}::{}", self.owner, self.method)
    }

    /// Whether the method takes a record, so that only a record tells what it allows.
    pub fn takes_record(&self) -> bool {
        self.takes_record
    }
}

/// A function with the name of the ability that it decides, which [`ability!`](crate::ability)
/// writes from the function's path: `ability!(PostPolicy::view_fee)` is `PostPolicy::view_fee`
/// under the name `PostPolicy::view_fee`. Every setter that takes an ability takes one, as in
/// `visible_for(ability!(PostPolicy::view_fee))`, and the panel lists it and its
/// [`authorize_with`](Panel::authorize_with) hooks answer it. A function passed as it is runs
/// as written, under no name.
#[derive(Debug, Clone, Copy)]
pub struct NamedAbility<F> {
    function: F,
    owner: &'static str,
    method: &'static str,
}

impl<F> NamedAbility<F> {
    /// `function` under the name `owner::method`.
    pub const fn new(function: F, owner: &'static str, method: &'static str) -> Self {
        Self {
            function,
            owner,
            method,
        }
    }
}

/// The marker of a function that a setter takes as it is, under no name.
#[derive(Debug)]
pub struct Unnamed<M>(PhantomData<fn() -> M>);

/// The marker of a [`NamedAbility`].
#[derive(Debug)]
pub struct ByName<M>(PhantomData<fn() -> M>);

/// An ability that a setter takes, such as a field's `visible_for`: a policy method that checks the
/// user `U` with the arguments `A`, as it is, which runs under no name, or a [`NamedAbility`] that
/// [`ability!`](crate::ability) writes, which the panel lists and its hooks answer. `M` tells the
/// two apart.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a policy method that checks a `{U}` with the arguments `{A}`",
    note = "pass a method such as `PostPolicy::view_fee`, or name it as `ability!(PostPolicy::view_fee)` for the \
            panel to list it and its `authorize_with` hooks to answer it",
    note = "a policy method takes `&{U}` or `Option<&{U}>`, then its other arguments, and returns `bool`, `Access`, \
            or a `laravel::Result` of either; an async method's future must be `Send`"
)]
pub trait IntoAbility<U, A, M>: Copy + Send + Sync + 'static {
    /// How the function takes its arguments, as laravel-rust's `Ability` tells them apart.
    type Marker: 'static;

    /// The function that decides the ability.
    type Function: Ability<U, A, Self::Marker> + 'static;

    /// The function, with the ability's name and the function's `TypeId` when it is named.
    fn into_named(self) -> (Self::Function, Option<(PolicyAbility, TypeId)>);
}

impl<U, A, M, F> IntoAbility<U, A, Unnamed<M>> for F
where
    F: Ability<U, A, M> + 'static,
    M: 'static,
{
    type Marker = M;
    type Function = F;

    fn into_named(self) -> (F, Option<(PolicyAbility, TypeId)>) {
        (self, None)
    }
}

impl<U, A, M, F> IntoAbility<U, A, ByName<M>> for NamedAbility<F>
where
    F: Ability<U, A, M> + 'static,
    M: 'static,
{
    type Marker = M;
    type Function = F;

    fn into_named(self) -> (F, Option<(PolicyAbility, TypeId)>) {
        let ability = PolicyAbility::new(self.owner, self.method);
        (self.function, Some((ability, TypeId::of::<F>())))
    }
}

/// What decides an ability that the panel lists, which tells two abilities of one name apart: the
/// function that a name was given to, or the policy, the action or the page whose method it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Decider {
    Function(TypeId),
    Type(TypeId),
}

/// What an ability that a panel checks guards: the panel itself, a resource's records or a page, by
/// the slug that the panel serves it at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum AbilitySubject {
    /// The panel: its access rule, its navigation, its user menu, its Activity page and its own
    /// actions.
    Panel,
    /// The resource at this slug, such as `posts` or a cluster's `website/redirects`: its policy, its
    /// record pages, its actions and its form's, table's and infolist's abilities, and its relation
    /// managers'.
    Resource(String),
    /// The schema page, custom page or dashboard at this slug, such as `settings`, and its actions'
    /// and form's abilities.
    Page(String),
}

/// An ability that a panel checks: what it guards, the subject's label, and the method that decides
/// it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PanelAbility {
    subject: AbilitySubject,
    label: String,
    ability: PolicyAbility,
}

impl PanelAbility {
    /// What the ability guards.
    pub fn subject(&self) -> &AbilitySubject {
        &self.subject
    }

    /// The subject's label in the request's locale, which a permissions editor groups the abilities by:
    /// the panel's brand name, a resource's plural model label, such as "posts", or a page's title.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// The method that decides it.
    pub fn ability(&self) -> PolicyAbility {
        self.ability
    }

    // One ability of one subject, whatever its label.
    fn is(&self, other: &Self) -> bool {
        self.subject == other.subject
            && self.ability.owner == other.ability.owner
            && self.ability.method == other.ability.method
    }
}

type UserCheck<'p, U> = Box<dyn Fn(&'p U) -> BoxFuture<'p, bool> + Send + Sync + 'p>;

type Label<'p> = Box<dyn Fn() -> String + 'p>;

struct Listed<'p, U> {
    subject: usize,
    ability: PolicyAbility,
    decider: Option<Decider>,
    check: Option<UserCheck<'p, U>>,
}

/// The abilities that a panel's parts check, each with what decides it and how it answers for a user
/// alone, which [`AnyPanel::abilities`] and [`AnyPanel::allows`] read and the boot checks. Each part
/// lists its own under the subject that the panel sets before it.
pub struct AbilityList<'p, U> {
    // Each subject with its label, which only the list's reader words.
    subjects: Vec<(AbilitySubject, Label<'p>)>,
    listed: Vec<Listed<'p, U>>,
    // The panel's resources, whose policies decide their relation managers' exports and imports.
    resources: &'p [Arc<dyn Resource<U>>],
    // Each check without an `OWNER`: whose it is, before its subject.
    unnamed: Vec<(&'static str, usize)>,
}

impl<U> std::fmt::Debug for AbilityList<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AbilityList")
            .field("listed", &self.listed.len())
            .finish_non_exhaustive()
    }
}

impl<'p, U: Send + Sync + 'static> AbilityList<'p, U> {
    fn new(label: impl Fn() -> String + 'p) -> Self {
        Self {
            subjects: vec![(AbilitySubject::Panel, Box::new(label))],
            listed: Vec::new(),
            resources: &[],
            unnamed: Vec::new(),
        }
    }

    fn of(&mut self, subject: AbilitySubject, label: impl Fn() -> String + 'p) {
        self.subjects.push((subject, Box::new(label)));
    }

    fn push(&mut self, ability: PolicyAbility, decider: Option<Decider>, check: Option<UserCheck<'p, U>>) {
        self.listed.push(Listed {
            subject: self.subjects.len() - 1,
            ability,
            decider,
            check,
        });
    }

    /// Lists `ability`, which takes a record, so that only a record tells what it allows.
    pub(crate) fn record(&mut self, ability: Option<PolicyAbility>, decider: Option<Decider>) {
        if let Some(ability) = ability {
            self.push(PolicyAbility::of_record(ability.owner, ability.method), decider, None);
        }
    }

    /// Lists `ability`, which takes the user alone and `check` answers.
    pub(crate) fn user(
        &mut self,
        ability: Option<PolicyAbility>,
        decider: Option<Decider>,
        check: impl Fn(&'p U) -> BoxFuture<'p, bool> + Send + Sync + 'p,
    ) {
        if let Some(ability) = ability {
            self.push(ability, decider, Some(Box::new(check)));
        }
    }

    /// Lists the own `authorize` of the type `decider`, which its `OWNER` names, or notes that nothing does. `part` is
    /// what comes before the subject to say whose it is, such as "a handler of ", and empty for the subject's own.
    pub(crate) fn own(
        &mut self,
        part: &'static str,
        ability: Option<PolicyAbility>,
        decider: TypeId,
        check: impl Fn(&'p U) -> BoxFuture<'p, bool> + Send + Sync + 'p,
    ) {
        if ability.is_none() {
            self.unnamed.push((part, self.subjects.len() - 1));
        }
        self.user(ability, Some(Decider::Type(decider)), check);
    }

    pub(crate) fn ability(&mut self, ability: Option<&'p BoxAbility<U>>) {
        if let Some(ability) = ability {
            self.user(ability.ability(), ability.decider(), move |user| {
                Box::pin(async move { Ok(ability.check(user).await?.allowed()) })
            });
        }
    }

    pub(crate) fn field(&mut self, ability: Option<&'p FieldAbility>) {
        if let Some(ability) = ability {
            self.user(ability.ability(), ability.decider(), move |user| {
                Box::pin(ability.allows(Some(user as &(dyn Any + Send + Sync))))
            });
        }
    }

    /// Lists what `manager`'s parts check, then its export and its import, which the policy of the panel's resource
    /// of its related model decides by that policy's names.
    pub(crate) fn relation_manager(&mut self, manager: &'p dyn ManagesRelation<U>) {
        manager.list_abilities(self);
        let resources = self.resources;
        let Some(related) = resources
            .iter()
            .find(|resource| manager.related_model() == resource.identity().model())
        else {
            return;
        };
        let authorization = related.authorization();
        let decider = authorization.policy_type().map(Decider::Type);
        let is_update_only = manager.importer().is_some_and(Importer::is_update_only);
        for (ability, is_offered) in [
            (ResourceAbility::Export, manager.has_export()),
            (ResourceAbility::Import, manager.importer().is_some()),
        ] {
            if is_offered {
                self.user(authorization.policy_ability(ability), decider, move |user| {
                    authorization.policy_allows(user, ability, is_update_only)
                });
            }
        }
    }

    // Each subject's ability once, where it first shows, with the subject's label.
    fn into_listed(self) -> Vec<(PanelAbility, Option<UserCheck<'p, U>>)> {
        let labels: Vec<String> = self.subjects.iter().map(|(_, label)| label()).collect();
        let mut listed: Vec<(PanelAbility, Option<UserCheck<'p, U>>)> = Vec::with_capacity(self.listed.len());
        for entry in self.listed {
            let ability = PanelAbility {
                subject: self.subjects[entry.subject].0.clone(),
                label: labels[entry.subject].clone(),
                ability: entry.ability,
            };
            if !listed.iter().any(|(seen, _)| seen.is(&ability)) {
                listed.push((ability, entry.check));
            }
        }
        listed
    }

    // A name that the rule refuses, and one name that two checks of one kind declare.
    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut decided: Vec<(String, Decider, &AbilitySubject)> = Vec::new();
        for entry in &self.listed {
            let subject = &self.subjects[entry.subject].0;
            let name = entry.ability.name();
            if let Err(reason) = names::ability(entry.ability.owner, entry.ability.method) {
                problems.push(format!(
                    "{} checks the ability `{name}`, which names nothing: {reason}. Name an ability `Owner::method`, \
                     an identifier and a method in snake case, such as `PostPolicy::view_fee`",
                    described(subject)
                ));
                continue;
            }
            let Some(decider) = entry.decider else {
                continue;
            };
            let other = decided.iter().find(|(seen, other, _)| {
                *seen == name && std::mem::discriminant(other) == std::mem::discriminant(&decider)
            });
            match other {
                Some((_, other, other_subject)) if *other != decider => problems.push(format!(
                    "{} and {} check two abilities named `{name}`, with different checks: give one a name of its own",
                    described(other_subject),
                    described(subject)
                )),
                Some(_) => {}
                None => decided.push((name, decider, subject)),
            }
        }
        problems.dedup();
        problems
    }
}

fn described(subject: &AbilitySubject) -> String {
    match subject {
        AbilitySubject::Panel => "the panel".to_owned(),
        AbilitySubject::Resource(slug) => format!("the resource `{slug}`"),
        AbilitySubject::Page(slug) if slug.is_empty() => "the home dashboard".to_owned(),
        AbilitySubject::Page(slug) => format!("the page `{slug}`"),
    }
}

/// A hook that [`Panel::authorize_with`] runs before each of the panel's checks: an `async fn` or an
/// async closure that takes the user and the [`PolicyAbility`] that is checked, and answers
/// `Some(true)` to allow it, `Some(false)` to deny it, or `None` to let the method decide.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a hook that runs before a `{U}`'s policy checks",
    label = "expected an async closure or function that takes `&{U}` and `PolicyAbility`",
    note = "write it as `async fn grant(user: &{U}, ability: PolicyAbility) -> laravel::Result<Option<bool>>`; its \
            future must be `Send`"
)]
pub trait AuthorizeWith<'a, U: 'a>: Fn(&'a U, PolicyAbility) -> Self::Future {
    /// The hook's future.
    type Future: Future<Output = laravel::Result<Option<bool>>> + Send + 'a;
}

impl<'a, U: 'a, F, Fut> AuthorizeWith<'a, U> for F
where
    F: Fn(&'a U, PolicyAbility) -> Fut,
    Fut: Future<Output = laravel::Result<Option<bool>>> + Send + 'a,
{
    type Future = Fut;
}

pub(crate) type BoxAuthorizeWith<U> =
    Arc<dyn for<'a> Fn(&'a U, PolicyAbility) -> BoxFuture<'a, Option<bool>> + Send + Sync>;

impl<U: PanelUser, I: PanelId> Panel<U, I> {
    /// Runs `hook` before each of the panel's checks, as Laravel's `Gate::before` and a laravel-rust
    /// policy's `before` do: `Some(true)` allows the ability, `Some(false)` denies it, and `None` lets
    /// its method decide. The methods stay the panel's authorization, and the hook only answers ahead
    /// of them, such as a roles plugin that grants what an admin gave a role, by the ability's
    /// [`name`](PolicyAbility::name):
    ///
    /// ```ignore
    /// async fn granted(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    ///     Ok(Grant::find(user.id, &ability.name()).await?.map(|grant| grant.allowed))
    /// }
    ///
    /// panel.authorize_with(granted)
    /// ```
    ///
    /// The checks are those that [`abilities`](AnyPanel::abilities) lists, each by the name that it
    /// is declared with: the panel's access rule and the abilities of its own setters, such as
    /// `activity_log_page` and a navigation item's `visible_for`; each resource's policy methods, the
    /// optional ones that its policy declares among them, each record page's `policy`, each action's
    /// own `authorize` and each ability that an `x_for` setter takes, such as a field's
    /// `visible_for`; each schema page's policy method, each custom page's, handler's and dashboard's
    /// `authorize`, and their actions' and fields' abilities. A setter names its ability when it is
    /// given one with [`ability!`](crate::ability), as `visible_for(ability!(PostPolicy::view_fee))`.
    /// A function given as it is, or a closure, has no name that a role could hold, so it runs as
    /// written, without the hooks. A guest skips the hooks, as a policy's `before` skips a guest.
    ///
    /// A check whose `true` restricts the user runs without the hooks, named or not, since a hook that
    /// denies what a role lacks would lift the restriction: the second factor's
    /// [`required_for`](crate::accounts::MultiFactorAuthentication::required_for) and a table's
    /// [`read_only_for`](crate::table::Table::read_only_for).
    ///
    /// The hooks run in the order they were added, the host's and its plugins', and the first that
    /// answers decides. A request that only reads asks them once about each ability of a user.
    pub fn authorize_with<F>(mut self, hook: F) -> Self
    where
        F: for<'a> AuthorizeWith<'a, U> + Send + Sync + 'static,
    {
        self.access
            .authorize_with
            .push(Arc::new(move |user, ability| Box::pin(hook(user, ability))));
        self
    }
}

impl<U: PanelUser> AnyPanel<U> {
    /// Every ability that the panel checks, once each, in the panel's order: the panel's own, then
    /// each resource's, then each page's, its plugins' among them. A resource lists its policy's
    /// methods that its pages, writes and built-in actions call, as `view_any`, `create`, `view`,
    /// `update`, `delete`, and `restore` and `force_delete` for one that soft-deletes its records,
    /// then those of the features it has, as `export`, and the optional methods that its policy
    /// declares, as `share_views`; then its record pages' policies, its actions' own `authorize`
    /// and the abilities of its form, table, infolist, widgets and relation managers, each manager's
    /// export and import among them, by the names of its related resource's policy. A page lists
    /// the method that lets a user open it, its actions' and its form's. A permissions editor lists
    /// them, grouped by their [`label`](PanelAbility::label), and
    /// [`authorize_with`](Panel::authorize_with) answers for them.
    pub fn abilities(&self) -> Vec<PanelAbility> {
        self.listed()
            .into_listed()
            .into_iter()
            .map(|(ability, _)| ability)
            .collect()
    }

    /// What `ability`, one that [`abilities`](Self::abilities) lists, allows `user`, as the panel
    /// checks it, with the [`authorize_with`](Panel::authorize_with) hooks of the panel that serves
    /// the request first: `None` for an ability that takes a record, which only a record tells, and
    /// for one that the panel doesn't check.
    ///
    /// # Errors
    ///
    /// Fails when a method or a hook fails.
    pub async fn allows(&self, user: &U, ability: &PanelAbility) -> laravel::Result<Option<bool>> {
        if ability.ability.takes_record {
            return Ok(None);
        }
        let listed = self.listed().into_listed();
        match listed.iter().find(|(listed, _)| listed.is(ability)) {
            Some((_, Some(check))) => Ok(Some(check(user).await?)),
            _ => Ok(None),
        }
    }

    fn listed(&self) -> AbilityList<'_, U> {
        let mut list = AbilityList::new(|| self.brand().to_owned());
        list.resources = &self.resources;
        list.ability(Some(&self.access.rule));
        if let Some(log) = &self.features.activity_log {
            list.ability(log.page.as_ref());
            list.ability(log.export.as_ref());
        }
        if let Some(deletion) = &self.auth.account_deletion {
            list.ability(deletion.ability.as_ref());
        }
        if let Some(authentication) = &self.auth.multi_factor_authentication {
            for action in authentication.hosted.iter().flat_map(|hosted| hosted.actions.iter()) {
                action.abilities(&mut list);
            }
        }
        for item in &self.navigation.items {
            item.abilities(&mut list);
        }
        for item in self.navigation.user_menu_groups.iter().flatten() {
            item.abilities(&mut list);
        }
        for hook in &self.assets.render_hooks {
            list.ability(hook.visible.as_ref());
        }
        if let Some(assistant) = &self.ai.assistant {
            assistant.abilities(&mut list);
        }
        for action in &self.actions {
            action.abilities(&mut list);
        }
        for widget in &self.widgets {
            widget.list_abilities(&mut list);
        }
        for resource in &self.resources {
            let identity = resource.identity();
            list.of(AbilitySubject::Resource(identity.slug().to_owned()), move || {
                identity.plural_model_label()
            });
            let authorization = resource.authorization();
            let decider = authorization.policy_type().map(Decider::Type);
            for ability in authorization.abilities() {
                let checked = match ability.method() {
                    _ if ability.takes_record() => {
                        list.record(Some(ability), decider);
                        continue;
                    }
                    "reorder" => {
                        list.user(Some(ability), decider, move |user| authorization.can_reorder(user));
                        continue;
                    }
                    "share_views" => {
                        list.user(Some(ability), decider, move |user| authorization.can_share_views(user));
                        continue;
                    }
                    "view_any" => ResourceAbility::ViewAny,
                    "create" => ResourceAbility::Create,
                    "export" => ResourceAbility::Export,
                    "import" => ResourceAbility::Import,
                    _ => continue,
                };
                list.user(Some(ability), decider, move |user| authorization.can(user, checked));
            }
            resource.schema().list_abilities(&mut list);
        }
        for page in &self.pages {
            // The home dashboard, which alone may have no title, shows the panel's own.
            list.of(AbilitySubject::Page(page.slug().to_owned()), move || {
                Some(page.title())
                    .filter(|title| !title.is_empty())
                    .unwrap_or_else(|| self.trans("pages.dashboard.title", &[]))
            });
            page.abilities(&mut list);
        }
        list
    }
}

/// What keeps the panel's abilities from booting: a name that names nothing, and two abilities of one
/// name with different checks, which a role's grant of the name would both answer.
pub(crate) fn problems<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    panel.listed().problems()
}

/// The pages, dashboards and handlers whose `authorize` the panel's hooks don't answer, for want of an `OWNER`: none in
/// a panel without a hook.
pub(crate) fn unnamed<U: PanelUser>(panel: &AnyPanel<U>) -> Vec<String> {
    if panel.access.authorize_with.is_empty() {
        return Vec::new();
    }
    let list = panel.listed();
    let mut unnamed: Vec<String> = list
        .unnamed
        .iter()
        .map(|(part, subject)| format!("{part}{}", described(&list.subjects[*subject].0)))
        .collect();
    // A page's handlers come one after the other.
    unnamed.dedup();
    unnamed
}

impl<U: Send + Sync + 'static> AnyPanel<U> {
    pub(crate) async fn before(&self, user: &U, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
        for hook in &self.access.authorize_with {
            if let Some(allowed) = hook(user, ability).await? {
                return Ok(Some(allowed));
            }
        }
        Ok(None)
    }
}

pub(crate) async fn before<U: Send + Sync + 'static>(
    user: &U,
    ability: PolicyAbility,
) -> laravel::Result<Option<bool>> {
    if laravel::context::Context::current().is_none() {
        return Ok(None);
    }
    match super::current::<U>().await {
        Ok(panel) => panel.before(user, ability).await,
        Err(_) => Ok(None),
    }
}

/// What `check` says of `user` in `ability`, an ability that a setter took, after the request's
/// panel's hooks, once while the request only reads, as a policy's methods answer. `check` alone
/// answers a guest, a closure, and a check outside a panel's request.
pub(crate) async fn checked<U: Send + Sync + 'static>(
    ability: Option<PolicyAbility>,
    user: Option<&U>,
    check: impl Future<Output = laravel::Result<Allowed>> + Send,
) -> laravel::Result<Allowed> {
    let (Some(ability), Some(user)) = (ability, user) else {
        return check.await;
    };
    if laravel::context::Context::current().is_none() {
        return check.await;
    }
    let Ok(panel) = super::current::<U>().await else {
        return check.await;
    };
    let hooked = async {
        match panel.before(user, ability).await? {
            Some(allowed) => Ok(Allowed::from(allowed)),
            None => check.await,
        }
    };
    decided_by(ability, Some((panel.access.user_key)(user)?), hooked).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::FixtureUser;

    struct PostPolicy;

    impl PostPolicy {
        fn view_fee(_: &FixtureUser) -> bool {
            true
        }
    }

    mod other {
        pub(super) struct PostPolicy;

        impl PostPolicy {
            pub(super) fn view_fee(_: &crate::testing::FixtureUser) -> bool {
                false
            }
        }
    }

    fn named<F: IntoAbility<FixtureUser, (), M>, M>(ability: F) -> Option<(PolicyAbility, TypeId)> {
        ability.into_named().1
    }

    #[test]
    fn a_named_function_carries_its_name_and_a_plain_one_none() {
        let (ability, _) =
            named(NamedAbility::new(PostPolicy::view_fee, "PostPolicy", "view_fee")).expect("a named ability");
        assert_eq!(ability, PolicyAbility::new("PostPolicy", "view_fee"));
        assert_eq!(ability.name(), "PostPolicy::view_fee");
        assert!(named(PostPolicy::view_fee).is_none());
        assert!(named(|_: &FixtureUser| true).is_none());
    }

    #[test]
    fn a_malformed_name_and_two_checks_of_one_name_fail_the_boot() {
        let ours = BoxAbility::new(NamedAbility::new(PostPolicy::view_fee, "PostPolicy", "view_fee"));
        let theirs = BoxAbility::new(NamedAbility::new(other::PostPolicy::view_fee, "PostPolicy", "view_fee"));
        let malformed = BoxAbility::new(NamedAbility::new(PostPolicy::view_fee, "PostPolicy", "viewFee"));
        let mut list = AbilityList::<FixtureUser>::new(String::new);
        list.ability(Some(&ours));
        list.ability(Some(&ours));
        assert!(list.problems().is_empty(), "one check under one name is one ability");
        list.ability(Some(&theirs));
        list.ability(Some(&malformed));
        let problems = list.problems();
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            problems[0].contains("two abilities named `PostPolicy::view_fee`"),
            "{problems:?}"
        );
        assert!(problems[1].contains("the method isn't in snake case"), "{problems:?}");
    }
}
