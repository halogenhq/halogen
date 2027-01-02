//! The Translatable plugin conforms to the panel's plugin contract, and in an application of its own a meetup's title
//! goes through Spatie's model API: a save sets each changed locale through the model's mutator and Spatie's event,
//! removes a blank one and keeps one that the panel doesn't list, the list and the View page show the title through
//! the accessor with the model's own fallback, and the boot refuses a column that the model doesn't translate. The
//! tests run on SQLite, or on the database that `DATABASE_URL` names.

use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_panel_boots, assert_plugin_conforms, plugin_app};
use halogen::{Panel, PanelUser, any_user};
use halogen_react::React;
use halogen_translatable::Translatable;
use halogen_translatable::spatie_translatable::{
    Error, HasTranslations, Result, Translatable as Settings, TranslationHasBeenSetEvent, Value,
};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::Json;
use laravel::event;
use laravel::hash::PasswordHash;
use laravel::model::{Created, Updated, model};
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;

laravel::db::migrations!(fn tables = "tests/migrations");

#[model]
pub struct Meetup {
    pub id: i64,
    pub title: Json<Value>,
    pub city: String,
    #[serde(skip)]
    #[default]
    pub briefing: Option<Json<Value>>,
}

impl HasTranslations for Meetup {
    const TRANSLATABLE: &'static [&'static str] = &["title", "briefing"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "title" => Some(&self.title.0),
            "briefing" => self.briefing.as_ref().map(|briefing| &briefing.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> Result<&mut Value> {
        match column {
            "title" => Ok(&mut self.title.0),
            "briefing" => Ok(&mut self.briefing.get_or_insert(Json(Value::Null)).0),
            _ => Err(Error::UnknownColumn(column.into())),
        }
    }

    // A meetup in Hanoi falls back to its Vietnamese title.
    fn get_fallback_locale(&self) -> Option<&str> {
        (self.city == "Hanoi").then_some("vi")
    }

    // Spaces typed twice are one.
    fn mutate_translation(&mut self, _key: &str, _locale: &str, value: Value, _settings: &Settings) -> Result<Value> {
        Ok(match value {
            Value::String(text) => Value::String(text.split_whitespace().collect::<Vec<_>>().join(" ")),
            value => value,
        })
    }

    // The list and the View page show the title with its city.
    fn access_translation(&self, _key: &str, value: Value) -> Result<Value> {
        Ok(match value {
            Value::String(text) => Value::String(format!("{text} ({})", self.city)),
            value => value,
        })
    }
}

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

pub struct MeetupPolicy;

impl MeetupPolicy {
    pub fn view_any<U>(_user: &U) -> bool {
        true
    }

    pub fn view<U>(_user: &U, _meetup: &Meetup) -> bool {
        true
    }

    pub fn create<U>(_user: &U) -> bool {
        true
    }

    pub fn update<U>(_user: &U, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete<U>(_user: &U, _meetup: &Meetup) -> bool {
        true
    }
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy)]
impl<U: PanelUser> halogen::ResourceHooks for MeetupResource<U> {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).translatable().required(),
            TextInput::new(Meetup::city).required(),
            TextInput::new(Meetup::briefing).translatable(),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title).translatable().searchable(),))
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((TextEntry::new(Meetup::title).translatable(),))
    }
}

fn panel(plugin: Translatable) -> Panel<Organizer> {
    Panel::new(any_user::<Organizer>)
        .renderer::<React>()
        .content_locale("en", "English")
        .content_locale("vi", "Tiếng Việt")
        .plugin_with(plugin)
        .resource::<MeetupResource<Organizer>>()
}

