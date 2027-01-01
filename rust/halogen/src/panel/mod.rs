pub(crate) mod abilities;
pub(crate) mod ai;
mod any_panel;
pub(crate) mod assets;
pub(crate) mod auth;
pub(crate) mod branding;
mod environment;
pub(crate) mod features;
pub(crate) mod files;
pub(crate) mod http;
pub(crate) mod identity;
mod layout;
pub(crate) mod locale;
mod mounted;
mod navigation;
pub(crate) mod notifications;
pub(crate) mod pages;
mod provider;
mod tenants;

use std::any::TypeId;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub use self::abilities::{
    AbilityList, AbilitySubject, AuthorizeWith, ByName, IntoAbility, NamedAbility, PanelAbility, PolicyAbility, Unnamed,
};
pub(crate) use self::abilities::{Decider, before, checked, unnamed};
pub use self::branding::{Colors, Font, ThemeColor};
pub(crate) use self::branding::{Theme, attribute, css_length};
pub use self::environment::EnvironmentIndicator;
pub(crate) use self::mounted::{
    CURRENT, CURRENT_URL, Panels, current, current_id, current_name, message, translator, user_type, user_type_now,
};
pub use self::mounted::{can_open_a_panel, panel, panel_url_for, user_name};
pub(crate) use self::pages::PageActionRunner;
pub use self::provider::HalogenServiceProvider;
use crate::PanelUser;
use crate::action::AnyPanelAction;
use crate::boot::BootChecks;
use crate::dashboard::AnyDashboard;
use crate::page::AnyPage;
use crate::panel_id::{Admin, PanelId, PanelKey};
use crate::plugin::{AnyPlugin, InstalledPlugin};
use crate::renderer::PanelRenderer;
use crate::resource::{BoxFuture, Resource};
use crate::tenancy::Tenancy;
use crate::widgets::WidgetConfiguration;

/// An admin panel, mounted at `/admin` by default, for users of the host's session guard, named by
/// its ID type `P`: [`Admin`] unless [`id`](Self::id) names another, so that the container, the
/// handlers and the URLs of two panels of one user type are each panel's own.
pub struct Panel<U, P: PanelId = Admin> {
    any: Arc<AnyPanel<U>>,
    pub(crate) plugins: Vec<Arc<dyn AnyPlugin<U, P>>>,
    pub(crate) registered_plugins: Vec<Arc<dyn AnyPlugin<U, P>>>,
    pub(crate) on_boot: Vec<BoxBoot<U>>,
}

impl<U, P: PanelId> std::fmt::Debug for Panel<U, P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Panel").finish_non_exhaustive()
    }
}

/// A panel whatever its ID type: what its handlers, pages, actions and jobs read of it, which
/// [`Panel`] dereferences to, and which the request's context finds for the code that doesn't
/// know the panel's type.
pub struct AnyPanel<U> {
    pub(crate) id: PanelKey,
    pub(crate) root: fn() -> laravel::Result<String>,
    pub(crate) bound: Vec<String>,
    pub(crate) domain: Option<Cow<'static, str>>,
    pub(crate) path: Cow<'static, str>,
    // Set at boot, once a panel on another host mounts at the same path.
    pub(crate) shares_path: Arc<AtomicBool>,
    pub(crate) renderer: Option<PanelRenderer>,
    pub(crate) has_ui: bool,
    pub(crate) resources: Vec<Arc<dyn Resource<U>>>,
    pub(crate) resources_with: Vec<crate::resource::ResourcesWith<U>>,
    pub(crate) resource_slugs: BTreeMap<TypeId, String>,
    pub(crate) pages: Vec<Arc<dyn AnyPage<U>>>,
    pub(crate) page_actions: Vec<PageActionRunner<U>>,
    // The panel's own, which no menu and no page shows.
    pub(crate) actions: Vec<Arc<AnyPanelAction<U>>>,
    pub(crate) dashboard: Option<Arc<dyn AnyDashboard<U>>>,
    pub(crate) widgets: Vec<WidgetConfiguration<U>>,
    pub(crate) home_url: Option<HomeUrl<U>>,
    pub(crate) installed_plugins: Vec<InstalledPlugin>,
    pub(crate) checks: BootChecks,
    pub(crate) access: abilities::Access<U>,
    pub(crate) auth: auth::Auth<U>,
    pub(crate) branding: branding::Branding,
    pub(crate) layout: layout::Layout,
    pub(crate) navigation: navigation::Navigation<U>,
    pub(crate) localization: locale::Localization<U>,
    pub(crate) notifications: notifications::Notifications<U>,
    pub(crate) features: features::Features<U>,
    pub(crate) ai: ai::Ai<U>,
    pub(crate) assets: assets::Assets<U>,
    pub(crate) http: http::Http,
    pub(crate) files: files::Files,
    pub(crate) writes: pages::Writes,
    pub(crate) tenancy: Tenancy<U>,
}

