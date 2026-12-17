//! The Tags plugin conforms to the panel's plugin contract, and in an application of its own a meetup's topics are
//! Spatie's tags of the type `topic`: a field writes that type alone and creates a tag for a user whom it lets, a
//! filter keeps the meetups with any or all of the chosen topics, the Topics page renames, orders and deletes them, and
//! a deleted meetup leaves no assignment behind. The tests run on SQLite, or on the database that `DATABASE_URL`
//! names.

use halogen::entries::Infolist;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_plugin_conforms, plugin_app};
use halogen::{Panel, PanelUser, any_user};
use halogen_react::React;
use halogen_tags::{CheckUser, Tags, TagsPage, TagsPlugin, TagsUser};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, col};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::json;
use spatie_tags::{HasTags, Tag};

laravel::db::migrations!(fn tables = "tests/migrations");

#[model(morph = "meetup")]
pub struct Meetup {
    pub id: i64,
    pub title: String,
}

impl HasTags for Meetup {
    type Tag = spatie_tags::Tag;
}

/// An organizer of the meetups: Ada names new topics and keeps the topics' list, and Bao chooses among the topics that
/// exist.
#[derive(Clone, Debug, Serialize)]
pub struct Organizer {
    pub id: i64,
    pub name: String,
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

impl TagsUser for Organizer {
    fn can_manage_tags(&self) -> bool {
        self.id == 1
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

    pub fn create_topics(user: &Organizer) -> bool {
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
        table
            .columns((TextColumn::new(Meetup::title), topics().column("topic_names")))
            .filters((
                topics().filter::<U>("topics"),
                topics().filter_matching_all::<U>("every_topic"),
            ))
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((topics().entry("topic_names"),))
    }
}

fn plugin() -> TagsPlugin {
    TagsPlugin::default()
        .page(TagsPage::of_type("topic").plural_model_label("Topics"))
        .owner::<Meetup>()
}

fn create() -> Application {
    let panel = Panel::new(any_user::<Organizer>)
        .renderer::<React>()
        .plugin_with(plugin())
        .resource::<MeetupResource<Organizer>>();
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

fn ada() -> Organizer {
    Organizer {
        id: 1,
        name: "Ada".to_owned(),
    }
}

fn bao() -> Organizer {
    Organizer {
        id: 2,
        name: "Bao".to_owned(),
    }
}

async fn topic(name: &str) -> laravel::Result<Tag> {
    spatie_tags::Tags::new("en")?
        .create(json!({ "en": name }), Some("topic"))
        .await
}

async fn meetup(title: &str, tags: &[&Tag]) -> laravel::Result<Meetup> {
    let meetup = Meetup::create().title(title).await?;
    let ids: Vec<i64> = tags.iter().map(|tag| tag.id).collect();
    meetup.taggable().attach(&ids).await?;
    Ok(meetup)
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Organizer, React>(TagsPlugin::default());
    assert_plugin_conforms::<Organizer, React>(plugin());
    assert_plugin_conforms::<CheckUser, React>(TagsPlugin::default());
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

    app.get("/admin/meetups/1/edit")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.topics", json!([{ "id": attached[0].id, "name": "Rust" }]));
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
    let meetup = meetup("Rust Hanoi", &[&rust]).await?;

    app.get("/admin/meetups/fields/topics/options?search=Rus")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": rust.id.to_string(), "label": "Rust" }]));
    app.get(format!("/admin/meetups/fields/topics/options?values[]={}", rust.id))
        .acting_as(&bao())
        .await
        .assert_exact_json(json!([{ "value": rust.id.to_string(), "label": "Rust" }]));

    app.get(format!("/admin/meetups/{}", meetup.id))
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.topic_names", json!(["Rust"]));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_filter_keeps_the_meetups_with_any_or_every_chosen_topic(app: Application) -> laravel::Result<()> {
    let (rust, go) = (topic("Rust").await?, topic("Go").await?);
    let admin = spatie_tags::Tags::new("en")?
        .create(json!({ "en": "Rusty admin" }), Some("role"))
        .await?;
    let rust_only = meetup("Rust Hanoi", &[&rust]).await?;
    let both = meetup("Systems night", &[&rust, &go]).await?;
    let none = meetup("Hiring fair", &[&admin]).await?;
    let list = async |query: String| {
        app.get(format!("/admin/meetups?{query}"))
            .acting_as(&bao())
            .await
            .assert_ok()
            .assert_halogen()
    };

    let any = format!("filter[topics][]={}&filter[topics][]={}", rust.id, go.id);
    list(any)
        .await
        .assert_count_table_records(2)
        .assert_can_see_table_records([rust_only.id, both.id]);
    let every = format!("filter[every_topic][]={}&filter[every_topic][]={}", rust.id, go.id);
    list(every)
        .await
        .assert_count_table_records(1)
        .assert_can_see_table_records([both.id]);
    // A tag of another type isn't one of the filter's, so the list ignores it.
    let other = format!("filter[topics][]={}", admin.id);
    list(other)
        .await
        .assert_count_table_records(3)
        .assert_can_see_table_records([rust_only.id, both.id, none.id]);

    app.get("/admin/meetups/filters/topics/options?search=Ru")
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": rust.id.to_string(), "label": "Rust" }]));
    app.get(format!(
        "/admin/meetups/filters/topics/options?values[]={}&values[]={}",
        go.id, admin.id
    ))
    .acting_as(&bao())
    .await
    .assert_exact_json(json!([{ "value": go.id.to_string(), "label": "Go" }]));
    Ok(())
}

#[laravel::test(app = create)]
async fn the_topics_page_renames_orders_and_deletes_the_types_tags(app: Application) -> laravel::Result<()> {
    let (rust, go) = (topic("Rust").await?, topic("Go").await?);
    spatie_tags::Tags::new("en")?
        .create(json!({ "en": "Rusty admin" }), Some("role"))
        .await?;
    let meetup = meetup("Rust Hanoi", &[&rust]).await?;
    let find = async |id: i64| Tag::query().filter(Tag::id.eq(id)).first().await;

    app.get("/admin/topic-tags")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(2)
        .equals("records.data.0.id", rust.id)
        .equals("records.data.1.id", go.id);

    app.post(format!("/admin/topic-tags/{}/actions/rename-tag", rust.id))
        .json(json!({ "names": { "en": "Rust lang", "vi": "Rust (tiếng Việt)" } }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    let renamed = find(rust.id).await?.expect("the tag stays");
    assert_eq!(renamed.name.0, json!({ "en": "Rust lang", "vi": "Rust (tiếng Việt)" }));
    // Another topic is named Go in English.
    app.post(format!("/admin/topic-tags/{}/actions/rename-tag", rust.id))
        .json(json!({ "names": { "en": "Go" } }))
        .acting_as(&ada())
        .await
        .assert_invalid(&["names"]);

    app.post("/admin/topic-tags/reorderings")
        .json(json!({ "keys": [go.id.to_string(), rust.id.to_string()] }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert_eq!(find(go.id).await?.expect("Go stays").order_column, Some(1));
    assert_eq!(find(rust.id).await?.expect("Rust stays").order_column, Some(2));

    app.post(format!("/admin/topic-tags/{}/actions/delete", rust.id))
        .json(json!({}))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert!(find(rust.id).await?.is_none());
    assert!(meetup.taggable().tags().get().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_deleted_meetup_leaves_no_assignment_behind(_app: Application) -> laravel::Result<()> {
    let rust = topic("Rust").await?;
    let meetup = meetup("Rust Hanoi", &[&rust]).await?;
    let id = meetup.id;
    meetup.delete().await?;
    let left = db::table("taggables")
        .filter(col("taggable_type").eq("meetup"))
        .filter(col("taggable_id").eq(id))
        .count()
        .await?;
    assert_eq!(left, 0);
    Ok(())
}
