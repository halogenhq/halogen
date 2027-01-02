//! The Tags plugin conforms to the panel's plugin contract, and in an application of its own a meetup's topics are
//! Spatie's tags of the type `topic`: a field writes that type alone and creates a tag for a user whom it lets, a
//! filter keeps the meetups with any or all of the chosen topics, the Topics page finds, renames, orders and deletes
//! them for whom it lets, each publication keeps its own topics and shares the languages, and a deleted meetup leaves
//! no assignment behind. An application that keeps its tags in a model of its own gets the same page over it. The tests
//! run on SQLite, or on the database that `DATABASE_URL` names.

use halogen::entries::Infolist;
use halogen::form::{Form, TextInput};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{FixtureNotification, ImportMapping, ImportOutcome, assert_plugin_conforms, plugin_app};
use halogen::{Cluster, HasTenants, Panel, PanelUser, Tenant, any_user};
use halogen_react::React;
use halogen_tags::{CheckUser, Tags, TagsModel, TagsPage, TagsPlugin, TagsUser};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, Builder, Json, col};
use laravel::hash::PasswordHash;
use laravel::lang;
use laravel::model::{Changes, Column, Draft, Hooks, model};
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use spatie_tags::spatie_translatable::{self, HasTranslations};
use spatie_tags::{HasTags, Tag, TagModel};

laravel::db::migrations!(fn tables = "tests/migrations");

#[model(morph = "meetup")]
pub struct Meetup {
    pub id: i64,
    pub title: String,
}

impl HasTags for Meetup {
    type Tag = spatie_tags::Tag;
}

/// The application's own tag model, in its `labels` table, as Spatie's custom tag models are.
#[model(table = "labels", hooks)]
pub struct Label {
    pub id: i64,
    pub name: Json<Value>,
    pub slug: Json<Value>,
    pub r#type: Option<String>,
    pub order_column: Option<i32>,
}

impl TagModel for Label {
    const NAME: Column<Self, Json<Value>> = Self::name;
    const SLUG: Column<Self, Json<Value>> = Self::slug;
    const TYPE: Column<Self, Option<String>> = Self::r#type;
    const ORDER: Column<Self, Option<i32>> = Self::order_column;

    fn query() -> Builder<Self> {
        Self::query()
    }
}

impl TagsModel for Label {
    fn delete(self) -> impl Future<Output = laravel::Result<()>> + Send {
        Label::delete(self)
    }
}

impl Hooks for Label {
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        spatie_tags::model::creating(draft).await
    }

    async fn updating(&mut self, changes: &Changes<Self>) -> laravel::Result<()> {
        spatie_tags::model::updating(self, changes).await
    }
}

impl HasTranslations for Label {
    const TRANSLATABLE: &'static [&'static str] = &["name", "slug"];

    fn translation_attribute(&self, column: &str) -> Option<&Value> {
        match column {
            "name" => Some(&self.name.0),
            "slug" => Some(&self.slug.0),
            _ => None,
        }
    }

    fn translation_attribute_mut(&mut self, column: &str) -> spatie_translatable::Result<&mut Value> {
        match column {
            "name" => Ok(&mut self.name.0),
            "slug" => Ok(&mut self.slug.0),
            _ => Err(spatie_translatable::Error::UnknownColumn(column.into())),
        }
    }
}

/// An organizer of the meetups: Ada names new topics and keeps the topics' list, and Bao chooses among the topics that
/// exist.
#[derive(Clone, Debug, Deserialize, Serialize)]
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

/// A publication of the meetups, whose organizers keep its topics apart from another's.
#[model(route_key = "slug")]
pub struct Publication {
    pub id: i64,
    pub slug: String,
    pub name: String,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Publication> for Organizer {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Publication::query().get().await
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(true)
    }
}

struct Community;

impl Cluster for Community {
    const SLUG: &'static str = "community";