impl<U> std::fmt::Debug for AnyPanel<U> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("AnyPanel").finish_non_exhaustive()
    }
}

/// What names a panel in the rows of its saved views, discussions, drafts and activity: its path, with the domain where
/// another panel has the same path, or `*` for the panel on any other host, since the rows under the bare path may be
/// either's.
#[derive(Clone)]
pub(crate) struct RowsPlace {
    path: String,
    shared_key: String,
    shares_path: Arc<AtomicBool>,
}

impl RowsPlace {
    pub(crate) fn key(&self) -> &str {
        if self.shares_path.load(Ordering::Relaxed) {
            &self.shared_key
        } else {
            &self.path
        }
    }
}

pub(crate) type BoxBoot<U> = Arc<dyn for<'a> Fn(&'a AnyPanel<U>) -> BoxFuture<'a, ()> + Send + Sync>;

pub(crate) enum HomeUrl<U> {
    Url(Cow<'static, str>),
    Callback(crate::navigation::BoxUrl<U>),
}

impl<U> Clone for HomeUrl<U> {
    fn clone(&self) -> Self {
        match self {
            Self::Url(url) => Self::Url(url.clone()),
            Self::Callback(url) => Self::Callback(Arc::clone(url)),
        }
    }
}

impl<U: PanelUser> Panel<U> {
    /// Creates the panel [`Admin`] that lets in the users the `access` policy method allows, such as
    /// `AdminPolicy::view_panel`. Pass [`any_user`] to let in every logged-in user. Name another
    /// panel with [`id`](Self::id).
    pub fn new<F, M>(access: F) -> Self
    where
        F: crate::IntoAbility<U, (), M>,
        M: 'static,
    {
        let any = AnyPanel {
            id: PanelKey::of::<Admin>(),
            root: root::<U, Admin>,
            bound: Vec::new(),
            shares_path: Arc::default(),
            domain: None,
            path: Cow::Borrowed("/admin"),
            renderer: None,
            has_ui: true,
            resources: Vec::new(),
            resources_with: Vec::new(),
            resource_slugs: BTreeMap::new(),
            pages: Vec::new(),
            page_actions: Vec::new(),
            actions: Vec::new(),
            dashboard: None,
            widgets: Vec::new(),
            home_url: None,
            installed_plugins: Vec::new(),
            checks: BootChecks::default(),
            access: abilities::Access::new(access),
            auth: auth::Auth::default(),
            branding: branding::Branding::default(),
            layout: layout::Layout::default(),
            navigation: navigation::Navigation::default(),
            localization: locale::Localization::default(),
            notifications: notifications::Notifications::default(),
            features: features::Features::default(),
            ai: ai::Ai::default(),
            assets: assets::Assets::default(),
            http: http::Http::default(),
            files: files::Files::default(),
            writes: pages::Writes::default(),
            tenancy: Tenancy::default(),
        };
        Self {
            any: Arc::new(any),
            plugins: Vec::new(),
            registered_plugins: Vec::new(),
            on_boot: Vec::new(),
        }
    }
}

impl<U, P: PanelId> Clone for Panel<U, P> {
    fn clone(&self) -> Self {
        Self {
            any: Arc::clone(&self.any),
            plugins: self.plugins.clone(),
            registered_plugins: self.registered_plugins.clone(),
            on_boot: self.on_boot.clone(),
        }
    }
}

impl<U, P: PanelId> Deref for Panel<U, P> {
    type Target = AnyPanel<U>;

