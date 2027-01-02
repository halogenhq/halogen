use std::any::TypeId;
use std::marker::PhantomData;
use std::sync::Arc;

use laravel::inertia;

use super::record::{AnyRecordPage, RecordPage, RegisteredRecordPage};
use crate::action::actions::ActionsSpec;
use crate::http::routes::is_record_segment;
use crate::panel::{AbilityList, AnyPanel, Decider};
use crate::relation_manager::{OwnedBy, RelationManager};
use crate::resource::engine::managers::ManagesRelation;
use crate::resource::{ErasedRecord, key_segment};
use crate::schema::{self, Icon};
use crate::{ModelResource, PanelUser, RecordAbility, Resource};

pub(crate) fn record_page_path(resource: &str, key: &str, page: &str) -> String {
    format!("{resource}/{}/{page}", key_segment(key))
}

pub(crate) fn parse_record_page_path(path: &str) -> Option<(&str, String, &str)> {
    let (rest, page) = path.rsplit_once('/')?;
    let (resource, key) = rest.rsplit_once('/')?;
    let key = percent_encoding::percent_decode_str(key).decode_utf8().ok()?;
    let found = !resource.is_empty() && !key.is_empty() && !page.is_empty();
    found.then(|| (resource, key.into_owned(), page))
}

pub(crate) fn relation_slug(relationship: &str) -> String {
    relationship.replace('_', "-")
}

/// The pages of a record of the resource `R`, in the order of its sub-navigation, which its
/// `fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self>` lists:
///
/// ```ignore
/// fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
///     pages
///         .view()
///         .edit()
///         .relation::<CommentsRelationManager>()
///         .page::<SeoPreviewPage>()
/// }
/// ```
///
/// The record's pages show the items of the pages that the user may open: the View page under the
/// policy's `view`, the edit page under its `update`, a [`RecordPage`] under its `authorize`, and a
/// relation page and a nested resource's list under their resource's `view_any`.
pub struct SubNavigation<R: ModelResource> {
    pages: Vec<SubNavigationPage<R::User>>,
    resource: PhantomData<fn() -> R>,
}

impl<R: ModelResource> std::fmt::Debug for SubNavigation<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SubNavigation").finish_non_exhaustive()
    }
}

/// A page of a record's [`SubNavigation`], with its type erased.
pub struct SubNavigationPage<U> {
    kind: SubPage<U>,
}

impl<U> std::fmt::Debug for SubNavigationPage<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SubNavigationPage").finish_non_exhaustive()
    }
}

