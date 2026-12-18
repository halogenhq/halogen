// laravel-rust's `#[policy]` names no ability, so the list comes from what Halogen itself checks.

use std::any::Any;
use std::future::Future;
use std::sync::Arc;

use laravel::auth::{Ability, Access as Allowed};

use super::{AnyPanel, Panel};
use crate::PanelUser;
use crate::console::doctor::is_any_user;
use crate::form::field::FieldAbility;
use crate::http::user_decisions::decided_by;
use crate::panel_id::PanelId;
use crate::resource::{BoxAbility, BoxFuture, ResourceAbility};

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
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        let admits_any_user = is_any_user::<U, F>();
        let mut rule = BoxAbility::new(rule);
        if admits_any_user {
            rule = rule.unnamed();
        }
        Self {
            rule,
            admits_any_user,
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

/// An ability that a panel checks, named `Owner::method`: the type whose method decides it, such as
/// the policy `PostPolicy` or the action `PublishPost`, or the module of a free function, and the
/// method, such as `update`. `type_name` gives a function's path, of which the name is the last two
/// segments without their generic arguments: `app::models::post::PostPolicy::view_fee` is
/// `PostPolicy::view_fee`, and `app::policies::view_fee` is `policies::view_fee`. A closure has no
/// name, so no ability stands for it.
///
/// Two owners of one name in two modules share their abilities' names, so a panel's policies take
/// names of their own.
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

    /// The ability that the function `F` decides, named by its path, or `None` for a closure.
    pub(crate) fn of_function<F: ?Sized>(takes_record: bool) -> Option<Self> {
        let (owner, method) = function_name(std::any::type_name::<F>())?;
        Some(Self {
            owner,
            method,
            takes_record,
        })
    }

    /// The own `authorize` of the action or the page `T`, as `PublishPost::authorize`.
    pub(crate) fn authorize_of<T: ?Sized>(takes_record: bool) -> Self {
        Self::own::<T>("authorize", takes_record)
    }

    /// The method `method` of the type `T` itself, named by the type, as `SettingsPage::authorize_submit`.
    pub(crate) fn own<T: ?Sized>(method: &'static str, takes_record: bool) -> Self {
        Self {
            owner: crate::boot::short_name::<T>(),
            method,
            takes_record,
        }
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

// The owner and the method of the function at `path`, as `type_name` gives it: the last two segments, without their
// generic arguments, and of `<T as Trait>::method` the method of `T`. A closure has none.
fn function_name(path: &'static str) -> Option<(&'static str, &'static str)> {
    let path = segments(path);
    if path.contains(&"{{closure}}") {
        return None;
    }
    let [.., owner, method] = path[..] else {
        return None;
    };
    let owner = match owner.strip_prefix('<').and_then(|owner| owner.strip_suffix('>')) {
        Some(qualified) => {
            let own = qualified.split(" as ").next()?;
            *segments(own).last()?
        }
        None => owner,
    };
    let unqualified = |segment: &'static str| segment.split('<').next().filter(|name| !name.is_empty());
    Some((unqualified(owner)?, unqualified(method)?))
}

// `path` split at each `::` outside its `<..>`.
fn segments(path: &str) -> Vec<&str> {
    let bytes = path.as_bytes();
    let (mut segments, mut depth, mut start, mut index) = (Vec::new(), 0usize, 0, 0);
    while index < bytes.len() {
        match bytes[index] {
            b'<' => depth += 1,
            b'>' if index == 0 || bytes[index - 1] != b'-' => depth = depth.saturating_sub(1),
            b':' if depth == 0 && bytes.get(index + 1) == Some(&b':') => {
                segments.push(&path[start..index]);
                start = index + 2;
                index += 1;
            }
            _ => {}
        }
        index += 1;
    }
    segments.push(&path[start..]);
    segments
}

/// What an ability that a panel checks guards: the panel itself, a resource's records or a page, by
/// the slug that the panel serves it at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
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

/// The abilities that a panel's parts check, each with how it answers for a user alone, which
/// [`AnyPanel::abilities`] and [`AnyPanel::allows`] read. Each part lists its own under the subject
/// that the panel sets before it.
pub struct AbilityList<'p, U> {
    subject: AbilitySubject,
    label: String,
    listed: Vec<(PanelAbility, Option<UserCheck<'p, U>>)>,
}

impl<U> std::fmt::Debug for AbilityList<'_, U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AbilityList")
            .field("subject", &self.subject)
            .finish_non_exhaustive()
    }
}

