//! Spatie's [media library](spatie_medialibrary) in a Halogen panel: a field that uploads, orders, renames,
//! describes, crops and deletes the media of one collection of a record, their images in a record's list and on its
//! View page, and a Media page over every collection.
//!
//! The field keeps its value in Spatie's `media` table, through Halogen's related value:
//!
//! ```ignore
//! use halogen_media_library::{MediaCollection, MediaUpload};
//! use spatie_medialibrary::{Collection, Conversion};
//!
//! pub fn photos() -> Collection {
//!     Collection::new("photos")
//!         .accepts_mime_types(["image/jpeg", "image/png", "image/webp"])
//!         .conversion(Conversion::new("thumb").width(320))
//! }
//!
//! form.components((
//!     TextInput::new(Meetup::title),
//!     MediaUpload::related("photos", MediaCollection::new(photos()).preview("thumb").reorderable().image_editor()),
//! ))
//! ```
//!
//! Halogen's image column and entry show the collection:
//!
//! ```ignore
//! ImageColumn::related("photos", MediaCollection::new(photos()).preview("thumb")).square().limit(3)
//! ImageEntry::related::<MediaCollection<Meetup>>("photos").wrap()
//! ```
//!
//! The application's user says who sees the Media page and who changes the media there, through
//! [`MediaUser`]. In a record's form, the record's own policy decides, as for any field.

mod collection;
mod existing;
mod field;
mod links;
mod page;
mod placement;
mod policy;
mod property;
mod texts;

use std::sync::OnceLock;

use halogen::cluster::ClusterInfo;
use halogen::custom::CustomField;
use halogen::i18n::Label;
use halogen::{AnyPanel, AssetModule, Cluster, CustomElements, Panel, PanelId, Plugin};
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::http::middleware::ValidateSignature;
pub use spatie_medialibrary;

pub use self::collection::MediaCollection;
pub use self::field::{
    Crop, ExistingMedia, KeptMedia, MediaItem, MediaUpload, MediaUploadLabels, MediaUploadProps, NewMedia,
};
pub use self::page::{
    DownloadMedia, EditMedia, EditMediaInput, MediaFile, MediaFiles, MediaKind, MediaResource, RegenerateConversions,
    RegenerateMedia,
};
pub use self::placement::Placement;
pub use self::policy::{CheckUser, MediaPolicy, MediaUser};
pub use self::property::MediaProperty;
pub use self::texts::{MediaLanguage, MediaPropertyProps, MediaTextsLabels, MediaTextsProps, MediaTextsValue};

use self::texts::{MediaTexts, Texts};

/// The plugin's asset module and the files that it imports, which the crate embeds.
const BUNDLE: Embedded = laravel::embed!("dist");
// Spatie's provider serves its own assets under `media-library`, and laravel-rust replaces a namespace's assets when it
// is registered again.
const NAMESPACE: &str = "media-library-panel";

/// Spatie's media library in the panel: the field's element and the Media page.
#[derive(Clone, Default)]
pub struct MediaLibraryPlugin {
    cluster: Option<ClusterInfo>,
    navigation_group: Option<Label>,
    navigation_label: Option<Label>,
    preview: Option<String>,
    without_media_page: bool,
    across_tenants: bool,
    properties: Vec<MediaProperty>,
    // The panel's, once it boots, the main one first.
    content_locales: OnceLock<Vec<(String, Label)>>,
    // Whether the request's user may open the Media page, by the panel's user type, which a field doesn't know.
    opens_media_page: OnceLock<fn() -> policy::Answer>,
}

