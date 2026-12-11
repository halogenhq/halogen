use std::any::{Any, TypeId, type_name};
use std::future::Future;

use laravel::auth::{Ability, Access};

use super::definition::{RecordFn, UserBadgeFn};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use crate::Badge;
use crate::i18n::Label;
use crate::resource::{BoxAbility, BoxFuture, ModelResource};
use crate::schema::{self, names};
use crate::url::is_safe_url;

/// A closure that gives a record's URL, or none.
pub(super) type UrlFn<M> = dyn Fn(&M) -> Option<String> + Send + Sync;

/// A closure that gives the URL that an action on no record opens for a user.
pub(super) type UserUrlFn<U> = dyn Fn(&U) -> laravel::Result<String> + Send + Sync;

/// An action that opens a page for a record of the model `M`, such as the post on the blog, rather
/// than running on the server: it has no handler and no endpoint, so nothing that it does reaches
/// the server.
///
/// ```ignore
/// UrlAction::new("View on blog")
///     .url_with(|post: &Post| post.published.then(|| format!("/blog/{}", post.slug)))
///     .open_url_in_new_tab()
/// ```
///
/// A record whose URL is `None`, or whose URL has a scheme other than `http`, `https`, `mailto` or
/// `tel`, hides the action, and so does a user whom its [`visible_for`](Self::visible_for) ability
/// denies. Its name is its label in kebab case by the contract's naming rule, such as `view-on-blog`.
pub struct UrlAction<M> {
    pub(crate) name: String,
    trigger: Trigger,
    pub(super) url: Option<Box<UrlFn<M>>>,
    open_url_in_new_tab: bool,
    pub(super) visible: Option<Box<RecordFn<M>>>,
    pub(super) ability: Option<UrlAbility>,
}

impl<M> std::fmt::Debug for UrlAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UrlAction")
            .field("name", &self.name)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .finish_non_exhaustive()
    }
}

impl<M> UrlAction<M> {
    /// An action labelled `label` that opens the record's URL, which `url_with` sets.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: names::kebab(&label),
            trigger: Trigger {
                label: Some(label.into()),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            visible: None,
            ability: None,
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// The URL the action opens for a record, relative to the panel's page or absolute, or `None`
    /// for a record that doesn't show the action.
    pub fn url_with<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(move |record| url(record).into()));
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Shows the action only on the records for which `visible_with` is true.
    pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.visible = Some(Box::new(visible));
        self
    }

    /// Shows the action only to the users whom `ability`, a policy method without a record such as
    /// `CommentPolicy::create`, allows: the page that it opens checks the same policy, so a user it
    /// denies would only reach a `403`. The panel fails to boot when `U` isn't the user of the
    /// action's resource.
    pub fn visible_for<U, Mk>(mut self, ability: impl Ability<U, (), Mk> + 'static) -> Self
    where
        U: Send + Sync + 'static,
        Mk: 'static,
    {
        self.ability = Some(UrlAbility::new(ability));
        self
    }

    /// The action as a duplicate name's panic names it, by its label: `UrlAction::new("View on blog")`.
    pub(super) fn source(&self) -> String {
        source("UrlAction", &self.trigger)
    }

    /// The trigger's label as the action gives it, which a record action words in each request's
    /// locale.
    pub(super) fn trigger_label(&self) -> Option<Label> {
        self.trigger.label.clone()
    }

    pub(super) fn to_schema(&self) -> schema::Action {
        url_schema(&self.name, &self.trigger, self.open_url_in_new_tab)
    }

    /// Whether the action has a URL to open.
    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }

    /// The action as an entry shows it beside its value on `record`, with no state on a record that
    /// hides it or gives it no URL that it may open. `None` for an action without a URL. Whether the
    /// user may see it is [`is_visible_for`](Self::is_visible_for)'s.
    pub(crate) fn on_record(&self, record: &M) -> Option<schema::EntryAction> {
        let url = self.url.as_deref()?;
        let shown = self.visible.as_ref().is_none_or(|visible| visible(record));
        Some(schema::EntryAction {
            action: self.to_schema(),
            state: safe_url(url, record)
                .filter(|_| shown)
                .map(|url| schema::RecordActionState {
                    url: Some(url),
                    ..schema::RecordActionState::default()
                }),
        })
    }

    /// Whether `user` may see the action, by its [`visible_for`](Self::visible_for) ability.
    ///
    /// # Errors
    ///
    /// When the ability fails, and a `500` when it checks another user than `user`.
    pub(crate) async fn is_visible_for(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
        match &self.ability {
            Some(ability) => ability.allows(&self.name, user).await,
            None => Ok(true),
        }
    }
}

/// An ability's check of a user, `None` for a user of another type than the ability's.
type AnyUserCheck = dyn for<'a> Fn(&'a (dyn Any + Send + Sync)) -> Option<BoxFuture<'a, Access>> + Send + Sync;

