//! What `visible_for` and `visible_with` hide of a meetup, on each way that its record leaves the server: the View page,
//! a row's expansion, an action's modal, the HTTP API and the MCP server. The Forge hides nothing of its meetups, so the
//! resources are these tests'.

use std::borrow::Cow;
use std::collections::BTreeMap;

use app::models::{Meetup, MeetupKind, MeetupPolicy, PostPolicy, Role, Speaker, User, Venue};
use halogen::action::Actions;
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::api::ApiAccess;
use halogen::entries::{Infolist, RepeatableEntry, TableColumn, TextEntry};
use halogen::form::{Form, Group, Repeater, Section, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Action, ActionDefinition, ActionResult, Lens, Panel, PanelColumn};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use schemars::{JsonSchema, Schema, SchemaGenerator, json_schema};
use serde::Serialize;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

/// A speaker's email is the admins' alone, and their GitHub account shows for a keynote.
fn speakers() -> RepeatableEntry<Meetup, Speaker> {
    RepeatableEntry::new(Meetup::speakers)
        .schema((
            TextEntry::new(Speaker::name),
            TextEntry::new(Speaker::email).visible_for(PostPolicy::view_fee),
            TextEntry::new(Speaker::github).visible_with(|speaker: &Speaker| speaker.keynote),
        ))
        .table(["Name", "Email", "GitHub"].map(TableColumn::new))
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "line-ups")]
impl halogen::ResourceHooks for LineUpResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::title),))
            .expand(Infolist::new().components((speakers(),)))
    }

    fn lenses() -> Vec<Lens<Meetup>> {
        vec![
            Lens::new("priced")
                .table(|table| table.columns((TextColumn::new(Meetup::title), TextColumn::new(Meetup::price))))
                .visible_for(PostPolicy::view_fee),
        ]
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((TextEntry::new(Meetup::title), speakers()))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Announce>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

#[derive(Action)]
struct Announce;

impl Action for Announce {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.content(Infolist::new().components((speakers(),)))
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        Ok(ActionResult::success("Announced."))
    }
}

/// The admins alone see the price, the seats, the capacity, the keywords and a speaker's email and GitHub account, each
/// hidden in another part of the panel. The form shows the capacity to everyone who opens it.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "evenings")]
impl halogen::ResourceHooks for EveningResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            TextInput::new(Meetup::capacity),
            Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                speaker.components((
                    TextInput::new(Speaker::name).required(),
                    TextInput::new(Speaker::topic).required(),
                    TextInput::new(Speaker::minutes).required(),
                    TextInput::new(Speaker::email).visible_for(PostPolicy::view_fee),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((
                TextColumn::new(Meetup::title),
                TextColumn::new(Meetup::price).visible_for(PostPolicy::view_fee),
            ))
            .expand(Infolist::new().components((
                TextEntry::new(Meetup::title),
                TextEntry::new(Meetup::reserved_seats).visible_for(PostPolicy::view_fee),
            )))
    }

    fn lenses() -> Vec<Lens<Meetup>> {
        vec![Lens::new("by-keyword").table(|table| {
            table.columns((
                TextColumn::new(Meetup::title),
                TextColumn::new(Meetup::keywords).visible_for(PostPolicy::view_fee),
            ))
        })]
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((
            TextEntry::new(Meetup::title),
            TextEntry::new(Meetup::capacity).visible_for(PostPolicy::view_fee),
            RepeatableEntry::new(Meetup::speakers).schema((
                TextEntry::new(Speaker::name),
                TextEntry::new(Speaker::github).visible_for(PostPolicy::view_fee),
            )),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Evening>()
    }
}

#[derive(Serialize)]
struct Evening {
    id: i64,
    title: String,
    price: Option<i64>,
    capacity: Option<i32>,
    reserved_seats: i32,
    keywords: Option<String>,
    speakers: Vec<Speaker>,
}

impl From<&Meetup> for Evening {
    fn from(meetup: &Meetup) -> Self {
        Self {
            id: meetup.id,
            title: meetup.title.clone(),
            price: meetup.price,
            capacity: meetup.capacity,
            reserved_seats: meetup.reserved_seats,
            keywords: meetup.keywords.clone(),
            speakers: meetup.speakers.to_vec(),
        }
    }
}

impl JsonSchema for Evening {
    fn schema_name() -> Cow<'static, str> {
        "Evening".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "object" })
    }
}