impl MediaLibraryPlugin {
    /// Files the Media page in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.cluster = Some(ClusterInfo::of::<C>());
        self
    }

    /// Files the Media page under the application's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.navigation_group = Some(group.into());
        self
    }

    /// Names the Media page's navigation item, "Media" by default.
    pub fn navigation_label(mut self, label: impl Into<Label>) -> Self {
        self.navigation_label = Some(label.into());
        self
    }

    /// Previews each media of the Media page with its `conversion` once it exists, in place of the original.
    pub fn preview(mut self, conversion: impl Into<String>) -> Self {
        self.preview = Some(conversion.into());
        self
    }

    /// Keeps the field, the image column and the entry alone, as for a panel whose users see only their own records'
    /// media. A field with [`existing_media`](MediaCollection::existing_media) then offers no files, which are the
    /// page's.
    pub fn without_media_page(mut self) -> Self {
        self.without_media_page = true;
        self
    }

    /// Lets the Media page of a panel with tenants list every tenant's media, and a field with
    /// [`existing_media`](MediaCollection::existing_media) offer them, for a panel whose users who see the page may see
    /// them all, such as the application's own staff. Without it, such a panel fails to boot.
    pub fn across_tenants(mut self) -> Self {
        self.across_tenants = true;
        self
    }

    /// The texts that the Media page's window edits and its search finds. An alternative text among them adds a filter
    /// of the images without one. Give it the properties of your fields.
    ///
    /// ```ignore
    /// MediaLibraryPlugin::default().properties([MediaProperty::alternative_text(), MediaProperty::credit()])
    /// ```
    pub fn properties(mut self, properties: impl IntoIterator<Item = MediaProperty>) -> Self {
        self.properties = properties.into_iter().collect();
        self
    }

    /// The texts of the Media page.
    pub(crate) fn texts(&self) -> Texts {
        self.texts_of(&self.properties)
    }

    /// `properties` in the panel's content languages.
    pub(crate) fn texts_of(&self, properties: &[MediaProperty]) -> Texts {
        Texts::new(
            properties.to_vec(),
            self.content_locales.get().cloned().unwrap_or_default(),
        )
    }

    pub(crate) fn page_preview(&self) -> Option<&str> {
        self.preview.as_deref()
    }

    pub(crate) async fn opens_media_page(&self) -> laravel::Result<bool> {
        match self.opens_media_page.get() {
            Some(opens) => opens().await,
            None => Ok(false),
        }
    }

    fn placement(&self) -> Placement {
        Placement {
            cluster: self.cluster,
            group: self.cluster.is_none().then(|| self.navigation_group.clone()).flatten(),
            label: self.navigation_label.clone(),
            has_texts: !self.properties.is_empty(),
            has_alternative_text: self.texts().has_alternative_text(),
        }
    }
}

impl<U: MediaUser, P: PanelId> Plugin<U, P> for MediaLibraryPlugin {
    const ID: &'static str = "media-library";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    // Where `assert_plugin_conforms` reads the components' props schemas, in an application's tests as in the crate's.
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = spatie_medialibrary::Config;

    fn providers(&self, providers: &mut Providers) {
        providers.add(SpatieMediaLibrary(spatie_medialibrary::service_provider()));
        providers.add(MediaLibraryServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, config: &spatie_medialibrary::Config) -> Panel<U, P> {
        let _ = self.opens_media_page.set(policy::opens_media_page::<U>);
        let mut panel = panel
            .asset_module(
                AssetModule::embedded(CustomElements, NAMESPACE, BUNDLE, "media-library.js")
                    .components([MediaUpload::COMPONENT, MediaTexts::COMPONENT])
                    .stylesheets(["media-library.css"])
                    .schema(1),
            )
            .content_security_policy_disk(&config.disk);
        if let Some(disk) = &config.conversions_disk {
            panel = panel.content_security_policy_disk(disk);
        }
        if self.without_media_page {
            return panel;
        }
        panel.configured_resource(MediaResource::<U>::with_configuration(self.placement()))
    }

    // Spatie's `media` table keeps no tenant, so the Media page would show one tenant's media to another's staff.
    async fn boot(&self, panel: &AnyPanel<U>, _config: &spatie_medialibrary::Config) -> laravel::Result<()> {
        if panel.has_tenancy() && !self.without_media_page && !self.across_tenants {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has tenants, and the Media page lists every tenant's media, since Spatie's `media` \
                 table keeps no tenant: add the plugin with `MediaLibraryPlugin::default().across_tenants()` where \
                 whoever sees the page may see them all, or with `.without_media_page()`",
                panel.id()
            )));
        }
        if let Some(problem) = MediaProperty::problems(&self.properties).first() {
            return Err(laravel::Error::msg(format!(
                "the media library of the panel `{}`: {problem}",
                panel.id()
            )));
        }
        let locales = panel.content_locales().into_iter();
        let _ = self
            .content_locales
            .set(locales.map(|(code, label)| (code.to_owned(), label.clone())).collect());
        Ok(())
    }
}

// Every Spatie crate's provider is one type, `Package`, and laravel-rust registers an added provider of a type once.
struct SpatieMediaLibrary<P>(P);

impl<P: ServiceProvider> ServiceProvider for SpatieMediaLibrary<P> {
    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        self.0.register(app);
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        self.0.boot(app).await
    }
}

/// The Media page's store and the route that serves a private collection's files where their disk signs no URL,
/// once for the application, whichever panels add the plugin.
struct MediaLibraryServiceProvider;

impl ServiceProvider for MediaLibraryServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(MediaFiles);
        app.translations(laravel::embed!("lang"));
        app.routing().routes(|route| {
            route.get(links::FILE_ROUTE, links::serve).middleware(ValidateSignature);
        });
    }
}
