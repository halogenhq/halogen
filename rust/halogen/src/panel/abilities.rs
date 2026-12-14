//! The abilities that a panel checks, which [`AnyPanel::abilities`] lists for a permissions editor,
//! and the hooks that [`Panel::authorize_with`] runs before each of them.
//!
//! laravel-rust's `#[policy]` names no ability, so the list comes from what Halogen itself checks:
//! each resource's policy methods that its pages, writes and built-in actions call, as
//! `#[halogen::resource(policy = PostPolicy)]` names them, each schema page's, as
//! `#[halogen::page(policy = SettingsPolicy::view)]` names it, and each custom page's own
//! `authorize`, by the page's type.

use std::future::Future;
use std::sync::Arc;

use laravel::auth::{Ability, Authenticatable};
use serde::Serialize;

use super::{AnyPanel, Panel};
use crate::console::doctor::is_any_user;
use crate::panel_id::PanelId;
use crate::resource::{BoxAbility, BoxFuture, ResourceAbility};

/// Who may use the panel: its access rule, and the hooks that answer before its policies.
pub(crate) struct Access<U> {
    pub(crate) rule: BoxAbility<U>,
    /// Whether `rule` is [`any_user`](super::any_user), which `halogen:doctor` flags outside local
    /// development.
    pub(crate) admits_any_user: bool,
    pub(crate) authorize_with: Vec<BoxAuthorizeWith<U>>,
}

impl<U: Authenticatable + Serialize> Access<U> {
    pub(crate) fn new<F, M>(rule: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        Self {
            rule: BoxAbility::new(rule),
            admits_any_user: is_any_user::<U, F>(),
            authorize_with: Vec::new(),
        }
    }
}

impl<U> Clone for Access<U> {
    fn clone(&self) -> Self {
        Self {
            rule: self.rule.clone(),
            admits_any_user: self.admits_any_user,
            authorize_with: self.authorize_with.clone(),
        }
    }
}

/// One method of a policy, as Halogen checks it: the policy's type, by its name as the resource or
/// the page names it, such as `PostPolicy`, and the method's, such as `update`.
///
/// Two policies of one name in two modules share their abilities' names, so a panel's policies
/// take names of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PolicyAbility {
    policy: &'static str,
    name: &'static str,
    takes_record: bool,
}

impl PolicyAbility {
    /// The method `name` of `policy` that takes the user alone, such as `PostPolicy::create`.
    pub const fn new(policy: &'static str, name: &'static str) -> Self {
        Self {
            policy,
            name,
            takes_record: false,
        }
    }

    /// The method `name` of `policy` that takes the user and a record, such as `PostPolicy::update`.
    pub const fn of_record(policy: &'static str, name: &'static str) -> Self {
        Self {
            policy,
            name,
            takes_record: true,
        }
    }

    /// The policy's name, such as `PostPolicy`.
    pub fn policy(&self) -> &'static str {
        self.policy
    }

    /// The method's name, such as `update`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Whether the method takes a record, so that only a record tells what it allows.
    pub fn takes_record(&self) -> bool {
        self.takes_record
    }
}

/// What an ability that a panel checks guards: a resource's records or a page, by the slug that
/// the panel serves it at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AbilitySubject {
    /// The resource at this slug, such as `posts` or a cluster's `website/redirects`.
    Resource(String),
    /// The schema or custom page at this slug, such as `settings`.
    Page(String),
}

/// An ability that a panel checks: what it guards, and the policy method that decides it.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PanelAbility {
    subject: AbilitySubject,
    ability: PolicyAbility,
}

impl PanelAbility {
    /// What the ability guards.
    pub fn subject(&self) -> &AbilitySubject {
        &self.subject
    }

    /// The policy method that decides it.
    pub fn ability(&self) -> PolicyAbility {
        self.ability
    }
}

/// A hook that [`Panel::authorize_with`] runs before the panel's policy checks: an `async fn` or an
/// async closure that takes the user and the [`PolicyAbility`] that is checked, and answers
/// `Some(true)` to allow it, `Some(false)` to deny it, or `None` to let the policy decide.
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

/// A hook of [`Panel::authorize_with`], its type erased.
pub(crate) type BoxAuthorizeWith<U> =
    Arc<dyn for<'a> Fn(&'a U, PolicyAbility) -> BoxFuture<'a, Option<bool>> + Send + Sync>;

impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Runs `hook` before each of the panel's policy checks, as Laravel's `Gate::before` and a
    /// laravel-rust policy's `before` do: `Some(true)` allows the ability, `Some(false)` denies it,
    /// and `None` lets the policy decide. The policies stay the panel's authorization, and the hook
    /// only answers ahead of them, such as a roles plugin that grants what an admin gave a role:
    ///
    /// ```ignore
    /// async fn granted(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    ///     Ok(Grant::find(user.id, ability.policy(), ability.name()).await?.map(|grant| grant.allowed))
    /// }
    ///
    /// panel.authorize_with(granted)
    /// ```
    ///
    /// The checks are those that [`abilities`](AnyPanel::abilities) lists: each resource's policy
    /// methods, as its pages, writes and built-in actions call them, each schema page's, and each
    /// custom page's `authorize`, as `ReportsPage::authorize`. A guest skips the hooks, as a policy's
    /// `before` skips a guest. An action's own `authorize` and an `x_for` setter's ability run as
    /// they are written.
    ///
    /// The hooks run in the order they were added, the host's and its plugins', and the first that
    /// answers decides.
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

impl<U: Send + Sync + 'static> AnyPanel<U> {
    /// Every ability that the panel checks, in the order of its resources and pages, its plugins'
    /// among them: for each resource, the policy methods that its pages, writes and built-in actions
    /// call, as `view_any`, `create`, `view`, `update`, `delete`, and `restore` and `force_delete`
    /// for one that soft-deletes its records, then those of the features it has, as `export`; for
    /// each schema page, the policy method that lets a user open it; and for each custom page, its
    /// `authorize`. A permissions editor lists them, and [`authorize_with`](Panel::authorize_with)
    /// answers for them.
    pub fn abilities(&self) -> Vec<PanelAbility> {
        let resources = self.resources.iter().flat_map(|resource| {
            let slug = resource.identity().slug().to_owned();
            resource
                .authorization()
                .abilities()
                .into_iter()
                .map(move |ability| PanelAbility {
                    subject: AbilitySubject::Resource(slug.clone()),
                    ability,
                })
        });
        let pages = self.pages.iter().filter_map(|page| {
            Some(PanelAbility {
                subject: AbilitySubject::Page(page.slug().to_owned()),
                ability: page.ability()?,
            })
        });
        resources.chain(pages).collect()
    }

    /// What `ability`, one that [`abilities`](Self::abilities) lists, allows `user`, as the panel's
    /// pages check it, with the [`authorize_with`](Panel::authorize_with) hooks of the panel that
    /// serves the request first: `None` for an ability that takes a record, which only a record
    /// tells, and for one that the panel doesn't check.
    ///
    /// # Errors
    ///
    /// Fails when a policy method or a hook fails.
    pub async fn allows(&self, user: &U, ability: &PanelAbility) -> laravel::Result<Option<bool>> {
        if ability.ability.takes_record {
            return Ok(None);
        }
        match &ability.subject {
            AbilitySubject::Resource(slug) => {
                let Some(resource) = self
                    .resources
                    .iter()
                    .find(|resource| resource.identity().slug() == slug)
                else {
                    return Ok(None);
                };
                let checked = match ability.ability.name {
                    "view_any" => ResourceAbility::ViewAny,
                    "create" => ResourceAbility::Create,
                    "export" => ResourceAbility::Export,
                    "import" => ResourceAbility::Import,
                    _ => return Ok(None),
                };
                Ok(Some(resource.authorization().can(user, checked).await?))
            }
            AbilitySubject::Page(slug) => match self.pages.iter().find(|page| page.slug() == slug) {
                Some(page) => Ok(Some(page.authorize(user).await?.allowed())),
                None => Ok(None),
            },
        }
    }

    /// What the hooks of [`authorize_with`](Panel::authorize_with) answer for `user`'s `ability`:
    /// the first answer, or `None` when every hook lets the policy decide.
    pub(crate) async fn before(&self, user: &U, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
        for hook in &self.access.authorize_with {
            if let Some(allowed) = hook(user, ability).await? {
                return Ok(Some(allowed));
            }
        }
        Ok(None)
    }
}

/// What the hooks of the panel that serves the request, or that queued the job, answer for `user`'s
/// `ability` before its policy decides (see [`Panel::authorize_with`]). Outside an application, as
/// in a unit test that calls a policy check directly, no panel has hooks, and the policy decides.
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