    fn deref(&self) -> &AnyPanel<U> {
        &self.any
    }
}

impl<U, P: PanelId> DerefMut for Panel<U, P> {
    fn deref_mut(&mut self) -> &mut AnyPanel<U> {
        any_panel::changed(&mut self.any)
    }
}

const LOGIN_PAGE: &str = "its login page";
fn root<U: PanelUser, P: PanelId>() -> laravel::Result<String> {
    crate::http::home_url::<U, P>()
}
/// A panel access rule that lets in every logged-in user, for development only.
///
/// Every account that can log in reaches the panel, including one that anybody can register.
/// Before you deploy, pass a policy method that decides who may use the panel instead, such as
/// `AdminPolicy::view_panel` checking an `is_admin` column.
pub fn any_user<U>(_user: &U) -> bool {
    true
}

#[cfg(test)]
mod tests {
    use laravel::auth::Authenticatable;
    use serde::Serialize;

    use super::*;
    use crate::NavigationItem;
    use crate::database_notifications::DatabaseNotificationPage;
    use crate::database_notifications::store::UserNotifications;

    #[derive(Clone, Serialize)]
    pub(super) struct User;

    impl Authenticatable for User {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[derive(Clone, Serialize)]
    struct Reader;

    impl Authenticatable for Reader {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    #[derive(Clone, Serialize)]
    struct Account<K>(std::marker::PhantomData<fn() -> K>);

    impl<K: Clone + 'static> Authenticatable for Account<K> {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            1
        }

        fn auth_password(&self) -> Option<&laravel::hash::PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    struct Write;

    impl PanelId for Write {
        const ID: &'static str = "write";
    }

    fn admin() -> Panel<User> {
        Panel::new(any_user::<User>)
    }

    fn write() -> Panel<User, Write> {
        Panel::new(any_user::<User>).id::<Write>().path("/write")
    }

    #[test]
    fn a_panel_takes_a_locale_as_a_lang_file_spells_it() {
        let panel = admin()
            .locale("pt_BR")
            .locales(["pt_BR", "en"])
            .formatting_locale("de_DE")
            .content_locale("zh_TW", "Chinese")
            .erased();
        let localization = &panel.localization;
        assert_eq!(localization.locale, "pt-BR");
        assert_eq!(localization.translator.offered(), ["pt-BR", "en"]);
        assert_eq!(localization.formatting_locale.as_deref(), Some("de-DE"));
        let content: Vec<_> = panel
            .content_locales()
            .into_iter()
            .map(|(code, label)| (code, label.text()))
            .collect();
        assert_eq!(content, [("zh-TW", "Chinese".to_owned())]);
        assert!(
            super::locale::problems(&panel).is_empty(),
            "a language without messages boots"
        );
    }

    #[test]
    fn two_panels_of_one_user_type_mount_at_their_own_paths() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        panels.mount(write().erased()).unwrap();
        assert!(panels.find::<User>(Some(std::any::type_name::<Write>())).is_some());
        assert_eq!(panels.find::<User>(None).unwrap().id.id, "admin");
    }

