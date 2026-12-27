//! Puts a place on a map in a Halogen panel: in a form, on a record's View page, in a list and in a filter.
//!
//! The place is in two columns of numbers. Name it once and use it wherever the resource shows it:
//!
//! ```ignore
//! use halogen_maps::Coordinates;
//!
//! fn place() -> Coordinates<Venue, Option<f64>> {
//!     Coordinates::new(Venue::latitude, Venue::longitude).center(21.0285, 105.8542)
//! }
//!
//! form.components((TextInput::new(Venue::name), place().picker()));
//! table.columns((TextColumn::new(Venue::name), place().column("place")));
//! infolist.components((place().entry("place"),));
//! ```
//!
//! The panel adds the plugin, whose maps come from OpenStreetMap's tile server unless [`Maps::tiles`] names another:
//!
//! ```ignore
//! Panel::new(any_user::<User>).plugin::<Maps>()
//! ```

mod coordinates;

use halogen::csp::Directive;
use halogen::{AssetModule, CustomElements, Panel, PanelId, PanelUser, Plugin};
use laravel::container::Registrar;
use laravel::embed::Embedded;
use laravel::foundation::{Providers, ServiceProvider};
use serde::Serialize;

pub use self::coordinates::Coordinates;

const BUNDLE: Embedded = laravel::embed!("dist");

const PICKER: &str = "MapsPicker";
const ENTRY: &str = "MapsEntry";

/// The maps of [`Coordinates`], from OpenStreetMap's tiles unless [`tiles`](Self::tiles) names others.
#[derive(Clone, Debug)]
pub struct Maps {
    tiles: Tiles,
    link: String,
}

#[derive(Clone, Debug, Serialize)]
struct Tiles {
    url: String,
    attribution: String,
}

impl Default for Maps {
    fn default() -> Self {
        Self {
            tiles: Tiles {
                url: "https://tile.openstreetmap.org/{z}/{x}/{y}.png".into(),
                attribution:
                    r#"&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap</a> contributors"#.into(),
            },
            link: "https://www.openstreetmap.org/?mlat={lat}&mlon={lng}#map=16/{lat}/{lng}".into(),
        }
    }
}

impl Maps {
    /// Loads the maps from another tile server, whose host the panel's content security policy then allows. The
    /// browser reads `url`, with any key in it. The `attribution` is the credit that the server asks for, as HTML:
    ///
    /// ```ignore
    /// Maps::default().tiles("https://tiles.example.com/{z}/{x}/{y}.png", "&copy; Example Maps")
    /// ```
    ///
    /// # Panics
    ///
    /// When `url` lacks `{z}`, `{x}` or `{y}`, isn't `https` or has a placeholder in its host, and when
    /// `attribution` is blank.
    #[track_caller]
    pub fn tiles(mut self, url: impl Into<String>, attribution: impl Into<String>) -> Self {
        let (url, attribution) = (url.into(), attribution.into());
        for part in ["{z}", "{x}", "{y}"] {
            assert!(url.contains(part), "the tiles' URL `{url}` has no {part}");
        }
        assert!(
            origin(&url).is_some(),
            "the tiles' URL `{url}` needs https and one host, without a placeholder in it"
        );
        assert!(
            !attribution.trim().is_empty(),
            "the tiles have no attribution: name whom the map credits, as the tile server asks"
        );
        self.tiles = Tiles { url, attribution };
        self
    }

    /// Sets where an entry and a column open a place, such as `https://maps.example.com/?q={lat},{lng}`.
    ///
    /// # Panics
    ///
    /// When `url` isn't `http` or `https`, or lacks `{lat}` or `{lng}`.
    #[track_caller]
    pub fn link(mut self, url: impl Into<String>) -> Self {
        let url = url.into();
        assert!(
            (url.starts_with("https://") || url.starts_with("http://"))
                && url.contains("{lat}")
                && url.contains("{lng}"),
            "the link `{url}` needs http or https, {{lat}} and {{lng}}"
        );
        self.link = url;
        self
    }
}

// The scheme and the host of a tiles' URL that every tile shares.
fn origin(url: &str) -> Option<&str> {
    const SCHEME: &str = "https://";
    let host = url.strip_prefix(SCHEME)?.split_once('/')?.0;
    let is_plain = |character: char| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | ':');
    (!host.is_empty() && host.chars().all(is_plain)).then(|| &url[..SCHEME.len() + host.len()])
}

impl<U: PanelUser, P: PanelId> Plugin<U, P> for Maps {
    const ID: &'static str = "maps";
    // The schema version that the bundle in `dist` was built for, which its asset module lists too.
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    const MANIFEST_DIR: Option<&'static str> = Some(env!("CARGO_MANIFEST_DIR"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(MapsServiceProvider);
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel
            .asset_module(
                AssetModule::embedded(CustomElements, "maps-panel", BUNDLE, "maps.js")
                    .components([PICKER, ENTRY])
                    .stylesheets(["leaflet.css", "maps.css"])
                    .schema(1),
            )
            .content_security_policy(Directive::ImgSrc, origin(&self.tiles.url).map(str::to_owned))
    }
}

struct MapsServiceProvider;

impl ServiceProvider for MapsServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.translations(laravel::embed!("lang"));
    }
}
