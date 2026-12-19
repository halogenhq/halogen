use super::declaration::StoreResource;
use crate::action::Actions;
use crate::cluster::ClusterInfo;
use crate::form::{FormData, Operation};
use crate::i18n::Label;
use crate::navigation::Badge;
use crate::notification::Notification;
use crate::resource::{BoxFuture, Labels, RecordLessPage, ResourceConfiguration};
use crate::schema::{Icon, PageHeading};
use crate::widgets::Widgets;
use crate::{ModelResource, ResourcePage, SubNavigation};

type User<R> = <R as ModelResource>::User;
type Record<R> = <R as ModelResource>::Model;

/// A hook that takes the user.
pub type UserHook<R, T = ()> = for<'a> fn(&'a User<R>) -> BoxFuture<'a, T>;
/// A hook that takes the record and the user.
pub type RecordHook<R, T = ()> = for<'a> fn(&'a Record<R>, &'a User<R>) -> BoxFuture<'a, T>;
/// A hook that changes the form's values for the user.
pub type DataHook<R> = for<'a> fn(&'a mut FormData<Record<R>>, &'a User<R>) -> BoxFuture<'a, ()>;
/// A hook that changes the form's values of a record for the user.
pub type RecordDataHook<R> = for<'a> fn(&'a mut FormData<Record<R>>, &'a Record<R>, &'a User<R>) -> BoxFuture<'a, ()>;
/// A hook that words the list and the create page for the user.
pub type PageHeadingHook<R> = for<'a> fn(RecordLessPage, &'a User<R>) -> BoxFuture<'a, PageHeading>;
/// A hook that words a record's edit or View page for the user.
pub type RecordHeadingHook<R> = for<'a> fn(Operation, &'a Record<R>, &'a User<R>) -> BoxFuture<'a, PageHeading>;
/// A hook that names the page that a save leads to.
pub type RedirectHook<R> = for<'a> fn(&'a Record<R>) -> ResourcePage<'a, Record<R>>;
/// A hook that words the toast of a save, or leaves it out.
pub type NotificationHook<R> = fn(&Record<R>) -> Option<Notification>;

/// The hooks that the `impl` of [`StoreHooks`](crate::StoreHooks) writes, beside what its
/// [`StoreDeclaration`](super::declaration::StoreDeclaration) builds, which
/// [`StoreResource::hooks`](super::declaration::StoreResource::hooks) gives. A hook that the `impl` leaves out is
/// `None`, and the panel does without it.
#[expect(
    missing_docs,
    reason = "each field is the hook of `StoreHooks` that it's named after"
)]
pub struct WrittenHooks<R: StoreResource> {
    pub navigation_badge: Option<UserHook<R, Option<Badge>>>,
    pub page_heading: Option<PageHeadingHook<R>>,
    pub record_heading: Option<RecordHeadingHook<R>>,
    pub record_title: Option<fn(&Record<R>) -> String>,
    pub form_locked: Option<RecordHook<R, Option<String>>>,
    pub mutate_before_fill: Option<RecordDataHook<R>>,
    pub mutate_before_create: Option<DataHook<R>>,
    pub mutate_before_save: Option<RecordDataHook<R>>,
    pub before_create: Option<UserHook<R>>,
    pub after_create: Option<RecordHook<R>>,
    pub before_save: Option<RecordHook<R>>,
    pub after_save: Option<RecordHook<R>>,
    pub before_delete: Option<RecordHook<R>>,
    pub after_delete: Option<RecordHook<R>>,
    pub create_page_redirect: Option<RedirectHook<R>>,
    pub edit_page_redirect: Option<RedirectHook<R>>,
    pub created_notification: Option<NotificationHook<R>>,
    pub saved_notification: Option<NotificationHook<R>>,
}

impl<R: StoreResource> Default for WrittenHooks<R> {
    fn default() -> Self {
        Self {
            navigation_badge: None,
            page_heading: None,
            record_heading: None,
            record_title: None,
            form_locked: None,
            mutate_before_fill: None,
            mutate_before_create: None,
            mutate_before_save: None,
            before_create: None,
            after_create: None,
            before_save: None,
            after_save: None,
            before_delete: None,
            after_delete: None,
            create_page_redirect: None,
            edit_page_redirect: None,
            created_notification: None,
            saved_notification: None,
        }
    }
}

impl<R: StoreResource> std::fmt::Debug for WrittenHooks<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("WrittenHooks").finish_non_exhaustive()
    }
}

/// What a store-backed resource builds beside its [`StoreDeclaration`](super::declaration::StoreDeclaration),
/// which [`StoreParts::with`](super::declaration::StoreParts::with) takes.
pub struct StoreAdditions<R: StoreResource> {
    /// The actions in the list's header: none by default.
    pub index_header_actions: Option<Actions<R>>,
    /// The actions in the create page's header: none by default.
    pub create_header_actions: Option<Actions<R>>,
    /// The record's pages in its sub-navigation, beside its edit and View pages: none by default.
    pub record_sub_navigation: Option<SubNavigation<R>>,
    /// The widgets above the list: none by default.
    pub header_widgets: Option<Widgets<User<R>>>,
    /// The widgets below the list: none by default.
    pub footer_widgets: Option<Widgets<User<R>>>,
    /// What the configuration of the registration changes of the resource, when it takes one.
    pub registration: Option<StoreRegistration>,
}

impl<R: StoreResource> Default for StoreAdditions<R> {
    fn default() -> Self {
        Self {
            index_header_actions: None,
            create_header_actions: None,
            record_sub_navigation: None,
            header_widgets: None,
            footer_widgets: None,
            registration: None,
        }
    }
}

impl<R: StoreResource> std::fmt::Debug for StoreAdditions<R> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("StoreAdditions").finish_non_exhaustive()
    }
}

/// One registration of a store-backed resource, as its [`ResourceConfiguration`] configures it.
#[derive(Debug, Clone)]
pub struct StoreRegistration {
    pub(super) labels: Labels,
    pub(super) default_slug: String,
    pub(super) cluster: Option<ClusterInfo>,
    pub(super) navigation_group: Option<Label>,
    pub(super) navigation_icon: Option<Icon>,
    pub(super) navigation_sort: Option<i32>,
    pub(super) has_create_page: bool,
}

impl StoreRegistration {
    /// The registration that `configuration` configures, under `labels`, which it changed, of the
    /// resource whose `Default` registration is at `default_slug`.
    pub fn new(configuration: &impl ResourceConfiguration, labels: Labels, default_slug: String) -> Self {
        Self {
            labels,
            default_slug,
            cluster: configuration.cluster(),
            navigation_group: configuration.navigation_group(),
            navigation_icon: configuration.navigation_icon(),
            navigation_sort: configuration.navigation_sort(),
            has_create_page: configuration.has_create_page(),
        }
    }
}