    fn title() -> halogen::i18n::Label {
        "Community".into()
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
    Tags::of_type("topic")
}

fn languages() -> Tags<Meetup> {
    Tags::of_type("language")
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope)]
impl<U: PanelUser> halogen::ResourceHooks for MeetupResource<U> {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            topics().input("topics").new_tags_for(MeetupPolicy::create_topics),
            languages().input("languages").new_tags_for(MeetupPolicy::create_topics),
        ))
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

#[halogen::resource(model = Meetup, policy = MeetupPolicy, user = Organizer, slug = "meetups", without_tenant_scope)]
impl halogen::ResourceHooks for ImportedMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            topics().input("topics").new_tags_for(MeetupPolicy::create_topics),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn import(action: ImportAction<Meetup>) -> ImportAction<Meetup> {
        action.columns([ImportColumn::new(Meetup::title), ImportColumn::related_value("topics")])
    }
}

fn plugin() -> TagsPlugin {
    TagsPlugin::default()
        .page(
            TagsPage::of_type("topic")
                .plural_model_label("topics")
                .navigation_label("Topics"),
        )
        .owner::<Meetup>()
}

fn create() -> Application {
    application(
        Panel::new(any_user::<Organizer>)
            .renderer::<React>()
            .plugin_with(plugin())
            .resource::<MeetupResource<Organizer>>(),
    )
}

fn create_with_import() -> Application {
    application(
        Panel::new(any_user::<Organizer>)
            .renderer::<React>()
            .database_notifications::<FixtureNotification>()
            .plugin_with(plugin())
            .resource::<ImportedMeetupResource>(),
    )
}

/// The topics' page over the application's own tag model.
fn with_labels() -> Application {
    application(
        Panel::new(any_user::<Organizer>).renderer::<React>().plugin_with(
            TagsPlugin::default()
                .tag_model::<Label>()
                .page(TagsPage::of_type("topic").slug("labels")),
        ),
    )
}

/// Each publication's organizers under `/admin/{publication}`, who share the meetups' languages.
fn create_with_tenants() -> Application {
    application(
        Panel::new(any_user::<Organizer>)
            .renderer::<React>()
            .tenant::<Publication>()
            .plugin_with(plugin().shared_type("language"))
            .resource::<MeetupResource<Organizer>>(),
    )
}

fn application(panel: Panel<Organizer>) -> Application {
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
    assert_plugin_conforms::<Organizer, React>(
        TagsPlugin::default()
            .page(
                TagsPage::of_type("topic")
                    .navigation_group("Community")
                    .navigation_sort(2),
            )
            .page(TagsPage::untyped().cluster::<Community>().slug("labels"))
            .shared_untyped(),
    );
    assert_plugin_conforms::<CheckUser, React>(TagsPlugin::default());
}