pub(crate) enum SubPage<U> {
    View,
    Edit,
    Page(Arc<dyn AnyRecordPage<U>>),
    Relation(RelationManager<U>),
    Nested { model: TypeId, relation: &'static str },
}

impl<R: ModelResource> SubNavigation<R>
where
    R::User: PanelUser,
{
    /// No pages.
    pub fn new() -> Self {
        Self {
            pages: Vec::new(),
            resource: PhantomData,
        }
    }

    /// The record's View page.
    pub fn view(self) -> Self {
        self.push(SubPage::View)
    }

    /// The record's edit page.
    pub fn edit(self) -> Self {
        self.push(SubPage::Edit)
    }

    /// The record page `P`, at its slug under the record.
    pub fn page<P: RecordPage<Resource = R>>(self) -> Self {
        self.push(SubPage::Page(Arc::new(RegisteredRecordPage::<P>::new())))
    }

    /// The relation manager `M` as a page of its own, at its relation's name under the record, as
    /// `posts/12/comments`: its table alone, whose rows' and header's actions run as they do in a
    /// manager's tab. The page's writes need the owner's `view` alone, and the related resource's
    /// policy authorizes each of them. An owner that the manager's `is_visible` hides it for has no
    /// such page.
    pub fn relation<M>(self) -> Self
    where
        M: ManagesRelation<R::User> + OwnedBy<R::Model> + Default,
    {
        self.push(SubPage::Relation(RelationManager::page::<M>()))
    }

    /// The list of the nested resource `N`, whose parent is `R`, at its slug under the record, as
    /// `meetups/12/agenda-items`.
    pub fn resource<N>(self) -> Self
    where
        N: NestedResource<Parent = R>,
    {
        self.push(SubPage::Nested {
            model: TypeId::of::<N::Model>(),
            relation: N::relation(),
        })
    }

    fn push(mut self, kind: SubPage<R::User>) -> Self {
        self.pages.push(SubNavigationPage { kind });
        self
    }

    /// The pages, in order.
    pub fn into_vec(self) -> Vec<SubNavigationPage<R::User>> {
        self.pages
    }
}

impl<R: ModelResource> Default for SubNavigation<R>
where
    R::User: PanelUser,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<U> SubNavigationPage<U> {
    pub(crate) fn kind(&self) -> &SubPage<U> {
        &self.kind
    }

    pub(crate) fn list_abilities<'p>(&'p self, list: &mut AbilityList<'p, U>)
    where
        U: Send + Sync + 'static,
    {
        match &self.kind {
            SubPage::Page(page) => {
                list.record(page.ability(), None);
                list.record(page.submit_ability(), Some(Decider::Type(page.page_type())));
                page.form().list_abilities(list);
                for widget in page.header_widgets().iter().chain(page.footer_widgets()) {
                    widget.list_abilities(list);
                }
            }
            SubPage::Relation(manager) => list.relation_manager(manager.manager()),
            SubPage::View | SubPage::Edit | SubPage::Nested { .. } => {}
        }
    }

    /// Whether it is the record's View page.
    pub fn is_view(&self) -> bool {
        matches!(self.kind, SubPage::View)
    }

    /// Whether it is the record's edit page.
    pub fn is_edit(&self) -> bool {
        matches!(self.kind, SubPage::Edit)
    }

    pub(crate) fn record_page(&self) -> Option<&dyn AnyRecordPage<U>> {
        match &self.kind {
            SubPage::Page(page) => Some(&**page),
            _ => None,
        }
    }

    /// The actions in the header of a record page, which run on the record as the resource's own.
    pub fn header_actions(&self) -> Option<&ActionsSpec<U>> {
        Some(self.record_page()?.header_actions())
    }

    /// The relation manager of a relation page, which joins the resource's managers.
    pub fn relation_manager(&self) -> Option<&RelationManager<U>> {
        match &self.kind {
            SubPage::Relation(manager) => Some(manager),
            _ => None,
        }
    }
}

impl<U: PanelUser> SubNavigationPage<U> {
    /// What keeps the pages `pages` of the resource `owner` from booting: a page listed twice, a
    /// record page's own problems, and a relation page at one of the record's own routes.
    pub fn problems(pages: &[Self], owner: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        for page in pages {
            let key = match &page.kind {
                SubPage::View => "view".to_owned(),
                SubPage::Edit => "edit".to_owned(),
                SubPage::Page(page) => {
                    problems.extend(page.problems(owner));
                    page.slug().to_owned()
                }
                SubPage::Relation(manager) => {
                    let slug = relation_slug(manager.manager().relationship());
                    if is_record_segment(&slug) {
                        problems.push(format!(
                            "{owner}'s relation page `{slug}` takes one of the record's own routes: show it as a tab \
                             of `relation_managers` instead"
                        ));
                    }
                    slug
                }
                SubPage::Nested { relation, .. } => relation_slug(relation),
            };
            if seen.contains(&key) {
                problems.push(format!("{owner}'s sub-navigation lists `{key}` twice: keep one"));
            }
            seen.push(key);
        }
        problems
    }
}

/// A resource nested under the resource [`Parent`](Self::Parent)'s records, which
/// `#[halogen::resource(parent = MeetupResource, parent_relationship = AgendaItem::meetup)]`
/// implements: its pages live under a parent record, as `/meetups/12/agenda-items/3`, and reach
/// only that record's related records.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't nested under a resource",
    label = "no `parent` in this resource's `#[halogen::resource(..)]`",
    note = "nest it with `#[halogen::resource(parent = MeetupResource, parent_relationship = AgendaItem::meetup)]`"
)]
pub trait NestedResource: ModelResource {
    /// The resource of the records that the resource's records belong to.
    type Parent: ModelResource;