/// Its record has no View page entries, so a program reads the form's fields, and an agent reads no reserved seats. The
/// list shows the kind to the admins alone.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "bookings")]
impl halogen::ResourceHooks for BookingResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            TextInput::new(Meetup::price).visible_for(PostPolicy::view_fee),
            Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                speaker.components((
                    TextInput::new(Speaker::name).required(),
                    TextInput::new(Speaker::topic).required(),
                    TextInput::new(Speaker::minutes).required(),
                    TextInput::new(Speaker::email).visible_for(PostPolicy::view_fee),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title),
            TextColumn::new(Meetup::kind)
                .enum_labels()
                .visible_for(PostPolicy::view_fee),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().without_fields([Meetup::reserved_seats])
    }
}

/// The View page masks the price and the speakers' emails for everyone, and no part of the panel shows either itself.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "teasers")]
impl halogen::ResourceHooks for TeaserResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((
            TextEntry::new(Meetup::title),
            TextEntry::computed("price", |_: &Meetup| "Soon"),
            RepeatableEntry::new(Meetup::speakers).schema((
                TextEntry::new(Speaker::name),
                TextEntry::computed("email", |_: &Speaker| "On request"),
            )),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().without_fields([Meetup::reserved_seats])
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

/// Its meetups are titled with the seats that the hosts hold back, which no agent reads.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "door-lists")]
impl halogen::ResourceHooks for DoorListResource {
    fn record_title(meetup: &Meetup) -> String {
        format!("{} with {} held seats", meetup.title, meetup.reserved_seats)
    }

    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().update().without_fields([Meetup::reserved_seats])
    }
}

/// Its form edits the meetup's venue, whose phone number the admins alone see.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "gatherings")]
impl halogen::ResourceHooks for GatheringResource {
    fn query(query: Builder<Meetup>, _user: Option<&User>, _: &()) -> Builder<Meetup> {
        query.with(Meetup::venue)
    }

    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            Group::belongs_to(Meetup::venue).schema(|venue: Form<Venue>| {
                venue.components((
                    TextInput::new(Venue::name).required(),
                    TextInput::new(Venue::address).required(),
                    TextInput::new(Venue::city).required(),
                    TextInput::new(Venue::country_code).required(),
                    TextInput::new(Venue::capacity).required(),
                    TextInput::new(Venue::phone).visible_for(PostPolicy::view_fee),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Gathering>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

#[derive(Serialize)]
struct Gathering {
    id: i64,
    title: String,
    venue: Option<Venue>,
}

impl From<&Meetup> for Gathering {
    fn from(meetup: &Meetup) -> Self {
        Self {
            id: meetup.id,
            title: meetup.title.clone(),
            venue: meetup.venue.as_ref().cloned(),
        }
    }
}

impl JsonSchema for Gathering {
    fn schema_name() -> Cow<'static, str> {
        "Gathering".into()
    }

    fn json_schema(_: &mut SchemaGenerator) -> Schema {
        json_schema!({ "type": "object" })
    }
}

/// The View page shows the capacity of a meetup with a price, the reserved seats of one with a venue, which it names, and
/// what a keynote is about, and masks the speakers' emails.
#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "open-houses")]
impl halogen::ResourceHooks for OpenHouseResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),)).expand(
            Infolist::new()
                .components((TextEntry::new(Meetup::keywords).visible_with(|meetup: &Meetup| meetup.price.is_some()),)),
        )
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((
            TextEntry::new(Meetup::title),
            TextEntry::relationship(Meetup::venue, Venue::name),
            TextEntry::new(Meetup::reserved_seats).visible_with(|meetup: &Meetup| meetup.venue.is_some()),
            Section::new("Seats")
                .visible_with(|meetup: &Meetup| meetup.price.is_some())
                .schema((TextEntry::new(Meetup::capacity),)),
            RepeatableEntry::new(Meetup::speakers).schema((
                TextEntry::new(Speaker::name),
                TextEntry::new(Speaker::topic).visible_with(|speaker: &Speaker| speaker.keynote),
                TextEntry::computed("email", |_: &Speaker| "On request"),
            )),
        ))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().representation::<Evening>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().without_fields([Meetup::stream_key])
    }
}