fn create() -> Application {
    let app =
        plugin_app(env!("CARGO_MANIFEST_DIR"), panel(Translatable::new().model::<Meetup>())).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn ada() -> Organizer {
    Organizer { id: 1 }
}

async fn meetup(title: Value, city: &str) -> laravel::Result<Meetup> {
    Meetup::create().title(Json(title)).city(city).await
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Organizer, React>(Translatable::new());
    assert_plugin_conforms::<Organizer, React>(Translatable::new().model::<Meetup>());
}

#[test]
#[should_panic(expected = "the panel's translation driver doesn't translate the column")]
fn the_boot_refuses_a_model_that_the_plugin_doesnt_name() {
    assert_panel_boots(&panel(Translatable::new()));
}

#[laravel::test(app = create)]
async fn a_create_sets_each_locale_through_the_mutator_and_spatie_s_event(app: Application) -> laravel::Result<()> {
    let events = event::fake()
        .only::<TranslationHasBeenSetEvent>()
        .only::<Created<Meetup>>()
        .only::<Updated<Meetup>>();
    app.post("/admin/meetups")
        .json(json!({ "title": { "en": "Rust  meetup", "vi": "Gặp mặt  Rust" }, "city": "Hanoi" }))
        .acting_as(&ada())
        .await
        .assert_redirect();

    let meetup = Meetup::query().first_or_fail().await?;
    assert_eq!(meetup.title.0, json!({ "en": "Rust meetup", "vi": "Gặp mặt Rust" }));
    let set = events.dispatched::<TranslationHasBeenSetEvent>();
    let locales: Vec<&str> = set.iter().map(|event| event.locale.as_str()).collect();
    assert_eq!(locales, ["en", "vi"]);
    assert_eq!(set[0].old_value, json!(""));
    assert_eq!(set[0].new_value, json!("Rust meetup"));
    // laravel-rust has no unsaved model, so the create inserts empty maps and an update writes the translations.
    assert_eq!(events.dispatched::<Created<Meetup>>()[0].model.title.0, json!({}));
    assert_eq!(events.dispatched::<Updated<Meetup>>()[0].model.title, meetup.title);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_edit_sets_only_the_changed_locales_and_keeps_one_that_the_panel_doesnt_list(
    app: Application,
) -> laravel::Result<()> {
    let meetup = meetup(
        json!({ "en": "Rust meetup", "vi": "Gặp mặt Rust", "fr": "Rencontre Rust" }),
        "Hanoi",
    )
    .await?;
    let events = event::fake().only::<TranslationHasBeenSetEvent>();
    app.patch(format!("/admin/meetups/{}", meetup.id))
        .header("if-match", "*")
        .json(json!({ "title": { "en": "Rust meetup", "vi": " " }, "city": "Hanoi" }))
        .acting_as(&ada())
        .await
        .assert_redirect();

    let saved = Meetup::query().first_or_fail().await?;
    assert_eq!(saved.title.0, json!({ "en": "Rust meetup", "fr": "Rencontre Rust" }));
    // Spatie forgets a locale by setting the ones that stay again.
    let set: Vec<String> = events
        .dispatched::<TranslationHasBeenSetEvent>()
        .iter()
        .map(|event| event.locale.clone())
        .collect();
    assert_eq!(set, ["en", "fr"]);

    let unchanged = event::fake().only::<TranslationHasBeenSetEvent>();
    app.patch(format!("/admin/meetups/{}", meetup.id))
        .header("if-match", "*")
        .json(json!({ "title": { "en": "Rust meetup" }, "city": "Hanoi" }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    unchanged.assert_nothing_dispatched();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_column_that_the_model_hides_keeps_the_locales_that_the_page_shows_empty(
    app: Application,
) -> laravel::Result<()> {
    app.post("/admin/meetups")
        .json(json!({
            "title": { "en": "Rust meetup" },
            "city": "Hanoi",
            "briefing": { "en": "Doors at six", "vi": "Mở cửa lúc sáu giờ" }
        }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    let meetup = Meetup::query().first_or_fail().await?;
    let briefing = |meetup: Meetup| meetup.briefing.map(|briefing| briefing.0);
    app.get(format!("/admin/meetups/{}/edit", meetup.id))
        .acting_as(&ada())
        .await
        .assert_halogen()
        .missing("record.briefing");

    for (sent, kept) in [
        (json!({ "en": "", "vi": null }), "Doors at six"),
        (json!({ "en": "Doors at seven", "vi": "" }), "Doors at seven"),
    ] {
        app.patch(format!("/admin/meetups/{}", meetup.id))
            .header("if-match", "*")
            .json(json!({ "title": { "en": "Rust meetup" }, "city": "Hanoi", "briefing": sent }))
            .acting_as(&ada())
            .await
            .assert_redirect();
        assert_eq!(
            briefing(Meetup::find_or_fail(meetup.id).await?),
            Some(json!({ "en": kept, "vi": "Mở cửa lúc sáu giờ" }))
        );
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn the_list_and_the_view_page_fall_back_to_the_model_s_own_locale_through_the_accessor(
    app: Application,
) -> laravel::Result<()> {
    let hanoi = meetup(json!({ "vi": "Gặp mặt Rust" }), "Hanoi").await?;

    app.get("/admin/meetups?locale=en")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.title", "Gặp mặt Rust (Hanoi)")
        .equals("records.data.0.$locales", json!({ "title": "vi" }));
    app.get(format!("/admin/meetups/{}?locale=en", hanoi.id))
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.title", "Gặp mặt Rust (Hanoi)");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_list_falls_back_to_the_application_s_locale_and_the_edit_form_shows_what_the_column_stores(
    app: Application,
) -> laravel::Result<()> {
    let berlin = meetup(json!({ "en": "Rust meetup" }), "Berlin").await?;

    app.get("/admin/meetups?locale=vi")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.title", "Rust meetup (Berlin)")
        .equals("records.data.0.$locales", json!({ "title": "en" }));
    app.get(format!("/admin/meetups/{}/edit", berlin.id))
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.title", json!({ "en": "Rust meetup" }));
    Ok(())
}
