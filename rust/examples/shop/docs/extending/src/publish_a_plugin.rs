//! The samples of docs/plugins/publish-a-plugin.md.

pub mod make_plugin_any_panel {
    const BUNDLE: laravel::embed::Embedded =
        laravel::embed!("src/admin/plugins/stock_alerts/dist");
    //#region extending/publish-a-plugin/6
    use halogen::{
        AssetModule, CustomElements, HookComponent, Panel, PanelId, Plugin, RenderHook,
    };
    use laravel::auth::Authenticatable;
    use laravel::config::{Config, Env, Section};
    use laravel::foundation::{Providers, ServiceProvider};
    use serde::Serialize;

    const MODULE: &str = "maintenance-banner.js";

    /// Settings supplied by each deployment.
    #[derive(Clone, Section)]
    pub struct MaintenanceBannerConfig {
        /// An absent message hides the banner.
        #[env("MAINTENANCE_BANNER_MESSAGE")]
        pub message: Option<String>,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct MaintenanceBannerProps {
        pub message: String,
    }

    pub struct Banner;

    impl HookComponent for Banner {
        const COMPONENT: &'static str = "MaintenanceBannerNotice";
        type Props = MaintenanceBannerProps;
    }

    /// Reads the crate's settings from the environment.
    pub struct MaintenanceBannerServiceProvider;

    impl ServiceProvider for MaintenanceBannerServiceProvider {
        fn config(&self, config: &mut Config, env: &Env) {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        }
    }

    /// A banner above each signed-in page's heading.
    #[derive(Default)]
    pub struct MaintenanceBanner;

    impl<U: Authenticatable + Serialize, P: PanelId> Plugin<U, P> for MaintenanceBanner {
        const ID: &'static str = "maintenance-banner";
        // This version describes the prebuilt assets embedded in the crate.
        const SCHEMA: u32 = 1;
        const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
        const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
        type Config = MaintenanceBannerConfig;

        fn providers(&self, providers: &mut Providers) {
            providers.add(MaintenanceBannerServiceProvider);
        }

        fn register(
            &self,
            panel: Panel<U, P>,
            config: &MaintenanceBannerConfig,
        ) -> Panel<U, P> {
            let module = AssetModule::embedded(
                CustomElements,
                "maintenance-banner",
                BUNDLE,
                MODULE,
            )
            .components([Banner::COMPONENT])
            .stylesheets(["maintenance-banner.css"])
            .schema(1);
            match &config.message {
                Some(message) => panel
                    .render_hook::<Banner>(
                        RenderHook::ContentBefore,
                        MaintenanceBannerProps {
                            message: message.clone(),
                        },
                    )
                    .asset_module(module),
                None => panel,
            }
        }
    }
    //#endregion extending/publish-a-plugin/6
}

#[allow(clippy::duplicate_mod)]
pub mod make_generic_over_applications {
    // The crate's `database/migrations`, which the other plugin sample loads too.
    //#region extending/publish-a-plugin/7
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Panel, PanelId, Plugin};
    use laravel::auth::Authenticatable;
    use laravel::container::Registrar;
    use laravel::foundation::{Providers, ServiceProvider};
    use laravel::model::model;
    use laravel::time::Timestamp;
    use serde::Serialize;

    laravel::db::migrations!(fn migrations = "database/migrations");

    /// What the announcements need from the application's user.
    pub trait AnnouncementsUser: Authenticatable + Serialize {
        /// Whether the user may publish announcements to the staff.
        fn can_publish_announcements(&self) -> bool;
    }

    #[model]
    pub struct Announcement {
        pub id: i64,
        pub title: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    /// The abilities, generic over any user of the plugin's trait.
    pub struct AnnouncementPolicy;

    impl AnnouncementPolicy {
        pub fn view_any<U: AnnouncementsUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: AnnouncementsUser>(user: &U) -> bool {
            user.can_publish_announcements()
        }

        pub fn update<U: AnnouncementsUser>(
            user: &U,
            _announcement: &Announcement,
        ) -> bool {
            user.can_publish_announcements()
        }

        pub fn delete<U: AnnouncementsUser>(
            user: &U,
            _announcement: &Announcement,
        ) -> bool {
            user.can_publish_announcements()
        }
    }

    #[halogen::resource(model = Announcement, policy = AnnouncementPolicy)]
    impl<U: AnnouncementsUser> halogen::ResourceHooks for AnnouncementResource<U> {
        fn form(form: Form<Announcement>) -> Form<Announcement> {
            form.components([TextInput::new(Announcement::title).required()])
        }

        fn table(table: Table<Announcement>) -> Table<Announcement> {
            table.columns([TextColumn::new(Announcement::title).searchable()])
        }
    }

    /// The announcements' table.
    pub struct AnnouncementsServiceProvider;

    impl ServiceProvider for AnnouncementsServiceProvider {
        fn register(&self, app: &mut Registrar) {
            app.migrations().add(migrations());
        }
    }

    /// The staff's announcements, in any panel of any user of the plugin's trait.
    #[derive(Default)]
    pub struct Announcements;

    impl<U: AnnouncementsUser, P: PanelId> Plugin<U, P> for Announcements {
        const ID: &'static str = "announcements";
        const SCHEMA: u32 = halogen::schema::VERSION;
        type Config = ();

        fn providers(&self, providers: &mut Providers) {
            providers.add(AnnouncementsServiceProvider);
        }

        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel.resource::<AnnouncementResource<U>>()
        }
    }
    //#endregion extending/publish-a-plugin/7