fn serving(panel: Panel<User>) -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = app::providers();
            providers.add(panel);
            providers.add(app::write::panel());
        })
        .create()
}

fn with_line_ups() -> Application {
    serving(app::admin::panel().resource::<LineUpResource>())
}

fn with_evenings() -> Application {
    serving(app::admin::panel().resource::<EveningResource>())
}

/// With a plugin's column on the resource.
fn with_extended_evenings() -> Application {
    serving(app::admin::panel().resource::<EveningResource>().resources_with(
        |resource, additions| match resource.slug() {
            "evenings" => additions.add_column(PanelColumn::new("attendees", attendees).label("Attendees")),
            _ => additions,
        },
    ))
}

async fn attendees(_slug: &str, keys: &[String], _user: Option<&User>) -> laravel::Result<BTreeMap<String, Value>> {
    Ok(keys.iter().map(|key| (key.clone(), json!(40))).collect())
}

fn with_bookings() -> Application {
    serving(app::admin::panel().resource::<BookingResource>())
}

fn with_open_houses() -> Application {
    serving(app::admin::panel().resource::<OpenHouseResource>())
}

fn with_teasers() -> Application {
    serving(app::admin::panel().resource::<TeaserResource>())
}

fn with_door_lists() -> Application {
    serving(app::admin::panel().resource::<DoorListResource>())
}

fn with_gatherings() -> Application {
    serving(app::admin::panel().resource::<GatheringResource>())
}

/// Lan Phan gives the keynote, and Marco Rossi a talk.
async fn line_up() -> laravel::Result<Meetup> {
    let speaker = |name: &str, email: &str, github: &str, keynote: bool| Speaker {
        name: name.to_owned(),
        topic: "Rust in production".to_owned(),
        minutes: 30,
        email: Some(email.to_owned()),
        keynote,
        github: Some(github.to_owned()),
        headshot: None,
    };
    let mut meetup = meetup("Rust Hanoi").await?;
    meetup
        .update()
        .price(Some(150_000))
        .capacity(Some(80))
        .reserved_seats(8)
        .keywords(Some("rust, hanoi".to_owned()))
        .speakers(vec![
            speaker("Lan Phan", "lan.phan@example.net", "lanphan", true),
            speaker("Marco Rossi", "marco.rossi@example.net", "marcorossi", false),
        ])
        .await?;
    Ok(meetup)
}

/// What a program, or a page, reads of each speaker in the states of the `speakers` entry.
fn values(speakers: &Value) -> Value {
    speakers
        .as_array()
        .into_iter()
        .flatten()
        .map(|speaker| speaker["values"].clone())
        .collect()
}

/// What each role sees of the speakers.
fn seen() -> [(Role, Value, Value); 2] {
    [
        (
            Role::Admin,
            json!(["Name", "Email", "GitHub"]),
            json!([
                { "name": "Lan Phan", "email": "lan.phan@example.net", "github": "lanphan" },
                { "name": "Marco Rossi", "email": "marco.rossi@example.net" },
            ]),
        ),
        (
            Role::Editor,
            json!(["Name", "GitHub"]),
            json!([{ "name": "Lan Phan", "github": "lanphan" }, { "name": "Marco Rossi" }]),
        ),
    ]
}