    /// The name of the relation manager over the resource's records
    /// ([`RelationManagers::resource`](crate::relation_manager::RelationManagers::resource)): its slug in snake
    /// case, as `agenda_items`.
    fn relation() -> &'static str;

    /// The text of that manager's tab: the resource's navigation label, which its item in the parent record's
    /// sub-navigation shows.
    fn tab_label() -> crate::i18n::Label;

    /// The icon of that manager's tab: the resource's navigation icon.
    fn tab_icon() -> Option<crate::schema::Icon>;
}

/// What keeps the nested resource `resource` at `slug` from booting: a slug that one of its parent
/// record's own routes takes, which its list at `{parent}/{key}/{slug}` would shadow.
pub fn nested_problems(resource: &str, slug: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if is_record_segment(slug) {
        problems.push(format!(
            "{resource}'s slug `{slug}` is one of its parent record's own routes: give it another"
        ));
    }
    problems
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActivePage<'a> {
    View,
    Edit,
    Slug(&'a str),
}

pub(crate) async fn sub_navigation<U: PanelUser>(
    panel: &AnyPanel<U>,
    user: &U,
    resource: &dyn Resource<U>,
    record: &ErasedRecord<'_>,
    key: &str,
    active: ActivePage<'_>,
) -> laravel::Result<Vec<schema::SubNavigationItem>> {
    let base = panel.link(&format!("/{}/{}", resource.identity().slug(), key_segment(key)));
    let mut items = Vec::new();
    // Every page of the record but its edit page shows the record, which the user must be able to view.
    let can_view = resource
        .authorization()
        .access(user, record, RecordAbility::View)
        .await?
        .allowed();
    let opens_under = can_view && !resource.authorization().is_in_trash(record)?;
    for page in resource.navigation().sub_navigation() {
        let (label, icon, url, allowed, is_active) = match &page.kind {
            SubPage::View => (
                panel.trans("resources.pages.view.breadcrumb", &[]),
                Some(Icon::Eye),
                base.clone(),
                can_view && resource.authorization().has_view_page(),
                active == ActivePage::View,
            ),
            SubPage::Edit => (
                panel.trans("resources.pages.edit.breadcrumb", &[]),
                Some(Icon::Pencil),
                format!("{base}/edit"),
                resource.authorization().has_edit_page()
                    && resource
                        .authorization()
                        .access(user, record, RecordAbility::Update)
                        .await?
                        .allowed(),
                active == ActivePage::Edit,
            ),
            SubPage::Page(page) => (
                page.label(),
                page.icon(),
                format!("{base}/{}", page.slug()),
                opens_under && page.allows(user, record).await?,
                active == ActivePage::Slug(page.slug()),
            ),
            SubPage::Relation(manager) => {
                let manager = manager.manager();
                let allowed = can_view
                    && match panel.managed_resource_of(manager.related_model()) {
                        Some(related) => {
                            (!manager.has_visibility() || manager.bind(record, related)?.is_visible(user))
                                && related.resource.authorization().can_view_any(Some(user)).await?
                        }
                        None => false,
                    };
                (
                    manager.title(),
                    manager.icon(),
                    format!("{base}/{}", relation_slug(manager.relationship())),
                    allowed,
                    active == ActivePage::Slug(&relation_slug(manager.relationship())),
                )
            }
            SubPage::Nested { model, .. } => {
                let Some(nested) = panel.nested_resource_of(resource, *model) else {
                    continue;
                };
                (
                    nested.navigation().navigation_label(),
                    nested.navigation().navigation_icon(),
                    format!("{base}/{}", nested.identity().slug()),
                    opens_under && nested.authorization().can_view_any(Some(user)).await?,
                    active == ActivePage::Slug(nested.identity().slug()),
                )
            }
        };
        if allowed {
            items.push(schema::SubNavigationItem {
                label,
                icon,
                url,
                is_active,
            });
        }
    }
    Ok(items)
}

// Deferred, so that counting doesn't hold up the visit.
pub(crate) async fn sub_navigation_badges<U: PanelUser>(
    panel: &Arc<AnyPanel<U>>,
    user: &U,
    resource: &Arc<dyn Resource<U>>,
    key: &str,
) -> laravel::Result<Option<inertia::Prop>> {
    // A nested resource that has a badge offers one before a parent record binds it, which counts nothing.
    let nested: Vec<&Arc<dyn Resource<U>>> = resource
        .navigation()
        .sub_navigation()
        .iter()
        .filter_map(|page| match page.kind {
            SubPage::Nested { model, .. } => panel.nested_resource_of(&**resource, model),
            _ => None,
        })
        .filter(|nested| nested.navigation().navigation_badge(user).is_some())
        .collect();
    if nested.is_empty() {
        return Ok(None);
    }
    let authorization = resource.authorization();
    if authorization.is_in_trash(&authorization.record(user, key).await?)? {
        return Ok(None);
    }
    let mut listeners = Vec::new();
    if crate::broadcast::is_connected(panel) {
        let tenant = crate::tenancy::current_segment();
        for nested in &nested {
            // The bound resource's channel is the one that its writes under this record are heard on.
            let path = record_page_path(resource.identity().slug(), key, nested.identity().slug());
            let bound = panel.resource_at(user, &path).await?;
            if bound.authorization().can_view_any(Some(user)).await? {
                listeners.extend(crate::broadcast::resource_listeners(
                    &panel.channel_path(),
                    tenant.as_deref(),
                    &*bound,
                )?);
            }
        }
    }
    let badged: Vec<String> = nested
        .iter()
        .map(|nested| nested.identity().slug().to_owned())
        .collect();
    let (panel, user, resource, key) = (Arc::clone(panel), user.clone(), Arc::clone(resource), key.to_owned());
    let badges = inertia::defer(async move || {
        let mut badges = std::collections::BTreeMap::new();
        for slug in badged {
            let path = record_page_path(resource.identity().slug(), &key, &slug);
            let bound = panel.resource_at(&user, &path).await?;
            if !bound.authorization().can_view_any(Some(&user)).await? {
                continue;
            }
            let Some(badge) = bound.navigation().navigation_badge(&user) else {
                continue;
            };
            if let Some(badge) = crate::navigation::shown_badge(badge).await {
                badges.insert(panel.link(&format!("/{path}")), badge);
            }
        }
        Ok::<_, laravel::Error>(badges)
    });
    Ok(Some(if listeners.is_empty() {
        badges
    } else {
        crate::broadcast::live(badges, &listeners)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_pages_path_reads_back_into_its_resource_key_and_page() {
        let path = record_page_path("website/redirects", "a/b c", "preview");
        assert_eq!(path, "website/redirects/a%2Fb%20c/preview");
        assert_eq!(
            parse_record_page_path(&path),
            Some(("website/redirects", "a/b c".to_owned(), "preview"))
        );
        assert_eq!(
            parse_record_page_path("posts/12/seo-preview"),
            Some(("posts", "12".to_owned(), "seo-preview"))
        );
        for path in ["seo-preview", "12/seo-preview", "posts//seo-preview", "posts/12/"] {
            assert_eq!(parse_record_page_path(path), None, "{path}");
        }
    }
}
