use std::any::{Any, TypeId, type_name};
use std::future::Future;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::auth::{Ability, Access};

use super::definition::{UserBadgeFn, Words};
use super::trigger::{Trigger, trigger_methods, trigger_style_methods};
use crate::i18n::Label;
use crate::page::PanelPage;
use crate::panel::{AbilityList, Decider};
use crate::resource::{BoxAbility, BoxFuture, ErasedRecord, ModelResource, RecordFn};
use crate::schema::{self, names};
use crate::url::is_safe_url;
use crate::{Badge, PolicyAbility};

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
    spec: UrlActionSpec,
    model: PhantomData<fn() -> M>,
}

/// What the panel reads of a URL action.
pub struct UrlActionSpec {
    pub(crate) name: String,
    trigger: Trigger,
    pub(super) url: Option<RecordFn<Option<String>>>,
    open_url_in_new_tab: bool,
    pub(super) visible: Option<RecordFn<bool>>,
    pub(super) ability: Option<UrlAbility>,
}

impl std::fmt::Debug for UrlActionSpec {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UrlActionSpec")
            .field("name", &self.name)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .finish_non_exhaustive()
    }
}

impl<M> std::fmt::Debug for UrlAction<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_tuple("UrlAction").field(&self.spec).finish()
    }
}

impl<M: 'static> UrlAction<M> {
    /// An action labelled `label`, that
    /// opens the record's URL, which `url_with` sets.
    pub fn new(label: impl Into<Label>) -> Self {
        let label: Label = label.into();
        Self {
            spec: UrlActionSpec {
                name: names::kebab(&label.english()),
                trigger: Trigger {
                    label: Some(label),
                    ..Trigger::default()
                },
                url: None,
                open_url_in_new_tab: false,
                visible: None,
                ability: None,
            },
            model: PhantomData,
        }
    }

    trigger_methods!(spec.trigger);

    trigger_style_methods!(spec.trigger);

    /// The URL the action opens for a record, relative to the panel's page or absolute, or `None`
    /// for a record that doesn't show the action.
    pub fn url_with<U: Into<Option<String>>>(mut self, url: impl Fn(&M) -> U + Send + Sync + 'static) -> Self {
        self.spec.url = Some(RecordFn::new(move |record: &M| url(record).into()));
        self
    }

    /// Opens the URL in a new tab, which keeps the panel's page open.
    pub fn open_url_in_new_tab(mut self) -> Self {
        self.spec.open_url_in_new_tab = true;
        self
    }

    /// Shows the action only on the records for which `visible_with` is true.
    pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        self.spec.visible = Some(RecordFn::new(visible));
        self
    }

    /// Shows the action only to the users whom `ability`, a policy method without a record such as
    /// `CommentPolicy::create`, allows: the page that it opens checks the same policy, so a user it
    /// denies would only reach a `403`. The panel fails to boot when `U` isn't the user of the
    /// action's resource.
    pub fn visible_for<U, Mk>(mut self, ability: impl crate::IntoAbility<U, (), Mk>) -> Self
    where
        U: Send + Sync + 'static,
        Mk: 'static,
    {
        self.spec.ability = Some(UrlAbility::new(ability));
        self
    }
}

impl<M> UrlAction<M> {
    pub(crate) fn into_spec(self) -> UrlActionSpec {
        self.spec
    }

    pub(crate) fn name(&self) -> &str {
        &self.spec.name
    }
}

impl UrlActionSpec {
    pub(super) fn source(&self) -> String {
        source("UrlAction", &self.trigger)
    }

    pub(super) fn words(&self) -> Words {
        self.trigger.words()
    }

    pub(super) fn to_schema(&self) -> schema::Action {
        url_schema(&self.name, &self.trigger, self.open_url_in_new_tab)
    }

    pub(crate) fn has_url(&self) -> bool {
        self.url.is_some()
    }

