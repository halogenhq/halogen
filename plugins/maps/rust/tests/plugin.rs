//! The Maps plugin conforms to the panel's plugin contract, and in an application of its own a venue's place fills two
//! columns or none, shows on its View page and links from the list, and a filter takes one. The tests run on SQLite, or
//! on the database that `DATABASE_URL` names.

use std::collections::BTreeMap;

use halogen::entries::Infolist;
use halogen::form::{Form, TextInput};
use halogen::table::{QueryFilter, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_custom_props, assert_plugin_conforms, plugin_app};
use halogen::{Panel, PanelUser, any_user};
use halogen_maps::{Coordinates, Maps};
use halogen_react::React;
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::Builder;
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

laravel::db::migrations!(fn tables = "tests/migrations");

#[model]
pub struct Venue {
    pub id: i64,
    pub name: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub gate_latitude: Option<Decimal>,
    pub gate_longitude: Option<Decimal>,
}

/// Ada moves the gates, and Bao the venues alone.
#[derive(Clone, Debug, Serialize)]
pub struct Organizer {
    pub id: i64,
}

impl Authenticatable for Organizer {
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

const ADA: Organizer = Organizer { id: 1 };
const BAO: Organizer = Organizer { id: 2 };

pub struct VenuePolicy;

impl VenuePolicy {
    pub fn view_any(_user: &Organizer) -> bool {
        true
    }

    pub fn view(_user: &Organizer, _venue: &Venue) -> bool {
        true
    }

    pub fn create(_user: &Organizer) -> bool {
        true
    }

    pub fn update(_user: &Organizer, _venue: &Venue) -> bool {
        true
    }

    pub fn delete(_user: &Organizer, _venue: &Venue) -> bool {
        true
    }

    pub fn move_gate(user: &Organizer) -> bool {
        user.id == ADA.id
    }
}

#[derive(halogen::Input, Serialize, Deserialize)]
pub struct Near {
    pub latitude: f64,
    pub longitude: f64,
}

fn place() -> Coordinates<Venue, Option<f64>> {
    Coordinates::new(Venue::latitude, Venue::longitude)
}

fn near(query: Builder<Venue>, _user: &Organizer, near: &Near) -> Builder<Venue> {
    query
        .filter(Venue::latitude.gt(near.latitude - 1.0))
        .filter(Venue::latitude.lt(near.latitude + 1.0))
}

#[halogen::resource(model = Venue, policy = VenuePolicy, user = Organizer)]
impl halogen::ResourceHooks for VenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            Coordinates::new(Venue::latitude, Venue::longitude)
                .center(21.0285, 105.8542)
                .zoom(12)
                .picker(),
            Coordinates::new(Venue::gate_latitude, Venue::gate_longitude)
                .label("Gate")
                .editable_for(VenuePolicy::move_gate)
                .picker(),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table
            .columns((
                TextColumn::new(Venue::name),
                place().column("place"),
                Coordinates::new(Venue::gate_latitude, Venue::gate_longitude).column("gate"),
            ))
            .filters([QueryFilter::new("near")
                .schema(|form: Form<Near>| {
                    form.components([Coordinates::new(Near::latitude, Near::longitude).required().picker()])
                })
                .query_with(near)])
    }

    fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
        infolist.components((place().entry("place"),))
    }
}

fn panel(plugin: Maps) -> Panel<Organizer> {
    Panel::new(any_user::<Organizer>)
        .renderer::<React>()
        .plugin_with(plugin)
        .resource::<VenueResource>()
}

fn own_tiles() -> Maps {
    Maps::default()
        .tiles("https://tiles.example.com:8443/{z}/{x}/{y}.png", "&copy; Example Maps")
        .link("https://maps.example.com/?q={lat},{lng}")
}

fn create() -> Application {
    application(panel(Maps::default()))
}

fn create_with_own_tiles() -> Application {
    application(panel(own_tiles()))
}