    #[test]
    fn two_panels_on_two_hosts_at_one_path_have_names_channels_and_places_of_their_own() {
        let staff = admin().domain("Admin.Example.com").path("/").erased();
        let readers = Panel::new(any_user::<Reader>)
            .domain("app.example.com")
            .path("/")
            .erased();
        let panels = Panels::default();
        panels.mount(Arc::clone(&staff)).unwrap();
        panels.mount(Arc::clone(&readers)).unwrap();
        assert_eq!(
            staff.name(),
            format!("{}@{}", std::any::type_name::<Admin>(), std::any::type_name::<User>())
        );
        assert_ne!(staff.name(), readers.name(), "two user types share the ID `admin`");
        assert_eq!(staff.channel_path(), "admin.example.com/");
        assert_ne!(staff.channel_path(), readers.channel_path());
        // Where the assistant keeps each user's conversations and screens, whose IDs may be equal in both.
        assert_eq!(crate::screens::place(&staff), "admin.example.com/");
        assert_eq!(crate::screens::place(&readers), "app.example.com/");
        assert_eq!(staff.rows_place().key(), "admin.example.com/");
        assert_eq!(readers.rows_place().key(), "app.example.com/");
    }

    #[test]
    fn the_applications_user_types_tell_their_keys_apart() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        panels.mount(write().path("/write").erased()).unwrap();
        assert_eq!(
            panels.user_type::<User>(),
            None,
            "two panels of one type share its keys"
        );
        panels
            .mount(Panel::new(any_user::<Reader>).path("/read").erased())
            .unwrap();
        assert_eq!(panels.user_type::<User>().as_deref(), Some("user"));
        assert_eq!(panels.user_type::<Reader>().as_deref(), Some("reader"));
    }

    #[test]
    fn two_user_types_of_one_name_have_channels_of_their_own() {
        let panels = Panels::default();
        panels
            .mount(Panel::new(any_user::<Account<User>>).path("/staff").erased())
            .unwrap();
        panels
            .mount(Panel::new(any_user::<Account<Reader>>).path("/read").erased())
            .unwrap();
        let names = [
            panels.user_type::<Account<User>>().unwrap(),
            panels.user_type::<Account<Reader>>().unwrap(),
        ];
        assert_ne!(names[0], names[1]);
        for name in names {
            assert!(name.starts_with("account-"), "{name}");
            laravel::broadcast::Channel::private(format!("halogen-user.{name}.7")).unwrap();
        }
    }

    #[test]
    fn a_panel_without_a_domain_leaves_the_rows_of_the_path_that_it_shares() {
        let panels = Panels::default();
        let (staff, readers) = (
            admin().erased(),
            write().path("/admin").domain("write.example.com").erased(),
        );
        panels.mount(Arc::clone(&staff)).unwrap();
        panels.mount(Arc::clone(&readers)).unwrap();
        assert_eq!(staff.rows_place().key(), "*/admin");
        assert_eq!(readers.rows_place().key(), "write.example.com/admin");
    }

    #[test]
    fn a_panel_alone_at_its_path_keeps_its_rows_under_the_path() {
        let panels = Panels::default();
        let staff = admin().domain("admin.example.com").erased();
        panels.mount(Arc::clone(&staff)).unwrap();
        panels.mount(write().path("/write").erased()).unwrap();
        assert_eq!(staff.rows_place().key(), "/admin");
    }

