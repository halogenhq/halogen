//! Spatie's tags in a Halogen panel: a field that writes the tags of one type of a record, a column, an entry and a
//! filter that read them, and a page of each type's tags, over `spatie-laravel-tags`.
//!
//! A model that carries tags implements `spatie_tags::HasTags`. [`Tags`] names one type of its tags, which its
//! [`input`](Tags::input) writes and its [`column`](Tags::column), [`entry`](Tags::entry) and
//! [`filter`](Tags::filter) read:
//!
//! ```ignore
//! use halogen_tags::{Tags, TagsPage, TagsPlugin};
//!
//! fn topics() -> Tags<Meetup> {
//!     Tags::of_type("topic").creates_tags_for(MeetupPolicy::create)
//! }
//!
//! form.components((topics().input("topics").label("Topics"),))
//! table.columns((topics().column("topic_names"),)).filters((topics().filter::<User>("topics"),))
//! infolist.components((topics().entry("topic_names"),))
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(
//!     TagsPlugin::default()
//!         .page(TagsPage::of_type("topic").plural_model_label("Topics"))
//!         .owner::<Meetup>(),
//! )
//! ```
//!
//! The field's value is the tags that the record carries, `[{ "id": 3, "name": "Rust" }]`, each by its ID with its
//! name in the reader's locale, and a new one by its `name` alone, which a save creates in the saving user's locale for
//! a user whom `creates_tags_for` allows. A field writes its own type alone, so a tag of another type, such as a role,
//! is never attached through it. Under a tenant, each type is the tenant's own, stored as `topic:Publication:3`, unless
//! [`shared_type`](TagsPlugin::shared_type) shares it. The plugin brings Spatie's tables, which `migrate` runs with the
//! application's, and says every word from its catalog, `lang/en.json`.
//!
//! An application that keeps its tags in a model of its own, as Spatie's custom tag models do, implements [`TagsModel`]
//! for it and names it with [`tag_model`](TagsPlugin::tag_model), so the Tags pages list its tags.

mod display;
mod page;
mod tags;
mod text;
mod types;

use std::marker::PhantomData;
use std::sync::Arc;

use halogen::{AssetModule, CustomElements, Panel, PanelId, PanelUser, Plugin};
use laravel::auth::Authenticatable;
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::event::Dispatcher;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::routing::RouteModel;
use serde::{Deserialize, Serialize};
pub use spatie_tags;
use spatie_tags::{HasTags, Tag, TagModel};

pub use self::page::{RenameTag, RenameTagInput, TagPolicy, TagResource, TagsPage};
pub use self::tags::{SpatieTagsInput, SpatieTagsInputLabels, SpatieTagsInputProps, TagChoice, Tags};
pub use self::text::TagsText;
use self::types::SharedTypes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// The element of the field, which the panel serves at `/vendor/tags/`.
const BUNDLE: Embedded = laravel::embed!("dist");

/// What the plugin asks of the application's user, as `impl TagsUser for User`. A field's tags follow the field's own
/// gates, and this decides the Tags pages alone.
pub trait TagsUser: PanelUser {
    /// Whether the user opens the Tags pages, where they rename, order and delete the tags.
    fn can_manage_tags(&self) -> bool;
}

/// The tag model that the Tags pages list: Spatie's `Tag`, or the application's own, as a field's owner names it
/// through `HasTags::Tag`. The application implements it beside Spatie's `TagModel`, with its model's own `delete`:
///
/// ```ignore
/// impl TagsModel for Label {
///     fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
///         Label::delete(self)
///     }
/// }
/// ```
pub trait TagsModel: TagModel + RouteModel<Key = i64> + Serialize {
    /// Deletes the tag through the model's own `delete`, which runs its hooks and dispatches its events.
    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send;
}

impl TagsModel for Tag {
    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
        Tag::delete(self)
    }
}

/// The user whom the plugin directory's check signs in, who manages the tags.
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

