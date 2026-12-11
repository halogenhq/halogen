//! Render hooks: the places of the panel's layout where a component of an asset module renders, such
//! as a notice at the end of the sidebar's navigation, a link below the login form or a banner under
//! the heading of a resource's edit pages.

use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::Arc;

#[cfg(feature = "custom-components")]
use laravel::auth::{Ability, Authenticatable};
#[cfg(feature = "custom-components")]
use serde::Serialize;
use serde_json::Value;
#[cfg(feature = "custom-components")]
use ts_rs::TS;

use crate::resource::{BoxAbility, BoxFuture};
use crate::schema;
pub use crate::schema::RenderHook;
#[cfg(feature = "custom-components")]
use crate::{Panel, PanelId};

/// A component of an asset module that renders in a [`RenderHook`], by the name that the module
/// registers it under with `registerHalogenComponent`. The component receives `Props` as `props`:
///
/// ```ignore
/// #[derive(Serialize, halogen::TS)]
/// #[ts(crate = "halogen::ts_rs", export, export_to = "../resources/js/halogen/redirects-notice.gen.ts")]
/// pub struct RedirectsNoticeProps {
///     pub status: u16,
/// }
///
/// pub struct RedirectsNotice;
///
/// impl HookComponent for RedirectsNotice {
///     const COMPONENT: &'static str = "RedirectsNotice";
///     type Props = RedirectsNoticeProps;
/// }
///
/// panel.render_hook::<RedirectsNotice>(RenderHook::SidebarNavEnd, RedirectsNoticeProps { status: 301 })
/// ```
#[cfg(feature = "custom-components")]
pub trait HookComponent: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives as `props`.
    type Props: Serialize + TS;
}

/// The props that a hook's component receives for a user, which each visit computes.
type BoxHookProps<U> = Arc<dyn Fn(U) -> BoxFuture<'static, Value> + Send + Sync>;

/// A component that the panel renders in a hook, with what decides who sees it and on which pages.
pub(crate) struct RegisteredHook<U> {
    /// The component as the page receives it, without its resources' slugs, which the panel's
    /// registered resources give it.
    pub(crate) item: schema::RenderHookComponent,
    /// The resources on whose pages it renders, by type.
    pub(crate) resources: Vec<TypeId>,
    /// Who sees it, or every user the hook shows to.
    pub(crate) visible: Option<BoxAbility<U>>,
    /// Its props for the user, when each visit computes them.
    pub(crate) props_using: Option<BoxHookProps<U>>,
}

impl<U> Clone for RegisteredHook<U> {
    fn clone(&self) -> Self {
        Self {
            item: self.item.clone(),
            resources: self.resources.clone(),
            visible: self.visible.clone(),
            props_using: self.props_using.clone(),
        }
    }
}

/// How a component renders in a hook, which
/// [`Panel::render_hook_using`](crate::Panel::render_hook_using) configures: its props, set
/// once or computed per visit, who sees it, and the resources and pages it renders on.
#[cfg(feature = "custom-components")]
pub struct HookRegistration<U, C: HookComponent> {
    hook: RegisteredHook<U>,
    has_props: bool,
    problems: Vec<String>,
    component: std::marker::PhantomData<fn() -> C>,
}

#[cfg(feature = "custom-components")]
impl<U: Send + Sync + 'static, C: HookComponent> HookRegistration<U, C> {
    fn new(hook: RenderHook) -> Self {
        Self {
            hook: RegisteredHook {
                item: schema::RenderHookComponent {
                    hook,
                    component: C::COMPONENT.into(),
                    props: Value::Null,
                    props_key: None,
                    resources: Vec::new(),
                    pages: Vec::new(),
                },
                resources: Vec::new(),
                visible: None,
                props_using: None,
            },
            has_props: false,
            problems: Vec::new(),
            component: std::marker::PhantomData,
        }
    }

    /// The props that the component receives on every page, for every user who sees it, as
    /// [`Panel::render_hook`](crate::Panel::render_hook) takes them.
    pub fn props(mut self, props: C::Props) -> Self {
        match serde_json::to_value(props) {
            Ok(props) => self.hook.item.props = props,
            Err(error) => self
                .problems
                .push(format!("its props don't serialize to JSON: {error}")),
        }
        self.hook.props_using = None;
        self.has_props = true;
        self
    }

    /// The props that the component receives for the logged-in user, which each visit computes once
    /// a page that shows the component asks for them, such as a count of the user's records:
    ///
    /// ```ignore
    /// .props_using(|user: User| async move {
    ///     Ok(BrokenLinksProps { count: broken_links(&user).await? })
    /// })
    /// ```
    ///
    /// Guests never see a component whose props come from the user.
    pub fn props_using<F, Fut>(mut self, props: F) -> Self
    where
        F: Fn(U) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<C::Props>> + Send + 'static,
    {
        let props = Arc::new(props);
        self.hook.props_using = Some(Arc::new(move |user| {
            let props = Arc::clone(&props);
            Box::pin(async move { Ok(serde_json::to_value(props(user).await?)?) })
        }));
        self.hook.item.props = Value::Null;
        self.has_props = true;
        self
    }

    /// Shows the component only to the users whom `ability`, a policy method without a record such
    /// as `RedirectPolicy::create`, allows. Guests never see it.
    pub fn visible_to<F, M>(mut self, ability: F) -> Self
    where
        F: Ability<U, (), M> + 'static,
        M: 'static,
    {
        self.hook.visible = Some(BoxAbility::new(ability));
        self
    }

    /// Renders the component only on the pages of the resource `R`, its list, create, edit, View and
    /// related pages, as Filament scopes a hook to a resource. Call it again for several resources. A
    /// plugin may scope its component to a host's resource: on a panel without that resource, it
    /// renders nowhere.
    pub fn resource<R: 'static>(mut self) -> Self {
        self.hook.resources.push(TypeId::of::<R>());
        self
    }

    /// Renders the component only on `pages`, such as `[PageComponent::ResourcesEdit]`, as Filament
    /// scopes a hook to a page's class.
    pub fn pages(mut self, pages: impl IntoIterator<Item = schema::PageComponent>) -> Self {
        self.hook.item.pages.extend(pages);
        self
    }
}