    pub(crate) fn on_record(&self, record: &ErasedRecord<'_>) -> Option<schema::EntryAction> {
        let url = self.url.as_ref()?;
        if self.visible.as_ref().is_some_and(|visible| !visible.call(record)) {
            return None;
        }
        safe_url(url, record).map(|url| schema::EntryAction {
            action: self.to_schema(),
            state: Some(schema::RecordActionState {
                url: Some(url),
                ..schema::RecordActionState::default()
            }),
        })
    }

    pub(crate) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, list: &mut AbilityList<'p, U>) {
        if let Some(ability) = &self.ability {
            ability.list_abilities(&self.name, list);
        }
    }

    pub(crate) async fn is_visible_for(&self, user: &(dyn Any + Send + Sync)) -> laravel::Result<bool> {
        match &self.ability {
            Some(ability) => ability.allows(&self.name, user).await,
            None => Ok(true),
        }
    }
}

type AnyUserCheck = dyn for<'a> Fn(&'a (dyn Any + Send + Sync)) -> Option<BoxFuture<'a, Access>> + Send + Sync;

// A URL action is typed by its model alone, so the ability's user type is erased and checked once, at boot. A named
// method runs after the panel's hooks.
pub(super) struct UrlAbility {
    user: TypeId,
    user_type: &'static str,
    named: Option<(PolicyAbility, TypeId)>,
    check: Box<AnyUserCheck>,
}

impl UrlAbility {
    fn new<U, A, Mk>(ability: A) -> Self
    where
        U: Send + Sync + 'static,
        A: crate::IntoAbility<U, (), Mk>,
    {
        let (function, named) = ability.into_named();
        let name = named.map(|(ability, _)| ability);
        Self {
            user: TypeId::of::<U>(),
            user_type: type_name::<U>(),
            named,
            check: Box::new(move |user| {
                let user = user.downcast_ref::<U>()?;
                Some(Box::pin(crate::panel::checked(
                    name,
                    Some(user),
                    function.check(Some(user), ()),
                )))
            }),
        }
    }

    pub(super) fn list_abilities<'p, U: Send + Sync + 'static>(&'p self, name: &'p str, list: &mut AbilityList<'p, U>) {
        let decider = self.named.map(|(_, function)| Decider::Function(function));
        list.user(self.named.map(|(ability, _)| ability), decider, move |user| {
            Box::pin(self.allows(name, user as &(dyn Any + Send + Sync)))
        });
    }

    #[track_caller]
    pub(super) fn assert_user<U: 'static>(&self, name: &str) {
        assert!(
            self.user == TypeId::of::<U>(),
            "the URL action `{name}`'s `visible_for` checks a `{}`, but its resource's user is a `{}`",
            self.user_type,
            type_name::<U>(),
        );
    }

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
    spec: UserUrlSpec<R::User>,
}

/// A URL action in the header of the page `P`, a schema [`Page`](crate::Page), a
/// [`CustomPage`](crate::custom::CustomPage) or a [`Dashboard`](crate::Dashboard), such as
/// "Documentation" on a settings page. It opens a page rather than running on the server, as a
/// [`ResourceUrlAction`] does:
///
/// ```ignore
/// actions.add::<RegenerateApiToken>().add_url(
///     PageUrlAction::new("API documentation")
///         .icon(Icon::BookOpen)
///         .url_with(|_user: &User| Ok("https://example.com/docs/api".to_owned()))
///         .open_url_in_new_tab(),
/// )
/// ```
///
/// A URL whose scheme is other than `http`, `https`, `mailto` or `tel` hides the action, and so does a
/// user whom its [`visible_for`](Self::visible_for) ability denies. Its name is its label in kebab
/// case, as a [`UrlAction`]'s is.
pub struct PageUrlAction<P: PanelPage> {
    spec: UserUrlSpec<P::User>,
}

impl<R: ModelResource> std::fmt::Debug for ResourceUrlAction<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.spec.debug("ResourceUrlAction", formatter)
    }
}