fn headers(entry: &Value) -> Value {
    entry["table"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|column| column["label"].clone())
        .collect()
}

#[laravel::test(app = with_line_ups)]
async fn the_panel_keeps_a_speakers_email_from_an_editor_on_each_of_its_pages(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let meetup = line_up().await?;
    for (role, columns, expected) in seen() {
        let reader = staff(role).await?;
        let view = app
            .halogen()
            .tenant(&forge)
            .show::<LineUpResource>(meetup.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let props = serde_json::to_value(&view.page().props)?;
        assert_eq!(values(&props["record"]["speakers"]), expected, "{role:?}'s View page");
        let components = props["resource"]["infolist"]["components"].as_array();
        let entry = components
            .into_iter()
            .flatten()
            .find(|component| component["name"] == "speakers")
            .expect("the speakers' entry");
        assert_eq!(headers(entry), columns, "{role:?}'s View page");

        let list = app
            .halogen()
            .tenant(&forge)
            .index::<LineUpResource>()
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let props = serde_json::to_value(&list.page().props)?;
        let entry = &props["resource"]["table"]["expansion"]["components"][0];
        assert_eq!(headers(entry), columns, "{role:?}'s rows");
        let expanded = app
            .get(format!("/admin/forge/line-ups/{}/expansion", meetup.id))
            .acting_as_past_challenge(&reader)
            .await;
        expanded.assert_ok();
        assert_eq!(
            values(&expanded.json()["values"]["speakers"]),
            expected,
            "{role:?}'s expanded row"
        );

        let modal = app
            .halogen()
            .tenant(&forge)
            .action_modal::<LineUpResource, Announce>(meetup.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_action_modal();
        let content = modal.content.expect("the modal's content");
        assert_eq!(values(&content.values["speakers"]), expected, "{role:?}'s modal");
    }
    Ok(())
}

#[laravel::test(app = with_line_ups)]
async fn a_lens_opens_only_for_the_users_whom_it_is_for(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    line_up().await?;
    for (role, page, api, labels) in [
        (Role::Admin, 200, 200, vec!["Line Ups", "Priced"]),
        (Role::Editor, 403, 422, vec![]),
    ] {
        let reader = staff(role).await?;
        let list = app
            .halogen()
            .tenant(&forge)
            .index::<LineUpResource>()
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let props = serde_json::to_value(&list.page().props)?;
        let items = props["subNavigation"].as_array();
        let shown: Vec<&Value> = items.into_iter().flatten().map(|item| &item["label"]).collect();
        assert_eq!(shown, labels, "{role:?}'s sub-navigation");

        app.get("/admin/forge/line-ups/lenses/priced")
            .acting_as_past_challenge(&reader)
            .await
            .assert_status(page);
        app.halogen()
            .tenant(&forge)
            .api(&reader)
            .request(Method::GET, "/line-ups?lens=priced")
            .await
            .assert_status(api);
    }
    Ok(())
}

#[laravel::test(app = with_line_ups)]
async fn a_program_reads_no_speakers_email_that_its_users_view_page_hides(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let meetup = line_up().await?;
    for (role, _, expected) in seen() {
        let reader = staff(role).await?;
        let read = app
            .halogen()
            .tenant(&forge)
            .api(&reader)
            .get::<LineUpResource>(meetup.id)
            .await;
        read.assert_ok();
        assert_eq!(values(&read.json()["speakers"]), expected, "{role:?} over HTTP");

        let read = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::GetRecord, json!({ "resource": "line-ups", "key": meetup.id }))
            .await;
        read.assert_ok();
        assert_eq!(
            values(&read.structured()["attributes"]["speakers"]),
            expected,
            "{role:?} over MCP"
        );
    }
    Ok(())
}

#[laravel::test(app = with_evenings)]
async fn a_representation_leaves_out_what_each_part_of_the_panel_hides_from_its_user(
    app: Application,
) -> laravel::Result<()> {
    evenings_hold_what_each_role_sees(&app).await
}

#[laravel::test(app = with_extended_evenings)]
async fn a_representation_of_a_resource_that_a_plugin_extends_leaves_out_as_much(
    app: Application,
) -> laravel::Result<()> {
    evenings_hold_what_each_role_sees(&app).await
}

async fn evenings_hold_what_each_role_sees(app: &Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let evening = line_up().await?;
    let private = ["price", "capacity", "reserved_seats", "keywords"];
    for (role, expected) in [
        (
            Role::Admin,
            vec![
                "price",
                "capacity",
                "reserved_seats",
                "keywords",
                "speakers.email",
                "speakers.github",
            ],
        ),
        (Role::Editor, vec![]),
    ] {
        let reader = staff(role).await?;
        let api = app.halogen().tenant(&forge).api(&reader);
        let read = api.get::<EveningResource>(evening.id).await;
        read.assert_ok();
        let mut places = vec![("the record", read.json())];
        for (place, path) in [("the list", "/evenings"), ("the lens", "/evenings?lens=by-keyword")] {
            let listed = api.request(Method::GET, path).await;
            listed.assert_ok();
            let page: Value = listed.json();
            let evenings = page["data"].as_array().expect("the page's evenings");
            let listed = evenings.iter().find(|listed| listed["id"] == evening.id);
            places.push((place, listed.expect("the evening is on the page").clone()));
        }

        for (place, shown) in &places {
            let speaker = &shown["speakers"][0];
            assert_eq!(
                (&shown["title"], &speaker["name"]),
                (&json!("Rust Hanoi"), &json!("Lan Phan")),
                "{place}"
            );
            let email = speaker.get("email").map(|_| "speakers.email");
            let github = speaker.get("github").map(|_| "speakers.github");
            let shown: Vec<&str> = private
                .into_iter()
                .filter(|field| shown.get(field).is_some())
                .chain(email)
                .chain(github)
                .collect();
            assert_eq!(shown, expected, "what {role:?} reads of {place}");
        }
    }
    Ok(())
}

#[laravel::test(app = with_bookings)]
async fn a_program_reads_no_field_that_the_form_hides_from_its_user(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let booking = line_up().await?;
    for (role, is_shown) in [(Role::Admin, true), (Role::Editor, false)] {
        let reader = staff(role).await?;
        let over_http = app
            .halogen()
            .tenant(&forge)
            .api(&reader)
            .get::<BookingResource>(booking.id)
            .await;
        over_http.assert_ok();
        let over_mcp = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::GetRecord, json!({ "resource": "bookings", "key": booking.id }))
            .await;
        over_mcp.assert_ok();

        // The AI access keeps a field out, so its records are read again, from the model.
        for (client, record) in [
            ("a script", &over_http.json()),
            ("an agent", &over_mcp.structured()["attributes"]),
        ] {
            let speaker = &record["speakers"][0];
            assert_eq!(speaker["name"], "Lan Phan", "{client} reads {record}");
            assert_eq!(
                (record.get("price").is_some(), speaker.get("email").is_some()),
                (is_shown, is_shown),
                "{role:?}'s rights, with which {client} reads {record}"
            );
        }
    }
    Ok(())
}