#[cfg(feature = "custom-components")]
impl<U: Authenticatable + Serialize, I: PanelId> Panel<U, I> {
    /// Renders the component `C` with `props` in `hook`, after the components that the hook already
    /// renders. Every page of the layout renders it, for every user that the hook shows to: the hooks
    /// of the document and of the guest pages' forms show to guests too, so their props are public.
    ///
    /// The panel fails to boot when `C`'s `COMPONENT` is empty or `props` doesn't serialize to JSON,
    /// and, for a plugin's hook, when none of the plugin's asset modules lists the component.
    pub fn render_hook<C: HookComponent>(self, hook: RenderHook, props: C::Props) -> Self {
        self.render_hook_using::<C>(hook, |registration| registration.props(props))
    }

    /// Renders the component `C` in `hook` as `configure` sets it up: its props, set once with
    /// [`props`](HookRegistration::props) or computed for the user on each visit with
    /// [`props_using`](HookRegistration::props_using), who sees it, with
    /// [`visible`](HookRegistration::visible), and the resources and pages it renders on, with
    /// [`resource`](HookRegistration::resource) and [`pages`](HookRegistration::pages):
    ///
    /// ```ignore
    /// panel.render_hook_using::<RedirectsBanner>(RenderHook::PageHeaderHeadingAfter, |hook| {
    ///     hook.props(RedirectsBannerProps { post_path: "/posts/".into() })
    ///         .resource::<PostResource>()
    ///         .pages([PageComponent::ResourcesEdit])
    /// })
    /// ```
    ///
    /// The panel fails to boot as for [`render_hook`](Self::render_hook), and when the component has
    /// no props.
    pub fn render_hook_using<C: HookComponent>(
        mut self,
        hook: RenderHook,
        configure: impl FnOnce(HookRegistration<U, C>) -> HookRegistration<U, C>,
    ) -> Self {
        let owner = format!("render hook `{}`", hook_name(hook));
        let registration = configure(HookRegistration::new(hook));
        if C::COMPONENT.trim().is_empty() {
            self.checks.problem(format!(
                "the {owner}'s `COMPONENT` is empty: give it the name that the asset module registers"
            ));
        }
        for problem in registration.problems {
            self.checks.problem(format!("the {owner}'s {problem}"));
        }
        if !registration.has_props {
            self.checks.problem(format!(
                "the {owner}'s `{}` has no props: give them with `props(..)` or `props_using(..)`",
                C::COMPONENT
            ));
        }
        self.checks.component(owner, C::COMPONENT);
        let mut registered = registration.hook;
        if registered.props_using.is_some() {
            registered.item.props_key = Some(self.render_hooks.len().to_string());
        }
        self.render_hooks.push(registered);
        self
    }
}

/// The components of the panel's hooks that render for `user`, with the slugs of the resources each
/// renders on: for a guest, those of the document and of the guest pages' forms whose props are set
/// once; for a member, those whose ability lets them see it.
pub(crate) async fn visible<U: Send + Sync + 'static>(
    hooks: &[RegisteredHook<U>],
    slugs: &BTreeMap<TypeId, String>,
    member: Option<&U>,
) -> laravel::Result<Vec<schema::RenderHookComponent>> {
    let mut shown = Vec::new();
    for hook in hooks {
        if is_shown(hook, member).await? {
            let mut item = hook.item.clone();
            item.resources = hook
                .resources
                .iter()
                .filter_map(|resource| slugs.get(resource).cloned())
                .collect();
            shown.push(item);
        }
    }
    Ok(shown)
}

