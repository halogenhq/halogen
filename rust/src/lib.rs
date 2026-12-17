//! Spatie's tags in a Halogen panel: a field that writes the tags of one type of a record, and a column, an entry and
//! a filter that read them, over `spatie-laravel-tags`.
//!
//! A model that carries tags implements `spatie_tags::HasTags`. [`Tags`] names one type of its tags, which its
//! [`input`](Tags::input) writes and its [`column`](Tags::column) and [`entry`](Tags::entry) show:
//!
//! ```ignore
//! use halogen_tags::{Tags, TagsPlugin};
//!
//! fn topics() -> Tags<Meetup> {
//!     Tags::of_type("topic").creates_tags_for(MeetupPolicy::create)
//! }
//!
//! form.components((topics().input("topics").label("Topics"),))
//! table.columns((topics().column("topic_names"),))
//! infolist.components((topics().entry("topic_names"),))
//!
//! Panel::new(AdminPolicy::view_panel).plugin::<TagsPlugin>()
//! ```
//!
//! The field's value is the tags that the record carries, `[{ "id": 3, "name": "Rust" }]`, each by its ID with its
//! name in the reader's locale, and a new one by its `name` alone, which a save creates in the saving user's locale for
//! a user whom `creates_tags_for` allows. A field writes its own type alone, so a tag of another type, such as a role,
//! is never attached through it. The plugin brings Spatie's tables, which `migrate` runs with the application's.

mod display;
mod tags;

use halogen::{AssetModule, CustomElements, Panel, PanelId, PanelUser, Plugin};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};

pub use self::tags::{SpatieTagsInput, TagChoice, Tags};

laravel::db::migrations!(fn migrations = "database/migrations");

/// The element of the field, which the panel serves at `/vendor/halogen-tags/`.
const BUNDLE: Embedded = laravel::embed!("dist");

/// What the Tags plugin registers in the application: Spatie's tables' migration and its configuration.
pub struct TagsServiceProvider;

impl ServiceProvider for TagsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

/// The Tags plugin, which brings Spatie's tables and the field's element.
#[derive(Default)]
pub struct TagsPlugin;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for TagsPlugin {
    const ID: &'static str = "halogen-tags";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(spatie_tags::service_provider());
        providers.add(TagsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.asset_module(
            AssetModule::embedded(CustomElements, "halogen-tags", BUNDLE, "halogen-tags.js")
                .components([<SpatieTagsInput as halogen::custom::CustomField>::COMPONENT])
                .stylesheets(["halogen-tags.css"])
                .schema(1),
        )
    }
}