fn application<U: PanelUser>(panel: Panel<U>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

async fn venue(name: &str, place: Option<(f64, f64)>) -> laravel::Result<Venue> {
    Venue::create()
        .name(name)
        .latitude(place.map(|(latitude, _)| latitude))
        .longitude(place.map(|(_, longitude)| longitude))
        .await
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Organizer, React>(Maps::default());
    assert_plugin_conforms::<Organizer, React>(own_tiles());
}

#[test]
fn the_elements_get_the_props_that_they_read() {
    let panel = panel(Maps::default());
    assert_custom_props(
        &panel,
        "MapsPicker",
        include_str!("../resources/js/halogen/maps-picker.schema.json"),
    );
    assert_custom_props(
        &panel,
        "MapsEntry",
        include_str!("../resources/js/halogen/maps-entry.schema.json"),
    );
}

#[laravel::test(app = create)]
async fn the_view_page_shows_the_place_or_none(app: Application) -> laravel::Result<()> {
    let loft = venue("Loft", Some((21.0245, 105.8532))).await?;
    let yard = venue("Yard", None).await?;
    for (id, place) in [
        (loft.id, json!({ "lat": 21.0245, "lng": 105.8532 })),
        (yard.id, json!(null)),
    ] {
        app.get(format!("/admin/venues/{id}"))
            .acting_as(&ADA)
            .await
            .assert_ok()
            .assert_halogen()
            .equals("record.place", place);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_writes_both_columns_and_refuses_half_a_place(app: Application) -> laravel::Result<()> {
    let loft = venue("Loft", Some((21.0245, 105.8532))).await?;
    let save = async |latitude: Option<f64>, longitude: Option<f64>| {
        app.patch(format!("/admin/venues/{}", loft.id))
            .header("if-match", "*")
            .json(json!({
                "name": "Loft", "latitude": latitude, "longitude": longitude, "gate_latitude": null, "gate_longitude": null,
            }))
            .acting_as(&ADA)
            .await
    };
    save(Some(21.0), None).await.assert_invalid(&["longitude"]);
    save(Some(90.5), Some(105.0)).await.assert_invalid(&["latitude"]);
    for place in [(Some(0.0), Some(-180.0)), (None, None)] {
        save(place.0, place.1).await.assert_redirect();
        let saved = Venue::find_or_fail(loft.id).await?;
        assert_eq!((saved.latitude, saved.longitude), place);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn an_ability_keeps_the_place_of_those_who_lack_it(app: Application) -> laravel::Result<()> {
    let loft = venue("Loft", None).await?;
    for (user, gate) in [(BAO, None), (ADA, Some("21.0245".parse::<Decimal>()?))] {
        app.patch(format!("/admin/venues/{}", loft.id))
            .header("if-match", "*")
            .json(json!({
                "name": "Loft", "latitude": null, "longitude": null, "gate_latitude": "21.0245", "gate_longitude": "105.8532",
            }))
            .acting_as(&user)
            .await
            .assert_redirect();
        assert_eq!(Venue::find_or_fail(loft.id).await?.gate_latitude, gate);
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn a_column_links_each_place_and_a_filter_takes_one(app: Application) -> laravel::Result<()> {
    let loft = venue("Loft", Some((21.0245, 105.8532))).await?;
    venue("Pier", Some((0.00001, -0.5))).await?;
    venue("Yard", None).await?;

    app.get("/admin/venues")
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.place", "21.0245, 105.8532")
        .equals("records.data.1.place", "0.00001, -0.5")
        .equals("records.data.2.place", json!(null));
    app.get("/admin/venues?filter[near][latitude]=21.1&filter[near][longitude]=105.9")
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([loft.id]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_panel_allows_openstreetmap(app: Application) -> laravel::Result<()> {
    let page = shown(&app).await?;
    assert!(page.0.contains("https://tile.openstreetmap.org"), "{}", page.0);
    assert!(
        page.1.contains("https://www.openstreetmap.org/?mlat={lat}"),
        "{}",
        page.1
    );
    Ok(())
}

#[laravel::test(app = create_with_own_tiles)]
async fn a_panel_reads_its_own_tiles_and_allows_their_host_alone(app: Application) -> laravel::Result<()> {
    let page = shown(&app).await?;
    assert!(
        page.0.contains("https://tiles.example.com:8443") && !page.0.contains("openstreetmap"),
        "{}",
        page.0
    );
    assert!(
        page.1.contains("https://tiles.example.com:8443/{z}/{x}/{y}.png")
            && page.1.contains("https://maps.example.com/?q={lat},{lng}"),
        "{}",
        page.1
    );
    Ok(())
}

/// The sources of images and the resource of a venue's View page.
async fn shown(app: &Application) -> laravel::Result<(String, String)> {
    let loft = venue("Loft", Some((21.0245, 105.8532))).await?;
    let page = app.get(format!("/admin/venues/{}", loft.id)).acting_as(&ADA).await;
    page.assert_ok();
    let policy = page.header("content-security-policy").unwrap_or_default().to_owned();
    let images = policy
        .split(';')
        .find(|directive| directive.trim().starts_with("img-src"));
    // The page's JSON escapes each slash.
    Ok((images.unwrap_or_default().to_owned(), page.text().replace("\\/", "/")))
}

#[test]
#[should_panic(expected = "has no {z}")]
fn tiles_need_a_zoom() {
    let _ = Maps::default().tiles("https://a.example.com/{x}/{y}.png", "© A");
}

#[test]
#[should_panic(expected = "needs https and one host")]
fn tiles_need_https() {
    let _ = Maps::default().tiles("http://a.example.com/{z}/{x}/{y}.png", "© A");
}

#[test]
#[should_panic(expected = "needs https and one host")]
fn tiles_have_one_host() {
    let _ = Maps::default().tiles("https://{s}.example.com/{z}/{x}/{y}.png", "© A");
}

#[test]
#[should_panic(expected = "name whom the map credits")]
fn tiles_need_a_credit() {
    let _ = Maps::default().tiles("https://a.example.com/{z}/{x}/{y}.png", " ");
}

#[test]
#[should_panic(expected = "needs http or https, {lat} and {lng}")]
fn a_link_needs_a_place() {
    let _ = Maps::default().link("https://a.example.com/{lat}");
}

#[test]
#[should_panic(expected = "needs http or https")]
fn a_link_runs_no_script() {
    let _ = Maps::default().link("javascript:alert('{lat}{lng}')");
}

#[test]
#[should_panic(expected = "is no place")]
fn a_center_is_on_the_world() {
    let _ = place().center(105.8542, 21.0285);
}

#[test]
#[should_panic(expected = "isn't between 0 and 19")]
fn a_zoom_has_tiles() {
    let _ = place().zoom(20);
}

#[test]
fn the_words_are_in_vietnamese() {
    let words: BTreeMap<String, String> = serde_json::from_str(include_str!("../lang/vi.json")).unwrap();
    let source = include_str!("../src/coordinates.rs");
    for word in words.keys() {
        assert!(source.contains(&format!("\"{word}\"")), "no map says {word:?}");
    }
}
