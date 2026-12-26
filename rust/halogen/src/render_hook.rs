use std::any::TypeId;
use std::collections::BTreeMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Resource;
use crate::resource::{BoxAbility, BoxFuture, bound_slug};
use crate::schema;
pub use crate::schema::RenderHook;

/// A component of an asset module that renders in a [`RenderHook`], by the name that the module
/// registers it under with `registerHalogenComponent`. The component receives `Props` as `props`:
///
/// ```ignore
/// #[derive(Serialize)]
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
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't the component of a render hook",
    label = "no `impl halogen::HookComponent` for this type",
    note = "implement `halogen::HookComponent` for `{Self}` with the `COMPONENT` that your asset module registers and \
            its `Props`"
)]
pub trait HookComponent: 'static {
    /// The name that the asset module registers the component under.
    const COMPONENT: &'static str;

    /// What the component receives as `props`.
    type Props: Serialize;
}

/// The page that a hook's component renders on, which [`HookRegistration::props_with`] receives with
/// the user: the slug of the resource whose page it is, and the key of the page's record once the
/// page read it under the record's policy, as the record's edit, View and related pages and its record
/// pages do. A page of no resource, such as the dashboard or a custom page, has neither.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HookPage {
    resource: Option<String>,
    record_key: Option<Value>,
}

impl HookPage {
    /// The page of the resource whose slug is `resource`, as its list and its create page are.
    pub fn resource(resource: impl Into<String>) -> Self {
        Self {
            resource: Some(resource.into()),
            record_key: None,
        }
    }

    /// The page of the record whose key is `key`, as the write events carry it, such as `42`, of the
    /// resource whose slug is `resource`.
    pub fn record(resource: impl Into<String>, key: Value) -> Self {
        Self {
            resource: Some(resource.into()),
            record_key: Some(key),
        }
    }

    /// The slug of the resource whose page it is, such as `posts`. A nested resource's is its own, such as
    /// `agenda-items`.
    pub fn resource_slug(&self) -> Option<&str> {
        self.resource.as_deref()
    }

    /// The key of the page's record, such as `42`, which the resource's policy let the user see.
    pub fn record_key(&self) -> Option<&Value> {
        self.record_key.as_ref()
    }
}

// A page whose handler names no component computes the props of the hooks of other pages too. The slug that the page's
// schema has is a nested resource's path under its parent record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Place {
    component: Option<String>,
    slug: Option<String>,
    page: HookPage,
}

const PLACE: &str = "halogen.render_hook_place";

/// Enters a page of no resource.
pub(crate) fn enter(component: impl Into<String>) {
    enter_place(Place {
        component: Some(component.into()),
        ..Place::default()
    });
}

/// Enters a page of `resource`, and of its record whose key is `key`.
pub(crate) fn enter_resource<U>(component: schema::PageComponent, resource: &dyn Resource<U>, key: Option<Value>) {
    let slug = resource.identity().slug();
    let own = match resource.identity().parent_model() {
        Some(_) => slug.rsplit_once('/').map_or(slug, |(_, own)| own),
        None => slug,
    };
    enter_place(Place {
        component: Some(component.into()),
        slug: Some(slug.to_owned()),
        page: HookPage {
            resource: Some(own.to_owned()),
            record_key: key,
        },
    });
}

fn enter_place(place: Place) {
    if laravel::context::Context::current().is_some() {
        laravel::context::add_hidden(PLACE, place);
    }
}

fn current_place() -> Place {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(PLACE))
        .unwrap_or_default()
}

type BoxHookProps<U> = Arc<dyn Fn(U, HookPage) -> BoxFuture<'static, Value> + Send + Sync>;

pub(crate) struct RegisteredHook<U> {
    pub(crate) item: schema::RenderHookComponent,
    pub(crate) resources: Vec<TypeId>,
    pub(crate) visible: Option<BoxAbility<U>>,
    pub(crate) props_with: Option<BoxHookProps<U>>,
}