#[laravel::test(app = with_bookings)]
async fn a_column_for_some_users_alone_is_described_and_labelled_as_any_other(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let mut booking = line_up().await?;
    booking.update().kind(MeetupKind::Workshop).await?;
    for (role, kind) in [
        (Role::Admin, json!({ "value": "workshop", "label": "Workshop" })),
        (Role::Editor, Value::Null),
    ] {
        let reader = staff(role).await?;
        // One document describes the resource to every script.
        let described = app.halogen().tenant(&forge).api(&reader).openapi().await;
        described.assert_ok();
        let row = &described.json()["components"]["schemas"]["bookings.row"]["properties"];
        assert!(row["title"].is_object() && row["kind"].is_object(), "{row}");

        let listed = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::ListRecords, json!({ "resource": "bookings" }))
            .await;
        listed.assert_ok();
        let (records, key) = (&listed.structured()["records"], booking.id.to_string());
        let record = records
            .as_array()
            .into_iter()
            .flatten()
            .find(|record| record["key"] == key);
        let record = record.expect("the booking is on the page");
        assert_eq!(record["attributes"]["kind"], kind, "{role:?} reads {record}");
    }
    Ok(())
}

#[laravel::test(app = with_teasers)]
async fn a_program_reads_no_column_that_an_entry_masks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let teaser = line_up().await?;
    for role in [Role::Admin, Role::Editor] {
        let reader = staff(role).await?;
        // The HTTP API's access keeps a field out, so its record is read again, from the model.
        let over_http = app
            .halogen()
            .tenant(&forge)
            .api(&reader)
            .get::<TeaserResource>(teaser.id)
            .await;
        over_http.assert_ok();
        let over_mcp = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::GetRecord, json!({ "resource": "teasers", "key": teaser.id }))
            .await;
        over_mcp.assert_ok();
        for record in [over_http.json(), over_mcp.structured()["attributes"].clone()] {
            let sent = record.to_string();
            assert!(sent.contains("Lan Phan"), "{role:?} reads {sent}");
            assert!(
                !sent.contains("lan.phan@example.net") && !sent.contains("150000"),
                "{role:?} reads {sent}"
            );
        }
    }
    Ok(())
}