#[laravel::test(app = create)]
async fn a_field_writes_its_own_type_and_creates_a_tag_for_whom_it_lets(app: Application) -> laravel::Result<()> {
    spatie_tags::Tags::new("en")?
        .create(json!({ "en": "admin" }), Some("role"))
        .await?;
    app.post("/admin/meetups")
        .json(json!({ "title": "Rust Hanoi", "topics": [" Rust "] }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    let meetup = Meetup::query().first_or_fail().await?;
    let attached = meetup.taggable().tags_with_type(Some("topic")).get().await?;
    assert_eq!(attached.len(), 1);
    assert_eq!(attached[0].name.0["en"], "Rust");

    app.get(format!("/admin/meetups/{}/edit", meetup.id))
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.topics", json!(["Rust"]));
    // Bao chooses among the topics that exist, and no field attaches a tag of another type.
    for topics in [json!(["Rust", "Go"]), json!(["Rust", "admin"])] {
        app.patch(format!("/admin/meetups/{}", meetup.id))
            .header("if-match", "*")
            .json(json!({ "title": "Rust Hanoi", "topics": topics }))
            .acting_as(&bao())
            .await
            .assert_invalid(&["topics.1"]);
    }
    assert!(meetup.taggable().tags_with_type(Some("role")).get().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_tag_without_a_name_in_the_users_language_stays_the_one_that_the_meetup_carries(
    app: Application,
) -> laravel::Result<()> {
    let community = spatie_tags::Tags::new("vi")?
        .create(json!({ "vi": "Cộng đồng" }), Some("topic"))
        .await?;
    let rust = topic("Rust").await?;
    let meetup = meetup("Rust Hanoi", &[&community]).await?;
    app.patch(format!("/admin/meetups/{}", meetup.id))
        .header("if-match", "*")
        .json(json!({ "title": "Rust Hanoi", "topics": ["Rust", "Cộng đồng"] }))
        .acting_as(&bao())
        .await
        .assert_redirect();
    let mut attached: Vec<i64> = meetup.taggable().tags().get().await?.iter().map(|tag| tag.id).collect();
    attached.sort_unstable();
    assert_eq!(attached, [community.id, rust.id]);
    assert_eq!(Tag::query().count().await?, 2);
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
        .assert_exact_json(json!([{ "value": "Rust", "label": "Rust" }]));
    app.get("/admin/meetups/fields/topics/options?values[]=Rust&values[]=Rusty%20admin")
        .acting_as(&bao())
        .await
        .assert_exact_json(json!([{ "value": "Rust", "label": "Rust" }]));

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
        .equals("resource.pluralModelLabel", "topics")
        .equals("resource.navigationLabel", "Topics")
        .assert_count_table_records(2)
        .equals("records.data.0.id", rust.id)
        .equals("records.data.1.id", go.id);
    app.get("/admin/topic-tags?search=ru")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([rust.id]);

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

#[laravel::test(app = with_labels)]
async fn the_page_lists_renames_orders_and_deletes_the_applications_own_tags(app: Application) -> laravel::Result<()> {
    let labels = spatie_tags::Tags::for_model::<Label>("en")?;
    let rust = labels.create(json!({ "en": "Rust" }), Some("topic")).await?;
    let go = labels.create(json!({ "en": "Go" }), Some("topic")).await?;
    labels.create(json!({ "en": "Vietnamese" }), Some("language")).await?;
    let find = async |id: i64| Label::query().filter(Label::id.eq(id)).first().await;

    app.get("/admin/labels")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(2)
        .equals("records.data.0.id", rust.id)
        .equals("records.data.1.id", go.id);

    app.post(format!("/admin/labels/{}/actions/rename-tag", rust.id))
        .json(json!({ "names": { "en": "Rust lang" } }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert_eq!(
        find(rust.id).await?.expect("the label stays").name.0,
        json!({ "en": "Rust lang" })
    );

    app.post("/admin/labels/reorderings")
        .json(json!({ "keys": [go.id.to_string(), rust.id.to_string()] }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert_eq!(find(go.id).await?.expect("Go stays").order_column, Some(1));
    assert_eq!(find(rust.id).await?.expect("Rust stays").order_column, Some(2));

    app.post(format!("/admin/labels/{}/actions/delete", rust.id))
        .json(json!({}))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert!(find(rust.id).await?.is_none());
    assert_eq!(Tag::query().count().await?, 0);
    app.get("/admin/labels").acting_as(&bao()).await.assert_status(403);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_topics_page_adds_a_tag_of_its_type(app: Application) -> laravel::Result<()> {
    spatie_tags::Tags::new("en")?
        .create(json!({ "en": "Rust" }), Some("role"))
        .await?;
    let add = async |user: Organizer, name: &str| {
        app.post("/admin/topic-tags")
            .json(json!({ "tag_name": name }))
            .acting_as(&user)
            .await
    };
    add(ada(), " Rust ").await.assert_redirect();
    let added = Tag::query()
        .filter(Tag::r#type.eq(Some("topic".to_owned())))
        .get()
        .await?;
    assert_eq!(added.len(), 1);
    assert_eq!(added[0].name.0, json!({ "en": "Rust" }));
    assert_eq!(added[0].slug.0, json!({ "en": "rust" }));
    add(ada(), "Rust").await.assert_invalid(&["tag_name"]);
    add(ada(), "").await.assert_invalid(&["tag_name"]);
    add(bao(), "Go").await.assert_redirect();
    assert_eq!(
        Tag::query().count().await?,
        2,
        "a user who can't manage the tags adds none"
    );
    Ok(())
}

fn with_two_pages() -> Application {
    application(
        Panel::new(any_user::<Organizer>).renderer::<React>().plugin_with(
            TagsPlugin::default()
                .page(TagsPage::of_type("topic").slug("labels"))
                .page(TagsPage::untyped().cluster::<Community>().slug("labels")),
        ),
    )
}

#[laravel::test(app = with_two_pages)]
async fn a_page_in_a_cluster_adds_a_tag_of_its_own_type(app: Application) -> laravel::Result<()> {
    for path in ["/admin/labels", "/admin/community/labels"] {
        app.post(path)
            .json(json!({ "tag_name": "Rust" }))
            .acting_as(&ada())
            .await
            .assert_redirect();
    }
    let types: Vec<_> = Tag::query()
        .order_by(Tag::id)
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.r#type)
        .collect();
    assert_eq!(types, [Some("topic".to_owned()), None]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_topics_page_is_for_whom_tags_user_lets(app: Application) -> laravel::Result<()> {
    let rust = topic("Rust").await?;
    app.get("/admin/topic-tags").acting_as(&bao()).await.assert_status(403);
    app.post(format!("/admin/topic-tags/{}/actions/rename-tag", rust.id))
        .json(json!({ "names": { "en": "Rust lang" } }))
        .acting_as(&bao())
        .await
        .assert_status(403);
    let kept = Tag::query().filter(Tag::id.eq(rust.id)).first_or_fail().await?;
    assert_eq!(kept.name.0, json!({ "en": "Rust" }));
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn each_publication_keeps_its_own_topics_and_shares_the_languages(app: Application) -> laravel::Result<()> {
    let forge = Publication::create().slug("forge").name("The Forge").await?;
    Publication::create().slug("anvil").name("The Anvil").await?;
    app.post("/admin/forge/meetups")
        .json(json!({
            "title": "Rust Hanoi",
            "topics": ["Rust"],
            "languages": ["Vietnamese"],
        }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    let stored = format!("topic:Publication:{}", forge.id);
    let rust = Tag::query()
        .filter(Tag::r#type.eq(Some(stored)))
        .first_or_fail()
        .await?;

    app.get("/admin/forge/topic-tags")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([rust.id]);
    app.get("/admin/anvil/topic-tags")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .assert_count_table_records(0);
    app.get("/admin/anvil/meetups/fields/topics/options?search=Rust")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_exact_json(json!([]));
    app.get("/admin/anvil/meetups/fields/languages/options?search=Viet")
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_exact_json(json!([{ "value": "Vietnamese", "label": "Vietnamese" }]));
    Ok(())
}

#[laravel::test(app = create_with_import)]
async fn an_import_reads_the_names_of_a_cell(app: Application) -> laravel::Result<()> {
    topic("Rust").await?;
    let panel = app.halogen::<Organizer>();
    let row = || [("Title", "Rust Hanoi"), ("Topics", r#"rust, Go,, Go, "Tea, coffee""#)];

    // Bao names no new topic.
    let refused = panel
        .import_row::<ImportedMeetupResource>(&bao(), row(), ImportMapping::new())
        .await?;
    assert!(matches!(refused, ImportOutcome::Failed(_)), "{refused:?}");
    assert_eq!(Meetup::query().count().await?, 0);

    let imported = panel
        .import_row::<ImportedMeetupResource>(&ada(), row(), ImportMapping::new())
        .await?;
    assert_eq!(imported, ImportOutcome::Imported);
    let meetup = Meetup::query().first_or_fail().await?;
    app.get(format!("/admin/meetups/{}/edit", meetup.id))
        .acting_as(&bao())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.topics", json!(["Rust", "Go", "Tea, coffee"]));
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

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("tags"), "thẻ");
        Ok(())
    })
    .await
}
