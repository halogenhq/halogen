//! The Tags plugin conforms to the panel's plugin contract, and in an application of its own a meetup's topics are
//! Spatie's tags of the type `topic`: a field writes that type alone, creates a tag for a user whom it lets, finds the
//! type's tags as the user types, and a column and an entry show their names. The tests run on SQLite, or on the
//! database that `DATABASE_URL` names.

use halogen::entries::Infolist;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::{FixtureUser, assert_plugin_conforms, plugin_app};
use halogen::{Panel, PanelUser, any_user};
use halogen_react::React;
use halogen_tags::{Tags, TagsPlugin};
use laravel::Application;
use laravel::model::model;
use laravel::testing::prelude::*;
use serde_json::json;
use spatie_tags::HasTags;

laravel::db::migrations!(fn tables = "tests/migrations");

#[model(morph = "meetup")]
pub struct Meetup {
    pub id: i64,
    pub title: String,
}

impl HasTags for Meetup {
    type Tag = spatie_tags::Tag;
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
        false
    }

    /// Ada names new topics, and the others choose among those that exist.
    pub fn create_topics(user: &FixtureUser) -> bool {
        user.id == 1
    }
}

fn topics() -> Tags<Meetup> {
    Tags::of_type("topic").creates_tags_for(MeetupPolicy::create_topics)
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy)]
impl<U: PanelUser> halogen::ResourceHooks for MeetupResource<U> {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(), topics().input("topics")))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title), topics().column("topic_names")))
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((topics().entry("topic_names"),))
    }
}

fn create() -> Application {
    let panel = Panel::new(any_user::<FixtureUser>)
        .renderer::<React>()
        .plugin::<TagsPlugin>()
        .resource::<MeetupResource<FixtureUser>>();
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn ada() -> FixtureUser {
    FixtureUser::new(1, "Ada")
}

fn bao() -> FixtureUser {
    FixtureUser::new(2, "Bao")
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<FixtureUser, React>(TagsPlugin);
}

#[laravel::test(app = create)]
async fn a_field_writes_its_own_type_and_creates_a_tag_for_whom_it_lets(app: Application) -> laravel::Result<()> {
    let role = spatie_tags::Tags::new("en")?
        .create(json!({ "en": "admin" }), Some("role"))
        .await?;
    app.post("/admin/meetups")
        .json(json!({ "title": "Rust Hanoi", "topics": [{ "name": "Rust" }] }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    let meetup = Meetup::query().first_or_fail().await?;
    let attached = meetup.taggable().tags_with_type(Some("topic")).get().await?;
    assert_eq!(attached.len(), 1);
    assert_eq!(attached[0].name.0["en"], "Rust");

    let page = app.get("/admin/meetups/1/edit").acting_as(&bao()).await;
    let rust = attached[0].id;
    assert_eq!(
        page.assert_ok().json()["props"]["record"]["topics"],
        json!([{ "id": rust, "name": "Rust" }])
    );
    // Bao chooses among the topics that exist, and no field attaches a tag of another type.
    for topics in [json!([{ "name": "Go" }]), json!([{ "id": role.id, "name": "admin" }])] {
        app.patch("/admin/meetups/1")
            .json(json!({ "title": "Rust Hanoi", "topics": topics }))
            .acting_as(&bao())
            .await
            .assert_invalid(&["topics.0"]);
    }
    assert!(meetup.taggable().tags_with_type(Some("role")).get().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn the_field_finds_its_types_tags_and_the_list_and_view_page_show_their_names(
    app: Application,
) -> laravel::Result<()> {
    let tags = spatie_tags::Tags::new("en")?;
    let rust = tags
        .create(json!({ "en": "Rust", "vi": "Rust" }), Some("topic"))
        .await?;
    tags.create(json!({ "en": "Rusty admin" }), Some("role")).await?;
    let meetup = Meetup::create().title("Rust Hanoi").await?;
    meetup.taggable().sync_with_type(&[rust.id], Some("topic")).await?;

    app.get("/admin/meetups/fields/topics/options?search=Rus")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": rust.id.to_string(), "label": "Rust" }]));
    app.get(format!("/admin/meetups/fields/topics/options?values[]={}", rust.id))
        .acting_as(&bao())
        .await
        .assert_exact_json(json!([{ "value": rust.id.to_string(), "label": "Rust" }]));

    let view = app.get(format!("/admin/meetups/{}", meetup.id)).acting_as(&bao()).await;
    assert_eq!(
        view.assert_ok().json()["props"]["record"]["topic_names"],
        json!(["Rust"])
    );
    Ok(())
}
