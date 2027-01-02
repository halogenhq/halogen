//! A script reads a file as an address, and sends it back in a list to keep the file. The Forge has no private file in
//! a list, so the panel, its resources and the policy are this test's. A level that the form lets nobody choose comes back
//! the same way.

use app::models::{AccessToken, Level, Meetup, Role, Speaker, User, Venue};
use halogen::ai::Scope;
use halogen::api::{Api, ApiAccess};
use halogen::form::{FileUpload, Form, Repeater, Select, TextInput};
use halogen::table::{ImageColumn, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::http::Method;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::staff;

struct RehearsalPolicy;

impl RehearsalPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, meetup: &Meetup) -> bool {
        !meetup.title.starts_with("Closed")
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        true
    }
}

struct StagePolicy;

impl StagePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _stage: &Venue) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _stage: &Venue) -> bool {
        true
    }

    pub fn delete(_user: &User, _stage: &Venue) -> bool {
        false
    }
}

#[halogen::resource(
    model = Meetup, policy = RehearsalPolicy, without_tenant_scope, without_create_page, user = User, slug = "rehearsals"
)]
impl halogen::ResourceHooks for RehearsalResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title),
            Select::new(Meetup::level)
                .enum_options()
                .disabled_options_with(|level, _| level == "masterclass"),
            FileUpload::new(Meetup::stream_url).disk("local"),
            Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                speaker.components((
                    TextInput::new(Speaker::name),
                    TextInput::new(Speaker::topic),
                    TextInput::new(Speaker::minutes),
                    FileUpload::new(Speaker::headshot).disk("local"),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title),
            ImageColumn::new(Meetup::cancellation_reason)
                .alt("Contract")
                .disk("local"),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().update()
    }
}

#[halogen::resource(
    model = Venue, policy = StagePolicy, without_tenant_scope, without_create_page, user = User, slug = "stages"
)]
impl halogen::ResourceHooks for StageResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            FileUpload::new(Venue::photos).disk("public"),
            Repeater::has_many(Venue::meetups).schema(|form: Form<Meetup>| {
                form.components((
                    TextInput::new(Meetup::title),
                    FileUpload::new(Meetup::stream_url).disk("local"),
                    Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                        speaker.components((
                            TextInput::new(Speaker::name),
                            TextInput::new(Speaker::topic),
                            TextInput::new(Speaker::minutes),
                            FileUpload::new(Speaker::headshot).disk("local"),
                        ))
                    }),
                ))
            }),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().update()
    }
}

struct Stages;

impl PanelId for Stages {
    const ID: &'static str = "stages";
}

fn with_stages() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Stages>()
                    .path("/desk")
                    .renderer::<React>()
                    .resource::<RehearsalResource>()
                    .resource::<StageResource>()
                    .access_tokens::<AccessToken>()
                    .api(Api::new()),
            );
        })
        .create()
}

async fn rehearsal(title: &str, venue: &Venue) -> laravel::Result<Meetup> {
    let kept = async |name: &str| -> laravel::Result<String> {
        let path = format!("{title}/{name}.png");
        storage::disk("local")?.put(&path, path.as_str()).await?;
        Ok(path)
    };
    let speaker = |name: &str, headshot| Speaker {
        name: name.into(),
        topic: "Shipping Rust".into(),
        minutes: 30,
        email: None,
        keynote: false,
        github: None,
        headshot: Some(headshot),
    };
    let (plan, contract) = (kept("plan").await?, kept("contract").await?);
    let speakers = vec![speaker("Lan", kept("lan").await?), speaker("Minh", kept("minh").await?)];
    create!(Meetup::factory() {
        title: title,
        venue_id: venue.id,
        stream_url: plan,
        cancellation_reason: contract,
        speakers: speakers,
    })
    .await
}

async fn held(meetup: &Meetup) -> laravel::Result<String> {
    let meetup = Meetup::find(meetup.id).await?.expect("the meetup is there");
    let plan = meetup.stream_url.clone().unwrap_or_else(|| "none".into());
    let speakers = meetup.speakers.iter();
    let photos = speakers.map(|speaker| format!("{} {}", speaker.name, speaker.headshot.as_deref().unwrap_or("none")));
    Ok(std::iter::once(plan).chain(photos).collect::<Vec<_>>().join(", "))
}