impl<U> Clone for RegisteredHook<U> {
    fn clone(&self) -> Self {
        Self {
            item: self.item.clone(),
            resources: self.resources.clone(),
            visible: self.visible.clone(),
            props_with: self.props_with.clone(),
        }
    }
}

/// How a component renders in a hook, which
/// [`Panel::render_hook_with`](crate::Panel::render_hook_with) configures: its props, set
/// once or computed per visit, who sees it, and the resources and pages it renders on.
pub struct HookRegistration<U, C: HookComponent> {
    hook: RegisteredHook<U>,
    has_props: bool,
    problems: Vec<String>,
    component: std::marker::PhantomData<fn() -> C>,
}

impl<U, C: HookComponent> std::fmt::Debug for HookRegistration<U, C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HookRegistration")
            .field("has_props", &self.has_props)
            .field("problems", &self.problems)
            .finish_non_exhaustive()
    }
}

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
                props_with: None,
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
        self.hook.props_with = None;
        self.has_props = true;
        self
    }

    /// The props that the component receives for the logged-in user on the page it renders on, such as
    /// a count of the user's records, or the redirects of the post whose edit page it heads. In a hook
    /// [above the page's content](RenderHook::is_above_content), they come with the page, which waits
    /// for them. In any other, the page asks for them once the component shows:
    ///
    /// ```ignore
    /// .props_with(|_user: User, page: HookPage| async move {
    ///     let post = page.record_key().and_then(Value::as_i64);
    ///     Ok(OldLinksProps { links: old_links(post).await? })
    /// })
    /// ```
    ///
    /// The [`HookPage`] names the resource whose page it is and, on a record's page, the record's key,
    /// once the page read the record under its policy. A component scoped to resources with
    /// [`resource`](Self::resource) has its props computed on those resources' pages alone. Guests never
    /// see a component whose props come from the user.
    pub fn props_with<F, Fut>(mut self, props: F) -> Self
    where
        F: Fn(U, HookPage) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = laravel::Result<C::Props>> + Send + 'static,
    {
        let props = Arc::new(props);
        self.hook.props_with = Some(Arc::new(move |user, page| {
            let props = Arc::clone(&props);
            Box::pin(async move { Ok(serde_json::to_value(props(user, page).await?)?) })
        }));
        self.hook.item.props = Value::Null;
        self.has_props = true;
        self
    }

    /// Shows the component only to the users whom `ability`, a policy method without a record such
    /// as `RedirectPolicy::create`, allows. Guests never see it.
    pub fn visible_for<F, M>(mut self, ability: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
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

/// `shown` as the page names its resource, once its handler bound a nested resource's parent record.
pub(crate) fn on_page(mut shown: Vec<schema::RenderHookComponent>) -> Vec<schema::RenderHookComponent> {
    for slug in shown.iter_mut().flat_map(|item| &mut item.resources) {
        *slug = bound_slug(slug);
    }
    shown
}

pub(crate) async fn props<U: Clone + Send + Sync + 'static>(
    hooks: &[RegisteredHook<U>],
    slugs: &BTreeMap<TypeId, String>,
    user: &U,
    above_content: bool,
) -> laravel::Result<BTreeMap<String, Value>> {
    props_on(hooks, slugs, user, above_content, &current_place()).await
}

async fn props_on<U: Clone + Send + Sync + 'static>(
    hooks: &[RegisteredHook<U>],
    slugs: &BTreeMap<TypeId, String>,
    user: &U,
    above_content: bool,
    Place { component, slug, page }: &Place,
) -> laravel::Result<BTreeMap<String, Value>> {
    let mut props = BTreeMap::new();
    for hook in hooks {
        let (Some(key), Some(compute)) = (&hook.item.props_key, &hook.props_with) else {
            continue;
        };
        if hook.item.hook.is_above_content() == above_content
            && component.as_ref().is_none_or(|component| has_page(hook, component))
            && renders_on(hook, slugs, slug.as_deref())
            && is_shown(hook, Some(user)).await?
        {
            props.insert(key.clone(), compute(user.clone(), page.clone()).await?);
        }
    }
    Ok(props)
}