    #[test]
    fn a_second_panel_at_the_first_ones_path_fails_the_boot() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        let error = panels.mount(write().path("/admin/").erased()).unwrap_err();
        assert_eq!(
            error,
            "the panels `admin` and `write` are both at `/admin`: give each its own path or domain"
        );
    }

    #[test]
    fn panels_on_their_own_domains_share_a_path_but_not_a_domain() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        panels
            .mount(write().path("/admin").domain("write.example.com").erased())
            .unwrap();
        let readers = Panel::new(any_user::<Reader>).domain("Write.example.com");
        let error = panels.mount(readers.erased()).unwrap_err();
        assert_eq!(
            error,
            "the panels `write` and `admin` are both at `/admin` on `write.example.com`: give each its own path or \
             domain"
        );
    }

    #[test]
    fn two_panels_of_one_user_type_need_their_own_ids() {
        let panels = Panels::default();
        panels.mount(admin().erased()).unwrap();
        let error = panels.mount(admin().path("/staff").erased()).unwrap_err();
        assert!(
            error.starts_with("two panels of the users `User` have the ID `admin`"),
            "{error}"
        );
    }

    struct Inbox<M>(std::marker::PhantomData<fn() -> M>);

    impl<M: 'static> UserNotifications<User> for Inbox<M> {
        fn model(&self) -> (TypeId, &'static str) {
            (TypeId::of::<M>(), crate::boot::short_name::<M>())
        }

        fn register(&self, _app: &mut laravel::container::Registrar) {}

        fn unread_count<'a>(&self, _user: &'a User) -> crate::resource::BoxFuture<'a, u64> {
            unreachable!()
        }

        fn page<'a>(
            &self,
            _user: &'a User,
            _per_page: u64,
            _cursor_name: &'a str,
        ) -> crate::resource::BoxFuture<'a, DatabaseNotificationPage> {
            unreachable!()
        }

        fn mark_as_read<'a>(&self, _user: &'a User, _id: &'a str) -> crate::resource::BoxFuture<'a, ()> {
            unreachable!()
        }

        fn mark_as_unread<'a>(&self, _user: &'a User, _id: &'a str) -> crate::resource::BoxFuture<'a, ()> {
            unreachable!()
        }

        fn remove<'a>(&self, _user: &'a User, _id: &'a str) -> crate::resource::BoxFuture<'a, ()> {
            unreachable!()
        }

        fn mark_all_as_read<'a>(&self, _user: &'a User) -> crate::resource::BoxFuture<'a, ()> {
            unreachable!()
        }

        fn clear<'a>(&self, _user: &'a User) -> crate::resource::BoxFuture<'a, ()> {
            unreachable!()
        }

        fn forget_user<'a>(&self, _user: &'a serde_json::Value) -> crate::resource::BoxFuture<'a, Option<u64>> {
            unreachable!()
        }

        fn has_table(&self) -> crate::resource::BoxFuture<'static, bool> {
            unreachable!()
        }

        fn queue_run<'a>(
            &self,
            _user: &'a User,
            _run: crate::action::QueuedRun,
        ) -> crate::resource::BoxFuture<'a, laravel::queue::BatchId> {
            unreachable!()
        }
    }

    #[test]
    fn two_panels_keep_their_users_notifications_in_one_model() {
        struct Notice;
        struct Alert;

        fn kept_in<M: 'static, P: PanelId>(mut panel: Panel<User, P>) -> Arc<AnyPanel<User>> {
            panel.notifications.database = Some(Arc::new(Inbox::<M>(std::marker::PhantomData)));
            panel.erased()
        }

        let panels = Panels::default();
        panels.mount(kept_in::<Notice, _>(admin())).unwrap();
        let error = panels.mount(kept_in::<Alert, _>(write())).unwrap_err();
        assert_eq!(
            error,
            "the panels `admin` and `write` keep their users' notifications in different models, `Notice` and `Alert`, \
             and a notification is stored in one: give both panels the same"
        );
        panels.mount(kept_in::<Notice, _>(write())).unwrap();
    }

    #[test]
    fn a_domain_is_a_host() {
        let error = admin().domain("https://write.example.com").check().unwrap_err();
        assert!(
            error
                .to_string()
                .contains("its domain `https://write.example.com` isn't a host"),
            "{error}"
        );
    }

    #[test]
    fn a_panel_without_a_password_login_refuses_what_needs_one() {
        for (panel, problem) in [
            (
                admin(),
                "has no way to log in: add `social_login([..])` or `passkey_login()`",
            ),
            (
                admin().without_login(),
                "has no login page of its own: drop `without_password_login()` or `without_login()`",
            ),
        ] {
            let error = panel.without_password_login().check().unwrap_err().to_string();
            let problem = format!("it has `without_password_login()` and {problem}");
            assert!(error.contains(&problem), "{error}");
        }
    }

    #[test]
    fn the_id_carries_the_default_login_over() {
        let panel = write();
        assert!(panel.bound.is_empty());
        assert!(panel.auth.login.is_some());
        assert!(panel.id.is::<Write>());
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Desk {
        Staff,
        Writers,
    }

    impl From<Desk> for crate::i18n::Label {
        fn from(desk: Desk) -> Self {
            format!("{desk:?}").into()
        }
    }

    struct Grouped(Desk);

    impl<P: PanelId> crate::Plugin<User, P> for Grouped {
        const ID: &'static str = "grouped";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User, P>, _config: &()) -> Panel<User, P> {
            panel.navigation_item(NavigationItem::new("Reports").url("/reports").group(self.0))
        }
    }

    #[derive(Default)]
    struct Unused;

    impl crate::Plugin<User> for Unused {
        const ID: &'static str = "unused";
        const SCHEMA: u32 = crate::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel
        }
    }

    #[test]
    fn each_panel_reads_the_plugin_value_that_it_added() {
        let staff = admin().plugin_with(Grouped(Desk::Staff)).with_plugins(None);
        let writers = write().plugin_with(Grouped(Desk::Writers)).with_plugins(None);
        let panels = Panels::default();
        panels.mount(staff.erased()).unwrap();
        panels.mount(writers.erased()).unwrap();
        let group = |name: Option<&str>| panels.plugin::<Grouped>(name).map(|plugin| plugin.0);
        assert_eq!(group(Some(&writers.name())), Some(Desk::Writers));
        assert_eq!(group(Some(&staff.name())), Some(Desk::Staff));
        assert_eq!(
            group(None),
            Some(Desk::Staff),
            "outside a panel's request, the first panel's"
        );
        assert!(panels.plugin::<Unused>(None).is_none());
    }

    #[test]
    fn a_plugins_boot_reads_the_panel_as_its_plugins_made_it() {
        let panel = admin()
            .path("/staff")
            .domain("staff.example.com")
            .plugin_with(Grouped(Desk::Staff))
            .with_plugins(None);
        let any: &AnyPanel<User> = &panel;
        assert_eq!(any.id(), "admin");
        assert_eq!(any.path(), "/staff");
        assert_eq!(any.domain(), Some("staff.example.com"));
        assert_eq!(any.renderer(), None);
        assert_eq!(any.locale(), "en");
        assert_eq!(any.locales(), ["en", "vi"]);
        assert!(!any.has_tenancy());
        assert_eq!(any.tenant_model(), None);
        assert_eq!(any.resources().count(), 0);
        assert_eq!(any.plugin_ids().collect::<Vec<_>>(), ["grouped"]);
        assert!(any.has_plugin::<Grouped>());
        assert!(!any.has_plugin::<Unused>());
    }

    struct PasswordAlone;

    impl crate::accounts::Login for PasswordAlone {
        type User = User;
        type Data = ();

        fn form(form: crate::form::Form<()>, fields: crate::accounts::LoginFields<()>) -> crate::form::Form<()> {
            form.components((fields.login.disabled(), fields.password))
        }
    }

    #[test]
    fn a_login_page_without_a_field_that_the_panel_reads_fails_at_boot() {
        let panel = admin().login::<PasswordAlone>();
        let problems = auth::problems(&panel, None);
        assert_eq!(
            problems,
            [
                "its login page's form doesn't submit the panel's `email` field, which the page can't do without: add it to \
                 what `form` returns"
            ]
        );
    }

    struct UnconfirmedPassword;

    impl crate::accounts::Registration for UnconfirmedPassword {
        type User = User;
        type Data = ();

        fn form(form: crate::form::Form<()>, fields: crate::accounts::RegistrationFields<()>) -> crate::form::Form<()> {
            form.components((fields.login, fields.password))
        }

        async fn register(_: crate::accounts::NewAccount<()>, _: &laravel::http::Request) -> laravel::Result<User> {
            Err(laravel::abort(403))
        }
    }

    #[test]
    fn a_registration_page_needs_the_password_twice_and_no_name() {
        let problems = auth::problems(&admin().registration::<UnconfirmedPassword>(), None);
        assert_eq!(
            problems,
            [
                "its registration page's form doesn't submit the panel's `password_confirmation` field, which the page \
                 can't do without: add it to what `form` returns"
            ]
        );
    }
}