#[laravel::test(app = with_door_lists)]
async fn an_agent_s_save_tells_no_title_that_comes_from_a_field_it_doesn_t_read(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let meetup = line_up().await?;
    let admin = staff(Role::Admin).await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&admin)
        .scopes([Scope::Read, Scope::Write]);
    let read = mcp
        .tool(Tool::GetRecord, json!({ "resource": "door-lists", "key": meetup.id }))
        .await;
    read.assert_ok();
    let saved = mcp
        .tool(
            Tool::UpdateRecord,
            json!({
                "resource": "door-lists",
                "key": meetup.id,
                "version": read.structured()["version"],
                "values": { "title": "Rust Saigon" },
            }),
        )
        .await;
    saved.assert_ok();
    for answer in [read.structured(), saved.structured()] {
        let told = answer.to_string();
        assert!(!told.contains("held seats"), "the agent reads {told}");
    }
    Ok(())
}

#[laravel::test(app = with_gatherings)]
async fn every_way_out_hides_a_field_of_the_related_record_that_a_layout_edits(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let venue = Venue::factory().create().await?;
    let mut gathering = line_up().await?;
    gathering.update().venue_id(Some(venue.id)).await?;
    let opened = app
        .halogen()
        .tenant(&forge)
        .edit::<GatheringResource>(gathering.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .resource::<GatheringResource>();
    let phone = "+84 24 3936 0000";
    let moved = FormData::new()
        .set(Venue::id, venue.id)
        .set(Venue::name, "The Old Barn")
        .set(Venue::address, &venue.address)
        .set(Venue::city, &venue.city)
        .set(Venue::country_code, &venue.country_code)
        .set(Venue::capacity, venue.capacity)
        .set(Venue::phone, Some(phone.to_owned()));
    app.halogen()
        .tenant(&forge)
        .update::<GatheringResource>(gathering.id, opened.submitted().set_related(Meetup::venue, moved))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();

    for (role, is_shown) in [(Role::Admin, true), (Role::Editor, false)] {
        let reader = staff(role).await?;
        let view = app
            .halogen()
            .tenant(&forge)
            .show::<GatheringResource>(gathering.id)
            .acting_as_past_challenge(&reader)
            .await
            .assert_halogen();
        let timeline = view.reload_only(&["activity"]).await;
        let changes = timeline
            .prop("activity.data.0.changes")
            .expect("the changes of the save");
        let changed: Vec<&Value> = changes
            .as_array()
            .into_iter()
            .flatten()
            .map(|change| &change["field"])
            .collect();
        assert!(changed.contains(&&json!("venue.name")), "{role:?} sees {changed:?}");
        assert_eq!(
            changed.contains(&&json!("venue.phone")),
            is_shown,
            "{role:?} sees {changed:?}"
        );

        let api = app.halogen().tenant(&forge).api(&reader);
        let over_http = api.get::<GatheringResource>(gathering.id).await;
        over_http.assert_ok();
        let listed = api.request(Method::GET, "/gatherings").await;
        listed.assert_ok();
        let page: Value = listed.json();
        let of_the_list = page["data"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|listed| listed["id"] == gathering.id);
        let over_mcp = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(
                Tool::GetRecord,
                json!({ "resource": "gatherings", "key": gathering.id }),
            )
            .await;
        over_mcp.assert_ok();
        for (place, venue) in [
            ("the View page", view.prop("record.venue").cloned().unwrap_or_default()),
            ("the HTTP API's record", over_http.json()["venue"].clone()),
            (
                "the HTTP API's list",
                of_the_list.expect("the gathering is on the page")["venue"].clone(),
            ),
            ("the MCP server", over_mcp.structured()["attributes"]["venue"].clone()),
        ] {
            assert_eq!(venue["name"], "The Old Barn", "{place} gives {role:?} {venue}");
            assert_eq!(venue.get("phone").is_some(), is_shown, "{place} gives {role:?} {venue}");
        }
        assert_eq!(
            timeline
                .prop("activity")
                .is_some_and(|log| log.to_string().contains(phone)),
            is_shown,
            "the timeline of {role:?}"
        );
    }
    Ok(())
}

/// No rule here knows the user, so the admin reads no more than anyone.
#[laravel::test(app = with_open_houses)]
async fn a_program_reads_no_more_than_a_visible_with_shows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let venue = create!(Venue::factory() { name: "Dreamplex" }).await?;
    let mut house = line_up().await?;
    house.update().venue_id(Some(venue.id)).await?;

    for (price, venue_id, shown) in [
        (
            Some(150_000),
            Some(venue.id),
            vec!["capacity", "reserved_seats", "keywords"],
        ),
        (None, Some(venue.id), vec!["reserved_seats"]),
        (Some(150_000), None, vec!["capacity", "keywords"]),
    ] {
        house.update().price(price).venue_id(venue_id).await?;
        let halogen = app.halogen().tenant(&forge);
        let api = halogen.api(&admin);
        let read = api.get::<OpenHouseResource>(house.id).await;
        read.assert_ok();
        let listed = api.request(Method::GET, "/open-houses").await;
        listed.assert_ok();
        let page: Value = listed.json();
        let houses = page["data"].as_array().expect("the page's open houses");
        let listed = houses.iter().find(|listed| listed["id"] == house.id);
        let drawn = halogen
            .mcp(&admin)
            .tool(Tool::GetRecord, json!({ "resource": "open-houses", "key": house.id }))
            .await;
        drawn.assert_ok();

        // The representation sends the email, which no rule hides, and the record read again leaves out what masks it.
        for (place, record, has_email) in [
            ("the record", &read.json(), true),
            ("the list", listed.expect("the open house is on the page"), true),
            ("an agent's record", &drawn.structured()["attributes"], false),
        ] {
            let fields: Vec<&str> = ["capacity", "reserved_seats", "keywords"]
                .into_iter()
                // The View page has no keywords, so an agent reads none.
                .filter(|field| record.get(field).is_some())
                .collect();
            let shown: Vec<&str> = shown
                .iter()
                .copied()
                .filter(|&field| has_email || field != "keywords")
                .collect();
            assert_eq!(
                fields, shown,
                "{place}, for {price:?} and the venue {venue_id:?}: {record}"
            );
            let speakers: Vec<(bool, bool)> = record["speakers"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|speaker| (speaker.get("topic").is_some(), speaker.get("email").is_some()))
                .collect();
            assert_eq!(speakers, [(true, has_email), (false, has_email)], "{place}: {record}");
        }
    }
    Ok(())
}