#[laravel::test(app = with_stages)]
async fn a_script_reads_a_file_as_an_address_and_sends_it_back(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let venue = create!(Venue::factory() { name: "Town Hall", photos: vec!["halls/a.png".to_owned()] }).await?;
    let (open, closed) = (rehearsal("Open", &venue).await?, rehearsal("Closed", &venue).await?);
    let (open_holds, closed_holds) = (held(&open).await?, held(&closed).await?);
    let panel = app.halogen::<User>().panel::<Stages>();
    let script = panel
        .api(&staff(Role::Editor).await?)
        .scopes([Scope::Read, Scope::Write]);
    let bytes = async |link: &Value| -> String {
        let link = link.as_str().expect("an address");
        let (host, path) = link.split_once("/desk/api").expect("an address of the API");
        assert!(host.starts_with("http"), "{link}");
        app.get(format!("/desk/api{path}")).await.assert_unauthorized();
        let file = script.request(Method::GET, path).await;
        file.assert_ok();
        file.text()
    };
    let json = |answer: &TestResponse| -> Value {
        answer.assert_ok();
        answer.json()
    };

    let rows = json(&script.request(Method::GET, "/rehearsals?per_page=50").await);
    for row in rows["data"].as_array().expect("a page") {
        if row["title"] == "Open" {
            assert_eq!(bytes(&row["cancellation_reason"]).await, "Open/contract.png");
        } else {
            assert!(
                !row["title"].as_str().unwrap().starts_with("Closed") || row["cancellation_reason"].is_null(),
                "{row}"
            );
        }
    }

    let read = script.get::<StageResource>(venue.id).await;
    let (stage, etag) = (json(&read), read.header("etag").unwrap().to_owned());
    let photo = stage["photos"][0].as_str().expect("a public address");
    assert!(photo.ends_with("/storage/halls/a.png"), "{photo}");
    let meetups = stage["meetups"].as_array().expect("the related records");
    let at = meetups.iter().position(|meetup| meetup["title"] == "Open").unwrap();
    let (shown, hidden) = (&meetups[at], &meetups[1 - at]);
    assert_eq!(bytes(&shown["stream_url"]).await, "Open/plan.png");
    assert_eq!(bytes(&shown["speakers"][1]["headshot"]).await, "Open/minh.png");
    assert!(
        hidden["stream_url"].is_null() && hidden["speakers"][0]["headshot"].is_null(),
        "{hidden}"
    );
    let path = format!("/stages/{}/files/meetups.{}.stream_url", venue.id, 1 - at);
    script.request(Method::GET, &path).await.assert_not_found();

    // The hidden record's own list can't say which speaker keeps which photo, and the rest of what was read comes back.
    let send = async |meetups: Value| {
        script
            .patch::<StageResource>(venue.id, json!({ "meetups": meetups }))
            .header("if-match", &etag)
            .await
    };
    send(stage["meetups"].clone()).await.assert_unprocessable();
    let mut without_speakers = hidden.clone();
    without_speakers.as_object_mut().unwrap().remove("speakers");
    send(json!([without_speakers, shown])).await.assert_ok();
    assert_eq!(held(&open).await?, open_holds);
    assert_eq!(held(&closed).await?, closed_holds);

    // An address stands for its file in any item of its field, and in no other.
    let own = json(&script.get::<RehearsalResource>(open.id).await);
    let (lan, minh) = (&own["speakers"][0]["headshot"], &own["speakers"][1]["headshot"]);
    let send = async |first: &Value, second: &Value| {
        let read = script.get::<RehearsalResource>(open.id).await;
        let speaker = |name: &str, headshot: &Value| json!({ "name": name, "topic": "Shipping Rust", "minutes": 30, "headshot": headshot });
        let speakers = json!({ "speakers": [speaker("Minh", first), speaker("Lan", second)] });
        script
            .patch::<RehearsalResource>(open.id, speakers)
            .header("if-match", read.header("etag").unwrap())
            .await
    };
    send(minh, lan).await.assert_ok();
    let reordered = "Open/plan.png, Minh Open/minh.png, Lan Open/lan.png";
    assert_eq!(held(&open).await?, reordered);
    let past = json!(format!("{}.0", lan.as_str().unwrap()));
    for link in [&own["stream_url"], &shown["speakers"][0]["headshot"], &past] {
        send(minh, link).await.assert_problem(422, "/speakers/1/headshot");
    }
    assert_eq!(held(&open).await?, reordered);

    let schemas = json(&script.openapi().await)["components"]["schemas"].take();
    for (of, field) in [
        ("rehearsals.row", "cancellation_reason"),
        ("rehearsals.record", "stream_url"),
    ] {
        assert_eq!(schemas[of]["properties"][field]["format"], "uri", "{of} {field}");
    }
    Ok(())
}

#[laravel::test(app = with_stages)]
async fn a_script_keeps_the_level_that_nobody_may_choose(app: Application) -> laravel::Result<()> {
    let masterclass = create!(Meetup::factory() { title: "Internals", level: Level::Masterclass }).await?;
    let open = create!(Meetup::factory() { title: "Social", level: Level::Open }).await?;
    let panel = app.halogen::<User>().panel::<Stages>();
    let script = panel
        .api(&staff(Role::Editor).await?)
        .scopes([Scope::Read, Scope::Write]);
    let save = async |meetup: &Meetup| {
        script
            .patch::<RehearsalResource>(meetup.id, json!({ "title": "Moved", "level": "masterclass" }))
            .header("if-match", "*")
            .await
    };
    save(&masterclass).await.assert_ok();
    save(&open).await.assert_problem(422, "/level");
    let saved = Meetup::find(masterclass.id).await?.expect("the meetup is there");
    assert_eq!((saved.title.as_str(), saved.level), ("Moved", Level::Masterclass));
    Ok(())
}