impl TagsUser for CheckUser {
    fn can_manage_tags(&self) -> bool {
        true
    }
}

type Listen = fn(&mut Dispatcher);

/// What the Tags plugin registers in the application: Spatie's tables' migration, the types that every tenant shares,
/// and Spatie's cleanup of a deleted owner's tags.
pub struct TagsServiceProvider {
    shared: SharedTypes,
    owners: Vec<Listen>,
}

impl ServiceProvider for TagsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.instance(self.shared.clone());
        for listen in &self.owners {
            listen(app.events());
        }
    }
}

/// The Tags plugin, which brings Spatie's tables, the field's element and a page for each type that it names, over
/// Spatie's `Tag` unless [`tag_model`](Self::tag_model) names the application's own. The application configures it in
/// code for its panel, as `.plugin_with(TagsPlugin::default().page(TagsPage::of_type("topic")).owner::<Meetup>())`.
pub struct TagsPlugin<T = Tag> {
    pages: Vec<TagsPage>,
    shared: Vec<Option<String>>,
    owners: Vec<Listen>,
    model: PhantomData<fn() -> T>,
}

impl Default for TagsPlugin {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            shared: Vec::new(),
            owners: Vec::new(),
            model: PhantomData,
        }
    }
}

impl TagsPlugin {
    /// Lists the application's tag model `T` on the Tags pages in place of Spatie's `Tag`, as the fields of an owner
    /// whose `HasTags::Tag` is `T` write it.
    pub fn tag_model<T: TagsModel>(self) -> TagsPlugin<T> {
        TagsPlugin {
            pages: self.pages,
            shared: self.shared,
            owners: self.owners,
            model: PhantomData,
        }
    }
}

impl<T> TagsPlugin<T> {
    /// Adds the page of a type's tags, such as `TagsPage::of_type("topic")`, which the users whom
    /// [`TagsUser::can_manage_tags`] lets open.
    pub fn page(mut self, page: TagsPage) -> Self {
        self.pages.push(page);
        self
    }

    /// Keeps one set of the tags of `tag_type`, such as `language`, for every tenant, where each tenant has its own by
    /// default: a field, a filter and a page of the type then share its tags with every tenant.
    pub fn shared_type(mut self, tag_type: impl Into<String>) -> Self {
        self.shared.push(Some(tag_type.into()));
        self
    }

    /// Keeps one set of the tags without a type for every tenant, as [`shared_type`](Self::shared_type) does a type's.
    pub fn shared_untyped(mut self) -> Self {
        self.shared.push(None);
        self
    }

    /// Takes a deleted `M`'s tags off it, through Spatie's listener of the model's `Deleted` event, for each model
    /// whose tags a field writes. A bulk delete of a query bypasses it, as it does every model event.
    pub fn owner<M: HasTags>(mut self) -> Self {
        self.owners.push(spatie_tags::listen::<M>);
        self
    }
}

impl<U: TagsUser, P: PanelId, T: TagsModel> Plugin<U, P> for TagsPlugin<T> {
    const ID: &'static str = "tags";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(spatie_tags::service_provider());
        providers.add(TagsServiceProvider {
            shared: SharedTypes(Arc::from(self.shared.clone())),
            owners: self.owners.clone(),
        });
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        let panel = panel.catalog::<TagsText>().asset_module(
            AssetModule::embedded(CustomElements, "tags", BUNDLE, "halogen-tags.js")
                .components([<SpatieTagsInput as halogen::custom::CustomField>::COMPONENT])
                .stylesheets(["halogen-tags.css"])
                .schema(1),
        );
        self.pages.iter().fold(panel, |panel, page| {
            let mut page = page.clone();
            page.shared = self.shared.iter().any(|shared| shared.as_deref() == page.tag_type());
            panel.configured_resource(TagResource::<U, T>::with_configuration(page))
        })
    }
}