impl<P: PanelPage> std::fmt::Debug for PageUrlAction<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.spec.debug("PageUrlAction", formatter)
    }
}

pub(super) struct UserUrlSpec<U> {
    pub(super) name: String,
    trigger: Trigger,
    pub(super) url: Option<Box<UserUrlFn<U>>>,
    open_url_in_new_tab: bool,
    pub(super) ability: Option<BoxAbility<U>>,
    pub(super) count_badge: Option<Arc<UserBadgeFn<U>>>,
}

impl<U> UserUrlSpec<U> {
    fn new(label: Label) -> Self {
        Self {
            name: names::kebab(&label.english()),
            trigger: Trigger {
                label: Some(label),
                ..Trigger::default()
            },
            url: None,
            open_url_in_new_tab: false,
            ability: None,
            count_badge: None,
        }
    }

    fn debug(&self, name: &str, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct(name)
            .field("name", &self.name)
            .field("open_url_in_new_tab", &self.open_url_in_new_tab)
            .finish_non_exhaustive()
    }

    pub(super) fn words(&self) -> Words {
        self.trigger.words()
    }

    pub(super) fn source(&self, kind: &str) -> String {
        source(kind, &self.trigger)
    }

    pub(super) fn to_schema(&self) -> schema::Action {
        let mut schema = url_schema(&self.name, &self.trigger, self.open_url_in_new_tab);
        schema.count_badge = self.count_badge.is_some();
        schema
    }
}

macro_rules! user_url_methods {
    ($user:ty) => {
        /// An action labelled `label`, that
        /// opens the URL that `url_with` gives the user.
        pub fn new(label: impl Into<Label>) -> Self {
            Self {
                spec: UserUrlSpec::new(label.into()),
            }
        }

        trigger_methods!(spec.trigger);

        trigger_style_methods!(spec.trigger);

        /// The URL that the action opens for the user, relative to the panel's page or absolute, from a
        /// typed target such as `ListUrl::<CommentResource>::new().tab("pending").url()`.
        pub fn url_with(mut self, url: impl Fn(&$user) -> laravel::Result<String> + Send + Sync + 'static) -> Self {
            self.spec.url = Some(Box::new(url));
            self
        }

        /// Opens the URL in a new tab, which keeps the panel's page open.
        pub fn open_url_in_new_tab(mut self) -> Self {
            self.spec.open_url_in_new_tab = true;
            self
        }

        /// Shows the action only to the users whom `ability`, a policy method without a record such as
        /// `CommentPolicy::create`, allows.
        pub fn visible_for<Mk: 'static>(mut self, ability: impl crate::IntoAbility<$user, (), Mk>) -> Self {
            self.spec.ability = Some(BoxAbility::new(ability));
            self
        }

        /// The badge on the trigger's corner for the page's user, in place of
        /// [`count_badge`](Self::count_badge), or none, which the page reads after it shows, as
        /// [`ActionDefinition::count_badge_with`](super::ActionDefinition::count_badge_with) reads an
        /// action's.
        pub fn count_badge_with<F, Fut>(mut self, badge: F) -> Self
        where
            $user: Clone,
            F: Fn($user) -> Fut + Send + Sync + 'static,
            Fut: Future<Output = laravel::Result<Option<Badge>>> + Send + 'static,
        {
            self.spec.count_badge = Some(Arc::new(move |user| Box::pin(badge(user.clone()))));
            self
        }

        pub(super) fn into_spec(self) -> UserUrlSpec<$user> {
            self.spec
        }
    };
}

impl<R: ModelResource> ResourceUrlAction<R> {
    user_url_methods!(R::User);
}

impl<P: PanelPage> PageUrlAction<P> {
    user_url_methods!(P::User);
}

fn source(kind: &str, trigger: &Trigger) -> String {
    let label = trigger.label.as_ref().map(Label::text).unwrap_or_default();
    format!("{kind}::new({label:?})")
}