fn has_page<U>(hook: &RegisteredHook<U>, component: &str) -> bool {
    let pages = &hook.item.pages;
    pages.is_empty() || pages.iter().any(|page| String::from(*page) == component)
}

fn renders_on<U>(hook: &RegisteredHook<U>, slugs: &BTreeMap<TypeId, String>, slug: Option<&str>) -> bool {
    hook.resources.is_empty()
        || slug.is_some_and(|slug| {
            let mut scoped = hook.resources.iter().filter_map(|resource| slugs.get(resource));
            scoped.any(|scoped| bound_slug(scoped) == slug)
        })
}

pub(crate) fn computes_props<U>(hooks: &[RegisteredHook<U>], above_content: bool) -> bool {
    hooks
        .iter()
        .any(|hook| hook.props_with.is_some() && hook.item.hook.is_above_content() == above_content)
}

async fn is_shown<U: Send + Sync + 'static>(hook: &RegisteredHook<U>, member: Option<&U>) -> laravel::Result<bool> {
    let Some(user) = member else {
        return Ok(hook.visible.is_none() && hook.props_with.is_none() && shows_to_guests(hook.item.hook));
    };
    match &hook.visible {
        Some(ability) => Ok(ability.check(user).await?.allowed()),
        None => Ok(true),
    }
}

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

pub(crate) fn configured<U: Send + Sync + 'static, C: HookComponent>(
    hook: RenderHook,
    configure: impl FnOnce(HookRegistration<U, C>) -> HookRegistration<U, C>,
) -> (String, RegisteredHook<U>, Vec<String>) {
    let owner = format!("render hook `{}`", hook_name(hook));
    let registration = configure(HookRegistration::new(hook));
    let mut problems = Vec::new();
    if C::COMPONENT.trim().is_empty() {
        problems.push(format!(
            "the {owner}'s `COMPONENT` is empty: give it the name that the asset module registers"
        ));
    }
    problems.extend(
        registration
            .problems
            .into_iter()
            .map(|problem| format!("the {owner}'s {problem}")),
    );
    if !registration.has_props {
        problems.push(format!(
            "the {owner}'s `{}` has no props: give them with `props(..)` or `props_with(..)`",
            C::COMPONENT
        ));
    }
    (owner, registration.hook, problems)
}