/// A [`visible_for`](UrlAction::visible_for) ability, with its user's type erased, since a URL action
/// is typed by its model alone: the resource that shows the action checks the type once, at boot.
pub(super) struct UrlAbility {
    user: TypeId,
    user_type: &'static str,
    check: Box<AnyUserCheck>,
}

impl UrlAbility {
    fn new<U, Mk>(ability: impl Ability<U, (), Mk> + 'static) -> Self
    where
        U: Send + Sync + 'static,
        Mk: 'static,
    {
        Self {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            check: Box::new(move |user| {
                let user = user.downcast_ref::<U>()?;
                Some(Box::pin(ability.check(Some(user), ())))
            }),
        }
    }

    /// Checks that the ability of the URL action `name` checks a `U`, the user of its resource.
    ///
    /// # Panics
    ///
    /// When the ability checks another user.
    pub(super) fn assert_user<U: 'static>(&self, name: &str) {
        assert!(
            self.user == TypeId::of::<U>(),
            "the URL action `{name}`'s `visible_for` checks a `{}`, but its resource's user is a `{}`",
            self.user_type,
            type_name::<U>(),
        );
    }

    /// Whether the ability of the URL action `name` allows `user`: a `500` when it checks another user.
    pub(super) async fn allows(&self, name: &str, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
        let check = (self.check)(user).ok_or_else(|| {
            laravel::abort_with(
                500,
                format!(
                    "the URL action `{name}`'s `visible_for` checks a `{}`, not the panel's user",
                    self.user_type
                ),
            )
        })?;
        Ok(check.await?.allowed())
    }
}

/// A URL action of the resource `R` on no record, such as "Pending" in the comments' list, which
/// opens the list's tab of the comments that wait for a moderator, with their count. As a
/// [`UrlAction`] does, it opens a page rather than running on the server, with no handler and no
/// endpoint. A page's header shows it, or the table's toolbar, as a
/// [`ResourceAction`](super::ResourceAction):
///
/// ```ignore
/// actions.add_resource_url(
///     ResourceUrlAction::new("Pending")
///         .badge()
///         .color(Color::Warning)
///         .url_with(|_user: &User| ListUrl::<CommentResource>::new().tab("pending").url())
///         .visible_for(CommentPolicy::create)
///         .count_badge_with(|user: User| async move { .. }),
/// )
/// ```
///
/// A URL whose scheme is other than `http`, `https`, `mailto` or `tel` hides the action, and so does a
/// user whom its [`visible_for`](Self::visible_for) ability denies. Its name is its label in kebab
/// case, as a [`UrlAction`]'s is.
pub struct ResourceUrlAction<R: ModelResource> {
    pub(crate) name: String,
    trigger: Trigger,
    url: Option<Box<UserUrlFn<R::User>>>,
    open_url_in_new_tab: bool,
    ability: Option<BoxAbility<R::User>>,
    count_badge: Option<Box<UserBadgeFn<R::User>>>,
}

impl<R: ModelResource> std::fmt::Debug for ResourceUrlAction<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResourceUrlAction")
            .field("name", &self.name)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .finish_non_exhaustive()
    }
}

/// What a [`ResourceUrlAction`] is made of, as the action on no record that it becomes takes it.
pub(super) struct ResourceUrlParts<U> {
    pub(super) schema: schema::Action,
    pub(super) label: Option<Label>,
    pub(super) url: Option<Box<UserUrlFn<U>>>,
    pub(super) ability: Option<BoxAbility<U>>,
    pub(super) count_badge: Option<Box<UserBadgeFn<U>>>,
}

impl<R: ModelResource> ResourceUrlAction<R> {
    /// An action labelled `label` that opens the URL that `url_with` gives the user.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            name: names::kebab(&label),
            trigger: Trigger {
                label: Some(label.into()),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            ability: None,
            count_badge: None,
        }
    }

    trigger_methods!();

    trigger_style_methods!();

    /// The URL that the action opens for the user, relative to the panel's page or absolute, from a
    /// typed target such as `ListUrl::<CommentResource>::new().tab("pending").url()`.
    pub fn url_with(mut self, url: impl Fn(&R::User) -> laravel::Result<String> + Send + Sync + 'static) -> Self {
        self.url = Some(Box::new(url));
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.open_url_in_new_tab = true;
        self
    }

    /// Shows the action only to the users whom `ability`, a policy method without a record such as
    /// `CommentPolicy::create`, allows.
    pub fn visible_for<Mk: 'static>(mut self, ability: impl Ability<R::User, (), Mk> + 'static) -> Self {
        self.ability = Some(BoxAbility::new(ability));
        self
    }

    /// The badge on the trigger's corner for the request's user, in place of
    /// [`count_badge`](Self::count_badge), or none, read on each request, as
    /// [`ActionDefinition::count_badge_with`](super::ActionDefinition::count_badge_with) reads an
    /// action's.
    pub fn count_badge_with<F, Fut>(mut self, badge: F) -> Self
    where
        R::User: Clone,
        F: Fn(R::User) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<Option<Badge>>> + Send + 'static,
    {
        self.count_badge = Some(Box::new(move |user| Box::pin(badge(user.clone()))));
        self
    }

    /// The action as a duplicate name's panic names it, by its label: `ResourceUrlAction::new("Pending")`.
    pub(super) fn source(&self) -> String {
        source("ResourceUrlAction", &self.trigger)
    }

    pub(super) fn into_parts(self) -> ResourceUrlParts<R::User> {
        let mut schema = url_schema(&self.name, &self.trigger, self.open_url_in_new_tab);
        schema.is_resource_action = true;
        ResourceUrlParts {
            schema,
            label: self.trigger.label,
            url: self.url,
            ability: self.ability,
            count_badge: self.count_badge,
        }
    }
}