impl<'p, U: Send + Sync + 'static> AbilityList<'p, U> {
    fn new(label: String) -> Self {
        Self {
            subject: AbilitySubject::Panel,
            label,
            listed: Vec::new(),
        }
    }

    fn of(&mut self, subject: AbilitySubject, label: String) {
        self.subject = subject;
        self.label = label;
    }

    fn push(&mut self, ability: PolicyAbility, check: Option<UserCheck<'p, U>>) {
        let ability = PanelAbility {
            subject: self.subject.clone(),
            label: self.label.clone(),
            ability,
        };
        self.listed.push((ability, check));
    }

    /// Lists `ability`, which takes a record, so that only a record tells what it allows.
    pub fn record(&mut self, ability: Option<PolicyAbility>) {
        if let Some(ability) = ability {
            self.push(PolicyAbility::of_record(ability.owner, ability.method), None);
        }
    }

    /// Lists `ability`, which takes the user alone and `check` answers.
    pub fn user(
        &mut self,
        ability: Option<PolicyAbility>,
        check: impl Fn(&'p U) -> BoxFuture<'p, bool> + Send + Sync + 'p,
    ) {
        if let Some(ability) = ability {
            self.push(ability, Some(Box::new(check)));
        }
    }

    pub(crate) fn ability(&mut self, ability: Option<&'p BoxAbility<U>>) {
        if let Some(ability) = ability {
            self.user(ability.ability(), move |user| {
                Box::pin(async move { Ok(ability.check(user).await?.allowed()) })
            });
        }
    }

    pub(crate) fn field(&mut self, ability: Option<&'p FieldAbility>) {
        if let Some(ability) = ability {
            self.user(ability.ability(), move |user| {
                Box::pin(ability.allows(Some(user as &(dyn Any + Send + Sync))))
            });
        }
    }

    // Each subject's ability once, where it first shows.
    fn into_listed(self) -> Vec<(PanelAbility, Option<UserCheck<'p, U>>)> {
        let mut listed: Vec<(PanelAbility, Option<UserCheck<'p, U>>)> = Vec::with_capacity(self.listed.len());
        for (ability, check) in self.listed {
            if !listed.iter().any(|(seen, _)| seen.is(&ability)) {
                listed.push((ability, check));
            }
        }
        listed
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
    /// The checks are those that [`abilities`](AnyPanel::abilities) lists: the panel's access rule
    /// and the abilities of its own setters, such as `activity_log_page` and a navigation item's
    /// `visible_for`; each resource's policy methods, the optional ones that its policy declares
    /// among them, each record page's `policy`, each action's own `authorize` and each ability that
    /// an `x_for` setter takes, such as a field's `visible_for`; each schema page's policy method,
    /// each custom page's, handler's and dashboard's `authorize`, and their actions' and fields'
    /// abilities. A
    /// closure has no name that a role could hold, so an ability given as one runs as it is written,
    /// without the hooks. A guest skips the hooks, as a policy's `before` skips a guest.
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
    /// and the abilities of its form, table, infolist, widgets and relation managers. A page lists
    /// the method that lets a user open it, its actions' and its form's. A permissions editor lists
    /// them, grouped by their [`label`](PanelAbility::label), and
    /// [`authorize_with`](Panel::authorize_with) answers for them.
    pub fn abilities(&self) -> Vec<PanelAbility> {
        self.listed().into_iter().map(|(ability, _)| ability).collect()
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
        let listed = self.listed();
        match listed.iter().find(|(listed, _)| listed.is(ability)) {
            Some((_, Some(check))) => Ok(Some(check(user).await?)),
            _ => Ok(None),
        }
    }

    fn listed<'p>(&'p self) -> Vec<(PanelAbility, Option<UserCheck<'p, U>>)> {
        let mut list = AbilityList::new(self.brand().to_owned());
        list.ability(Some(&self.access.rule));
        if let Some(log) = &self.features.activity_log {
            list.ability(log.page.as_ref());
        }
        if let Some(authentication) = &self.auth.multi_factor_authentication {
            list.ability(authentication.required.as_ref());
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
            list.of(
                AbilitySubject::Resource(identity.slug().to_owned()),
                identity.plural_model_label(),
            );
            let authorization = resource.authorization();
            for ability in authorization.abilities() {
                let checked = match ability.method() {
                    _ if ability.takes_record() => {
                        list.record(Some(ability));
                        continue;
                    }
                    "reorder" => {
                        list.user(Some(ability), move |user| authorization.can_reorder(user));
                        continue;
                    }
                    "share_views" => {
                        list.user(Some(ability), move |user| authorization.can_share_views(user));
                        continue;
                    }
                    "view_any" => ResourceAbility::ViewAny,
                    "create" => ResourceAbility::Create,
                    "export" => ResourceAbility::Export,
                    "import" => ResourceAbility::Import,
                    _ => continue,
                };
                list.user(Some(ability), move |user| authorization.can(user, checked));
            }
            resource.schema().list_abilities(&mut list);
        }
        for page in &self.pages {
            // The home dashboard, which alone may have no title, shows the panel's own.
            let title = Some(page.title())
                .filter(|title| !title.is_empty())
                .unwrap_or_else(|| self.trans("pages.dashboard.title", &[]));
            list.of(AbilitySubject::Page(page.slug().to_owned()), title);
            page.abilities(&mut list);
        }
        list.into_listed()
    }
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
    use serde_json::Value;

    use super::*;

    #[test]
    fn an_ability_is_named_by_its_function_as_the_conformance_vectors_say() {
        let vectors: Value = serde_json::from_str(include_str!("../../../../conformance/vectors/ability-names.json"))
            .expect("the ability names' vectors are JSON");
        let cases = vectors["cases"].as_array().expect("the ability names' cases");
        assert!(!cases.is_empty());
        for case in cases {
            let path: &'static str = case["rust"]
                .as_str()
                .map(|path| &*Box::leak(path.to_owned().into_boxed_str()))
                .expect("a case's Rust path");
            let named = function_name(path).map(|(owner, method)| format!("{owner}::{method}"));
            assert_eq!(named.as_deref(), case["name"].as_str(), "{path}");
        }
    }

    #[test]
    fn a_function_item_is_named_by_its_path_and_a_closure_by_none() {
        struct PostPolicy;
        impl PostPolicy {
            fn view_fee(_: &()) -> bool {
                true
            }
        }
        fn of<F>(_: &F) -> Option<PolicyAbility> {
            PolicyAbility::of_function::<F>(false)
        }
        assert_eq!(
            of(&PostPolicy::view_fee),
            Some(PolicyAbility::new("PostPolicy", "view_fee"))
        );
        assert_eq!(of(&|_: &()| true), None);
        assert_eq!(
            PolicyAbility::new("PostPolicy", "view_fee").name(),
            "PostPolicy::view_fee"
        );
    }
}