    //#region extending/publish-a-plugin/directory-check
    use laravel::hash::PasswordHash;
    use serde::Deserialize;

    /// The user whom the plugin directory's check signs in: its `Default`.
    #[derive(Clone, Debug, Default, Serialize, Deserialize)]
    pub struct CheckUser {
        pub id: i64,
    }

    impl Authenticatable for CheckUser {
        type Id = i64;

        fn auth_id(&self) -> i64 {
            self.id
        }

        fn auth_password(&self) -> Option<&PasswordHash> {
            None
        }

        fn remember_token(&self) -> Option<&str> {
            None
        }
    }

    impl AnnouncementsUser for CheckUser {
        fn can_publish_announcements(&self) -> bool {
            true
        }
    }
    //#endregion extending/publish-a-plugin/directory-check
}

pub mod take_applications_model {
    //#region extending/publish-a-plugin/model-of-the-application
    use halogen::form::{Form, FormData, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Panel, PanelId, PanelUser, Plugin};
    use laravel::db::Builder;
    use laravel::model::{Column, Model};
    use laravel::routing::RouteModel;
    use serde::Serialize;
    use std::marker::PhantomData;

    /// What the tag manager needs from the application's user.
    pub trait TagManagerUser: PanelUser {
        /// Whether the user names and deletes the tags.
        fn manages_tags(&self) -> bool;
    }

    /// The application's tag model, which reaches the model's own API.
    pub trait TagModel: Model<Key = i64> + RouteModel<Key = i64> + Serialize {
        const NAME: Column<Self, String>;

        fn query() -> Builder<Self>;

        fn create_tag(name: String)
        -> impl Future<Output = laravel::Result<Self>> + Send;

        fn rename(
            &mut self,
            name: String,
        ) -> impl Future<Output = laravel::Result<()>> + Send;

        fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send;
    }

    /// The abilities, generic over any user and tag of the plugin's traits.
    pub struct TagPolicy;

    impl TagPolicy {
        pub fn view_any<U: TagManagerUser>(_user: &U) -> bool {
            true
        }

        pub fn create<U: TagManagerUser>(user: &U) -> bool {
            user.manages_tags()
        }

        pub fn update<U: TagManagerUser, T>(user: &U, _tag: &T) -> bool {
            user.manages_tags()
        }

        pub fn delete<U: TagManagerUser, T>(user: &U, _tag: &T) -> bool {
            user.manages_tags()
        }
    }

    #[halogen::resource(model = T, policy = TagPolicy, record_title_attribute = T::NAME)]
    impl<U: TagManagerUser, T: TagModel> halogen::ResourceHooks for TagResource<U, T> {
        fn form(form: Form<T>) -> Form<T> {
            form.components([TextInput::new(T::NAME).required()])
        }

        fn table(table: Table<T>) -> Table<T> {
            table.columns([TextColumn::new(T::NAME).searchable()])
        }

        async fn create_record(
            data: FormData<T>,
            _input: &(),
            _user: &U,
        ) -> laravel::Result<T> {
            T::create_tag(data.get(T::NAME).unwrap_or_default()).await
        }

        async fn save_record(
            mut tag: T,
            data: FormData<T>,
            _input: &(),
            _user: &U,
        ) -> laravel::Result<T> {
            if let Some(name) = data.get(T::NAME) {
                tag.rename(name).await?;
            }
            Ok(tag)
        }
    }

    /// The tags of the model that the application names.
    pub struct TagManager<T>(PhantomData<fn() -> T>);

    impl<T> Default for TagManager<T> {
        fn default() -> Self {
            Self(PhantomData)
        }
    }

    impl<U: TagManagerUser, P: PanelId, T: TagModel> Plugin<U, P> for TagManager<T> {
        const ID: &'static str = "tag-manager";
        const SCHEMA: u32 = halogen::schema::VERSION;
        type Config = ();

        fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
            panel.resource::<TagResource<U, T>>()
        }
    }
    //#endregion extending/publish-a-plugin/model-of-the-application

    /// The application's side, in its own crate.
    pub mod application {
        use super::TagModel;
        use crate::models::Tag;

        //#region extending/publish-a-plugin/application-tag-model
        use laravel::db::Builder;
        use laravel::model::Column;
        use laravel::str::Str;

        impl TagModel for Tag {
            const NAME: Column<Self, String> = Tag::name;

            fn query() -> Builder<Self> {
                Tag::query()
            }

            async fn create_tag(name: String) -> laravel::Result<Self> {
                Tag::create().slug(name.slug()).name(name).await
            }

            async fn rename(&mut self, name: String) -> laravel::Result<()> {
                self.update().slug(name.slug()).name(name).await
            }

            fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
                Tag::delete(self)
            }
        }
        //#endregion extending/publish-a-plugin/application-tag-model
    }
}

pub mod ship_plugins_tables {
    //#region extending/publish-a-plugin/8
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .create("announcements", |table| {
                table.id();
                table.string("title");
                table.timestamps();
            })
            .await
    }
    //#endregion extending/publish-a-plugin/8
}

pub mod ship_plugins_tables_2 {
    //#region extending/publish-a-plugin/9
    fn main() {
        println!("cargo::rerun-if-changed=database/migrations");
    }
    //#endregion extending/publish-a-plugin/9
}

pub mod ship_plugins_tables_3 {
    //#region extending/publish-a-plugin/10
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .alter("redirects", |table| {
                table
                    .foreign(["post_id"])
                    .references("posts", ["id"])
                    .cascade_on_delete();
            })
            .await
    }
    //#endregion extending/publish-a-plugin/10
}