fn url_schema(name: &str, trigger: &Trigger, open_url_in_new_tab: bool) -> schema::Action {
    let mut action = schema::Action {
        name: name.to_owned(),
        open_url_in_new_tab,
        ..schema::Action::default()
    };
    let label = trigger.label.as_ref().map(Label::text);
    trigger.apply(&mut action, label.unwrap_or_default());
    action
}

pub(super) fn safe_url(url: &RecordFn<Option<String>>, record: &ErasedRecord<'_>) -> Option<String> {
    url.call(record).filter(|url| is_safe_url(url))
}

#[cfg(test)]
mod tests {
    use laravel::auth::Access;
    use serde_json::json;

    use super::*;
    use crate::Icon;
    use crate::ready::ready;

    struct Post {
        slug: &'static str,
    }

    fn record(post: &Post) -> ErasedRecord<'_> {
        ErasedRecord::new("posts", post)
    }

    struct Reader {
        moderates: bool,
    }

    fn moderates(reader: &Reader) -> Access {
        if reader.moderates {
            Access::allow()
        } else {
            Access::deny("Only moderators add comments.")
        }
    }

    #[test]
    fn the_name_is_the_label_in_kebab_case() {
        assert_eq!(UrlAction::<Post>::new("Calendar").name(), "calendar");
        assert_eq!(UrlAction::<Post>::new("View on blog").name(), "view-on-blog");
        assert_eq!(UrlAction::<Post>::new("  Préview — draft ").name(), "préview-draft");
        assert_eq!(UrlAction::<Post>::new("Open on GitHub").name(), "open-on-git-hub");
    }

    #[test]
    fn a_url_action_carries_its_trigger_and_tab() {
        let action = UrlAction::<Post>::new("View on blog")
            .icon(Icon::ExternalLink)
            .icon_button()
            .open_url_in_new_tab();
        assert_eq!(
            serde_json::to_value(action.spec.to_schema()).unwrap(),
            json!({
                "name": "view-on-blog",
                "label": "View on blog",
                "icon": "external-link",
                "view": "iconButton",
                "requiresConfirmation": false,
                "openUrlInNewTab": true,
            })
        );
    }

    #[test]
    fn only_safe_urls_open() {
        let action = UrlAction::<Post>::new("Open").url_with(|post: &Post| post.slug.to_owned());
        let url = action.spec.url.as_ref().unwrap();
        for allowed in ["/blog/1", "https://example.com", "mailto:ann@example.com"] {
            assert_eq!(
                safe_url(url, &record(&Post { slug: allowed })).as_deref(),
                Some(allowed)
            );
        }
        for denied in ["javascript:alert(1)", " javascript:x", "data:text/html,x"] {
            assert_eq!(safe_url(url, &record(&Post { slug: denied })), None, "{denied}");
        }
        let none = UrlAction::<Post>::new("Open").url_with(|_: &Post| None);
        assert_eq!(
            safe_url(none.spec.url.as_ref().unwrap(), &record(&Post { slug: "/" })),
            None
        );
    }

    #[test]
    fn a_denied_ability_hides_the_action() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        assert!(!ready(action.spec.is_visible_for(&Reader { moderates: false })).unwrap());
        assert!(ready(action.spec.is_visible_for(&Reader { moderates: true })).unwrap());
    }

    #[test]
    fn an_ability_of_another_user_is_a_server_error() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        let error = ready(action.spec.is_visible_for(&Post { slug: "hello" })).unwrap_err();
        assert_eq!(error.status().as_u16(), 500);
    }

    #[test]
    #[should_panic(expected = "the URL action `add-comment`'s `visible_for` checks a")]
    fn an_ability_of_another_user_than_the_resources_fails_the_boot() {
        let action = UrlAction::<Post>::new("Add comment").visible_for(moderates);
        action.spec.ability.unwrap().assert_user::<Post>(&action.spec.name);
    }
}