/// A URL action as a duplicate name's panic names it, by the type `kind` and its label.
fn source(kind: &str, trigger: &Trigger) -> String {
    let label = trigger.label.as_ref().map(Label::text).unwrap_or_default();
    format!("{kind}::new({label:?})")
}

/// The schema of the URL action `name`, with its trigger.
fn url_schema(name: &str, trigger: &Trigger, open_url_in_new_tab: bool) -> schema::Action {
    let mut action = schema::Action {
        name: name.to_owned(),
        should_open_url_in_new_tab: open_url_in_new_tab,
        ..schema::Action::default()
    };
    let label = trigger.label.as_ref().map(Label::text);
    trigger.apply(&mut action, label.unwrap_or_default());
    action
}

/// The URL that `url_with` gives `record`, when it is one a URL action may open (`crate::url`).
pub(super) fn safe_url<M>(url: &UrlFn<M>, record: &M) -> Option<String> {
    url(record).filter(|url| is_safe_url(url))
}

#[cfg(test)]
mod tests {
    use laravel::auth::Access;
    use serde_json::json;

    use super::*;
    use crate::Icon;
    use crate::entries::tests::ready;

    struct Post {
        slug: &'static str,
    }

    struct Reader {
        moderates: bool,
    }

    fn moderates(reader: &Reader) -> Access {
        match reader.moderates {
            true => Access::allow(),
            false => Access::deny("Only moderators add comments."),
        }
    }

    #[test]
    fn the_name_is_the_label_in_kebab_case() {
        assert_eq!(UrlAction::<Post>::new("View on blog").name, "view-on-blog");
        assert_eq!(UrlAction::<Post>::new("  Préview — draft ").name, "préview-draft");
        assert_eq!(UrlAction::<Post>::new("Open on GitHub").name, "open-on-git-hub");
    }

    #[test]
    fn a_url_action_carries_its_trigger_and_tab() {
        let action = UrlAction::<Post>::new("View on blog")
            .icon(Icon::ExternalLink)
            .icon_button()
            .open_url_in_new_tab();
        assert_eq!(
            serde_json::to_value(action.to_schema()).unwrap(),
            json!({
                "name": "view-on-blog",
                "label": "View on blog",
                "icon": "external-link",
                "view": "iconButton",
                "requiresConfirmation": false,
                "shouldOpenUrlInNewTab": true,
            })
        );
    }

    #[test]
    fn only_safe_urls_open() {
        let action = UrlAction::<Post>::new("Open").url_with(|post| post.slug.to_owned());
        let url = action.url.as_deref().unwrap();
        for allowed in ["/blog/1", "https://example.com", "mailto:ann@example.com"] {
            assert_eq!(safe_url(url, &Post { slug: allowed }).as_deref(), Some(allowed));
        }
        for denied in ["javascript:alert(1)", " javascript:x", "data:text/html,x"] {
            assert_eq!(safe_url(url, &Post { slug: denied }), None, "{denied}");
        }
        let none = UrlAction::<Post>::new("Open").url_with(|_| None);
        assert_eq!(safe_url(none.url.as_deref().unwrap(), &Post { slug: "/" }), None);
    }

    #[test]
    fn a_denied_ability_hides_the_action() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        assert!(!ready(action.is_visible_for(&Reader { moderates: false })).unwrap());
        assert!(ready(action.is_visible_for(&Reader { moderates: true })).unwrap());
    }

    #[test]
    fn an_ability_of_another_user_is_a_server_error() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        let error = ready(action.is_visible_for(&Post { slug: "hello" })).unwrap_err();
        assert_eq!(error.status().as_u16(), 500);
    }

    #[test]
    #[should_panic(expected = "the URL action `add-comment`'s `visible_for` checks a")]
    fn an_ability_of_another_user_than_the_resources_fails_the_boot() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        action.ability.unwrap().assert_user::<Post>(&action.name);
    }
}