/// The props of the components of the panel's hooks that `user` sees and that each visit computes,
/// by their keys.
pub(crate) async fn props<U: Clone + Send + Sync + 'static>(
    hooks: &[RegisteredHook<U>],
    user: &U,
) -> laravel::Result<BTreeMap<String, Value>> {
    let mut props = BTreeMap::new();
    for hook in hooks {
        let (Some(key), Some(compute)) = (&hook.item.props_key, &hook.props_using) else {
            continue;
        };
        if is_shown(hook, Some(user)).await? {
            props.insert(key.clone(), compute(user.clone()).await?);
        }
    }
    Ok(props)
}

/// Whether any of the hooks computes its props on each visit, which the page then asks for.
pub(crate) fn has_lazy_props<U>(hooks: &[RegisteredHook<U>]) -> bool {
    hooks.iter().any(|hook| hook.props_using.is_some())
}

/// Whether `hook` renders for `member`, or for a guest without one.
async fn is_shown<U: Send + Sync + 'static>(hook: &RegisteredHook<U>, member: Option<&U>) -> laravel::Result<bool> {
    let Some(user) = member else {
        return Ok(hook.visible.is_none() && hook.props_using.is_none() && shows_to_guests(hook.item.hook));
    };
    match &hook.visible {
        Some(ability) => Ok(ability.check(user).await?.allowed()),
        None => Ok(true),
    }
}

/// Whether the pages that guests see render `hook`: the document's, and the guest pages' forms'.
fn shows_to_guests(hook: RenderHook) -> bool {
    matches!(
        hook,
        RenderHook::HeadEnd
            | RenderHook::BodyEnd
            | RenderHook::LoginFormBefore
            | RenderHook::LoginFormAfter
            | RenderHook::RequestPasswordResetFormBefore
            | RenderHook::RequestPasswordResetFormAfter
            | RenderHook::ResetPasswordFormBefore
            | RenderHook::ResetPasswordFormAfter
    )
}

/// The hook's name on the wire, such as `sidebarNavEnd`.
#[cfg(feature = "custom-components")]
fn hook_name(hook: RenderHook) -> String {
    serde_json::to_value(hook)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn hook(hook: RenderHook) -> RegisteredHook<()> {
        RegisteredHook {
            item: schema::RenderHookComponent {
                hook,
                component: "Notice".into(),
                props: json!(null),
                props_key: None,
                resources: Vec::new(),
                pages: Vec::new(),
            },
            resources: Vec::new(),
            visible: None,
            props_using: None,
        }
    }

    /// The output of a future that is ready at once, as these hooks' checks and props are.
    fn block_on<T>(future: impl Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        match std::pin::pin!(future).poll(&mut context) {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future isn't ready"),
        }
    }

    #[test]
    fn guests_get_only_the_hooks_of_the_document_and_the_guest_pages() {
        let hooks = [
            hook(RenderHook::HeadEnd),
            hook(RenderHook::SidebarNavEnd),
            hook(RenderHook::LoginFormAfter),
            hook(RenderHook::ResetPasswordFormBefore),
            hook(RenderHook::ContentBefore),
        ];
        let slugs = BTreeMap::new();
        let hooks_of = |member: Option<&()>| {
            block_on(visible(&hooks, &slugs, member))
                .unwrap()
                .into_iter()
                .map(|item| item.hook)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            hooks_of(None),
            [
                RenderHook::HeadEnd,
                RenderHook::LoginFormAfter,
                RenderHook::ResetPasswordFormBefore
            ]
        );
        assert_eq!(hooks_of(Some(&())).len(), 5);
    }

    #[test]
    fn a_hook_takes_the_slugs_of_those_of_its_resources_that_the_panel_has() {
        struct Posts;
        struct Tags;
        let mut scoped = hook(RenderHook::PageHeaderHeadingAfter);
        scoped.resources = vec![TypeId::of::<Posts>(), TypeId::of::<Tags>()];
        let slugs = BTreeMap::from([(TypeId::of::<Posts>(), "posts".to_owned())]);
        let shown = block_on(visible(std::slice::from_ref(&scoped), &slugs, Some(&()))).unwrap();
        assert_eq!(shown[0].resources, ["posts"]);
    }

    #[test]
    fn props_computed_per_visit_are_keyed_and_hidden_from_guests() {
        let mut lazy = hook(RenderHook::SidebarNavEnd);
        lazy.item.props_key = Some("0".into());
        lazy.props_using = Some(Arc::new(|()| Box::pin(async { Ok(json!({ "count": 3 })) })));
        let hooks = [lazy, hook(RenderHook::BodyEnd)];
        assert!(has_lazy_props(&hooks));
        assert_eq!(
            block_on(props(&hooks, &())).unwrap(),
            BTreeMap::from([("0".to_owned(), json!({ "count": 3 }))])
        );
        let slugs = BTreeMap::new();
        assert_eq!(block_on(visible(&hooks, &slugs, None)).unwrap().len(), 1);
    }

    #[test]
    #[cfg(feature = "custom-components")]
    fn a_hook_is_named_as_on_the_wire() {
        assert_eq!(hook_name(RenderHook::SidebarNavEnd), "sidebarNavEnd");
        assert_eq!(hook_name(RenderHook::PageHeaderHeadingAfter), "pageHeaderHeadingAfter");
    }
}