fn hook_name(hook: RenderHook) -> String {
    serde_json::to_value(hook)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use laravel::testing::prelude::*;
    use serde_json::json;

    use super::*;

    use crate::ready::ready;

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
            props_with: None,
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
            ready(visible(&hooks, &slugs, member))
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
        let shown = ready(visible(std::slice::from_ref(&scoped), &slugs, Some(&()))).unwrap();
        assert_eq!(shown[0].resources, ["posts"]);
    }

    #[test]
    fn props_computed_per_visit_are_keyed_and_hidden_from_guests() {
        let mut lazy = hook(RenderHook::SidebarNavEnd);
        lazy.item.props_key = Some("0".into());
        lazy.props_with = Some(Arc::new(|(), _| Box::pin(async { Ok(json!({ "count": 3 })) })));
        let hooks = [lazy, hook(RenderHook::BodyEnd)];
        assert!(computes_props(&hooks, false));
        assert!(!computes_props(&hooks, true));
        let slugs = BTreeMap::new();
        let props = |above_content| ready(props_on(&hooks, &slugs, &(), above_content, &Place::default())).unwrap();
        assert_eq!(props(false), BTreeMap::from([("0".to_owned(), json!({ "count": 3 }))]));
        assert_eq!(props(true), BTreeMap::new());
        assert_eq!(ready(visible(&hooks, &slugs, None)).unwrap().len(), 1);
    }

    #[test]
    fn a_hook_of_other_pages_computes_no_props() {
        let mut banner = hook(RenderHook::ContentBefore);
        banner.item.props_key = Some("0".into());
        banner.item.pages = vec![schema::PageComponent::ResourcesEdit];
        banner.props_with = Some(Arc::new(|(), _| Box::pin(async { Ok(json!({})) })));
        let hooks = [banner];
        let computed = |component: Option<schema::PageComponent>| {
            let place = Place {
                component: component.map(String::from),
                ..Place::default()
            };
            ready(props_on(&hooks, &BTreeMap::new(), &(), true, &place))
                .unwrap()
                .len()
        };
        assert_eq!(computed(Some(schema::PageComponent::ResourcesEdit)), 1);
        assert_eq!(computed(Some(schema::PageComponent::ResourcesIndex)), 0);
        assert_eq!(computed(None), 1);
    }

    #[test]
    fn props_computed_per_visit_receive_the_page_of_their_resources_alone() {
        struct Posts;
        let mut banner = hook(RenderHook::PageHeaderHeadingAfter);
        banner.item.props_key = Some("0".into());
        banner.resources = vec![TypeId::of::<Posts>()];
        banner.props_with = Some(Arc::new(|(), page: HookPage| {
            Box::pin(async move { Ok(json!({ "post": page.record_key() })) })
        }));
        let hooks = [banner];
        let slugs = BTreeMap::from([(TypeId::of::<Posts>(), "posts".to_owned())]);
        let props_on_page = |page: HookPage| {
            let place = Place {
                component: None,
                slug: page.resource_slug().map(str::to_owned),
                page,
            };
            ready(props_on(&hooks, &slugs, &(), true, &place)).unwrap()
        };
        assert_eq!(
            props_on_page(HookPage::record("posts", json!(42))),
            BTreeMap::from([("0".to_owned(), json!({ "post": 42 }))])
        );
        assert_eq!(props_on_page(HookPage::record("tags", json!(42))), BTreeMap::new());
        assert_eq!(props_on_page(HookPage::default()), BTreeMap::new());
    }

    fn application() -> Application {
        Application::configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .create()
    }

    #[laravel::test(app = application)]
    async fn a_nested_resource_is_named_by_its_path_under_the_parent_record(_app: Application) {
        struct AgendaItems;
        let mut banner = hook(RenderHook::PageHeaderHeadingAfter);
        banner.item.props_key = Some("0".into());
        banner.resources = vec![TypeId::of::<AgendaItems>()];
        banner.props_with = Some(Arc::new(|(), page: HookPage| {
            Box::pin(async move { Ok(json!({ "of": page.resource_slug() })) })
        }));
        let hooks = [banner];
        let slugs = BTreeMap::from([(TypeId::of::<AgendaItems>(), "agenda-items".to_owned())]);
        crate::resource::bind_parent("agenda-items", "12", "meetups/12/agenda-items");
        let place = Place {
            component: None,
            slug: Some("meetups/12/agenda-items".into()),
            page: HookPage::resource("agenda-items"),
        };

        let shown = on_page(visible(&hooks, &slugs, Some(&())).await.expect("the visible hooks"));
        assert_eq!(shown[0].resources, ["meetups/12/agenda-items"]);
        assert_eq!(
            props_on(&hooks, &slugs, &(), true, &place)
                .await
                .expect("the hook's props"),
            BTreeMap::from([("0".to_owned(), json!({ "of": "agenda-items" }))])
        );
    }

    #[test]
    fn a_hook_is_named_as_on_the_wire() {
        assert_eq!(hook_name(RenderHook::SidebarNavEnd), "sidebarNavEnd");
        assert_eq!(hook_name(RenderHook::PageHeaderHeadingAfter), "pageHeaderHeadingAfter");
    }
}
