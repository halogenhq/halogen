//! What a write's changes tell of a password: one in a column that the model serializes, in the items of a JSON list, in
//! related records and in the one of a layout. The Forge has no use for such a field, so the resource is this test's.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{ActivityEntry, AgendaItem, Meetup, MeetupPolicy, Role, Speaker, User, Venue, VenuePolicy};
use halogen::action::{Actions, DeleteAction};
use halogen::ai::{AiAccess, Tool};
use halogen::events::{FieldChange, RecordUpdated};
use halogen::form::{Form, Group, Repeater, TextInput, TimePicker};
use halogen::schema::{ActivityChange, ConversationPart};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{Reply, assert_write_event};
use halogen::{Action, ActionDefinition, ActionResult};
use laravel::auth::Access;
use laravel::event;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

// The passwords that the tests write all start with it.
const SECRET: &str = "s3cret";

#[halogen::resource(
    model = Meetup,
    policy = MeetupPolicy,
    without_tenant_scope,
    restorable,
    record_title_attribute = Meetup::title,
    user = User,
    slug = "keyed-meetups"
)]
impl halogen::ResourceHooks for KeyedMeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            TextInput::new(Meetup::keywords).password(),
            Repeater::new(Meetup::speakers).schema(|speaker: Form<Speaker>| {
                speaker.components((
                    TextInput::new(Speaker::name),
                    TextInput::new(Speaker::topic),
                    TextInput::new(Speaker::minutes),
                    TextInput::new(Speaker::email).password(),
                ))
            }),
            Repeater::has_many(Meetup::agenda_items).schema(|slot: Form<AgendaItem>| {
                slot.components((
                    TextInput::new(AgendaItem::title).password().required(),
                    TextInput::new(AgendaItem::minutes),
                    TimePicker::new(AgendaItem::starts_at).required(),
                ))
            }),
            Group::belongs_to(Meetup::venue).schema(|venue: Form<Venue>| {
                venue.components((
                    TextInput::new(Venue::name).required(),
                    TextInput::new(Venue::address).required(),
                    TextInput::new(Venue::city).required(),
                    TextInput::new(Venue::country_code).required(),
                    TextInput::new(Venue::capacity).required(),
                    TextInput::new(Venue::phone).password(),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Rekey>().add::<DeleteAction>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().update()
    }
}

#[halogen::resource(
    model = Venue,
    policy = VenuePolicy,
    without_tenant_scope,
    record_title_attribute = Venue::name,
    user = User,
    slug = "streaming-venues"
)]
impl halogen::ResourceHooks for StreamingVenueResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            Repeater::has_many(Venue::meetups).schema(|meetup: Form<Meetup>| {
                meetup.components((
                    TextInput::new(Meetup::title).required(),
                    TextInput::new(Meetup::stream_key),
                    Repeater::has_many(Meetup::agenda_items).schema(|slot: Form<AgendaItem>| {
                        slot.components((TextInput::new(AgendaItem::title).required(),))
                    }),
                ))
            }),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }
}

#[derive(Action)]
struct Rekey;

impl Action for Rekey {
    type Model = Meetup;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Meetup, ()>) -> ActionDefinition<Meetup, ()> {
        definition.undoable()
    }

    async fn authorize(_user: &User, _meetup: &Meetup) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(meetup: &mut Meetup, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let speakers = vec![speaker("s3cret-action")];
        meetup.update().title("Rekeyed").speakers(speakers).await?;
        Ok(ActionResult::success("Rekeyed."))
    }
}

fn speaker(key: &str) -> Speaker {
    Speaker {
        name: "Lan Phan".to_owned(),
        topic: "Rust in production".to_owned(),
        minutes: 30,
        email: Some(key.to_owned()),
        keynote: false,
        github: None,
        headshot: None,
    }
}

fn sent_speakers(key: &str) -> Value {
    json!([{ "name": "Mai Le", "topic": "Rust", "minutes": 20, "email": key }])
}

fn with_keyed_meetups() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<KeyedMeetupResource>()
                    .resource::<StreamingVenueResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

/// A meetup at a venue, with a programme of one slot and a password in each place of the form.
async fn keyed_meetup() -> laravel::Result<Meetup> {
    let mut meetup = meetup("Rust Hanoi").await?;
    let venue = create!(Venue::factory() { phone: Some("s3cret-old".to_owned()) }).await?;
    meetup
        .update()
        .venue_id(Some(venue.id))
        .keywords(Some("s3cret-old".to_owned()))
        .speakers(vec![speaker("s3cret-old")])
        .await?;
    create!(AgendaItem::factory() { meetup_id: meetup.id, title: "s3cret-old", minutes: 45 }).await?;
    Ok(meetup)
}

#[track_caller]
fn assert_no_secret(of: &str, value: &Value) {
    let text = value.to_string();
    assert!(!text.contains(SECRET), "{of}: {text}");
}

#[track_caller]
fn change_of<'a>(changes: &'a [ActivityChange], field: &str) -> &'a ActivityChange {
    let found = changes.iter().find(|change| change.field == field);
    found.unwrap_or_else(|| panic!("no change of {field} among {changes:?}"))
}

/// Saves the title, the column's password and the speaker's of `meetup`.
async fn save(app: &Application, admin: &User, meetup: &Meetup) -> laravel::Result<()> {
    let sent = json!({ "title": "Keys", "keywords": "s3cret-new", "speakers": sent_speakers("s3cret-new") });
    app.halogen()
        .tenant(&forge().await?)
        .update_raw::<KeyedMeetupResource>(meetup.id, sent)
        .acting_as_past_challenge(admin)
        .await
        .assert_redirect();
    let saved = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(saved.keywords.as_deref(), Some("s3cret-new"));
    assert_eq!(saved.speakers[0].email.as_deref(), Some("s3cret-new"));
    Ok(())
}

/// The entries of the timeline on the page of `meetup`, newest first.
async fn timeline(app: &Application, admin: &User, meetup: &Meetup) -> laravel::Result<Value> {
    let page = app
        .halogen()
        .tenant(&forge().await?)
        .show::<KeyedMeetupResource>(meetup.id)
        .acting_as_past_challenge(admin)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    Ok(page.prop("activity.data").cloned().unwrap_or_default())
}

async fn activity_page(app: &Application, admin: &User) -> laravel::Result<Value> {
    let page = app
        .get("/admin/forge/activity")
        .acting_as_past_challenge(admin)
        .await
        .assert_halogen();
    Ok(serde_json::to_value(&page.page().props)?)
}

#[laravel::test(app = with_keyed_meetups)]
async fn what_a_save_tells_of_a_password_is_that_it_changed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let meetup = keyed_meetup().await?;
    save(&app, &admin, &meetup).await?;

    let entries = timeline(&app, &admin, &meetup).await?;
    assert_no_secret("the timeline", &entries);
    assert_no_secret("the Activity page", &activity_page(&app, &admin).await?);
    let changes: Vec<ActivityChange> = serde_json::from_value(entries[0]["changes"].clone())?;
    for field in ["keywords", "speakers"] {
        let change = change_of(&changes, field);
        assert!(change.masked && !change.restorable, "{change:?}");
    }

    AgendaItem::query().delete().await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<KeyedMeetupResource, DeleteAction>(meetup.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let stored = ActivityEntry::query().get().await?;
    assert!(stored.iter().any(|entry| entry.event == "deleted"));
    assert_no_secret("the log", &serde_json::to_value(&stored)?);
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn an_entry_of_an_earlier_release_shows_and_restores_no_password(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    let meetup = keyed_meetup().await?;
    save(&app, &admin, &meetup).await?;
    let change = |field: &str, old: Value, new: Value| FieldChange {
        field: field.into(),
        label: None,
        old,
        new,
        ..FieldChange::default()
    };
    let mut entry = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("updated"))
        .first_or_fail()
        .await?;
    entry
        .update()
        .changes(vec![
            change("title", json!("Earlier"), json!("Keys")),
            change("keywords", json!("s3cret-old"), json!("s3cret-new")),
            change("speakers", sent_speakers("s3cret-old"), sent_speakers("s3cret-new")),
        ])
        .await?;

    let entries = timeline(&app, &admin, &meetup).await?;
    assert_no_secret("the timeline", &entries);
    assert_no_secret("the Activity page", &activity_page(&app, &admin).await?);
    let restore = entries[0]["restoreUrl"]
        .as_str()
        .expect("the title restores")
        .to_owned();
    let preview = app
        .get(&restore)
        .header("accept", "application/json")
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .json();
    assert_eq!(preview["changes"].as_array().map(Vec::len), Some(1), "{preview}");
    let restores = async |fields: Value| {
        app.post(&restore)
            .header("accept", "application/json")
            .json(json!({ "fields": fields, "version": preview["version"] }))
            .acting_as_past_challenge(&admin)
            .await
    };
    let refused = restores(json!(["keywords", "speakers"])).await;
    assert_eq!(crate::support::error_names(&refused), ["keywords", "speakers"]);
    restores(json!(["title"])).await;

    let restored = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(
        (
            restored.title.as_str(),
            restored.keywords.as_deref(),
            restored.speakers[0].email.as_deref()
        ),
        ("Earlier", Some("s3cret-new"), Some("s3cret-new"))
    );
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn an_undo_keeps_the_list_whose_password_the_action_changed(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let meetup = keyed_meetup().await?;
    let list = "/admin/forge/keyed-meetups";
    let undo = app
        .halogen()
        .tenant(&forge)
        .call_action::<KeyedMeetupResource, Rekey>(meetup.id, ())
        .acting_as_past_challenge(&admin)
        .from(list)
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    assert_no_secret("the log", &serde_json::to_value(ActivityEntry::query().get().await?)?);
    app.halogen::<User>()
        .undo(&undo)
        .acting_as_past_challenge(&admin)
        .from(list)
        .await
        .assert_redirect();

    let undone = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(
        (undone.title.as_str(), undone.speakers[0].email.as_deref()),
        ("Rust Hanoi", Some("s3cret-action"))
    );

    // A run that changes the list alone leaves nothing to undo.
    let mut meetup = undone;
    meetup
        .update()
        .title("Rekeyed")
        .speakers(vec![speaker("s3cret-old")])
        .await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<KeyedMeetupResource, Rekey>(meetup.id, ())
        .acting_as_past_challenge(&admin)
        .from(list)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("toasts.0.title", "Rekeyed.")
        .missing_flash("toasts.0.actions.0");
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn a_card_says_that_a_password_in_a_list_changes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let meetup = keyed_meetup().await?;
    let slot = AgendaItem::query().first_or_fail().await?;
    let read = app
        .halogen()
        .tenant(&forge)
        .mcp(&admin)
        .tool(
            Tool::GetRecord,
            json!({ "resource": "keyed-meetups", "key": meetup.id }),
        )
        .await;
    read.assert_ok();
    let (version, venue) = {
        let read = read.structured();
        (read["version"].clone(), read["attributes"]["venue"].clone())
    };
    let card = async |values: Value| -> laravel::Result<Vec<ActivityChange>> {
        let _provider = app.fake_assistant().script([Reply::call(
            "update-record",
            json!({ "resource": "keyed-meetups", "key": meetup.id, "version": version, "values": values }),
        )]);
        let asked = app.halogen().tenant(&forge).assistant(&admin).send("Change it").await;
        let proposal = asked.parts().iter().find_map(|part| match part {
            ConversationPart::Tool(tool) => tool.approval.as_ref()?.descriptor.clone(),
            _ => None,
        });
        Ok(proposal.expect("a proposal").changes)
    };

    let shown = card(json!({ "keywords": "s3cret-new", "speakers": sent_speakers("s3cret-new") })).await?;
    assert!(!serde_json::to_string(&shown)?.contains("s3cret-old"), "{shown:?}");
    let speakers = change_of(&shown, "speakers");
    assert!(speakers.masked && speakers.old.is_null(), "{speakers:?}");
    assert_eq!(speakers.new[0]["email"], "s3cret-new");

    let programme = |title: Option<&str>, minutes: i32| {
        let mut item = json!({ "id": slot.id, "minutes": minutes, "starts_at": slot.starts_at });
        if let Some(title) = title {
            item["title"] = title.into();
        }
        json!({ "agenda_items": [item] })
    };
    let shown = card(programme(Some("s3cret-new"), 45)).await?;
    assert!(change_of(&shown, "agenda_items").masked, "{shown:?}");
    let shown = card(programme(Some("s3cret-old"), 7)).await?;
    let minutes = change_of(&shown, "agenda_items");
    assert!(!minutes.masked && minutes.new[0]["minutes"] == 7, "{minutes:?}");

    let mut venue = venue;
    venue["phone"] = "s3cret-new".into();
    venue["city"] = "Huế".into();
    let shown = card(json!({ "venue": venue })).await?;
    assert!(change_of(&shown, "venue.phone").masked, "{shown:?}");
    assert_eq!(change_of(&shown, "venue.city").new, "Huế");
    assert_eq!(shown.len(), 2, "{shown:?}");
    Ok(())
}

/// Gives `meetup` two speakers with a password each.
async fn spoken(meetup: &mut Meetup) -> laravel::Result<()> {
    let named = |name: &str, key: &str| Speaker {
        name: name.to_owned(),
        ..speaker(key)
    };
    let speakers = vec![named("Lan", "s3cret-lan"), named("Mai", "s3cret-mai")];
    meetup.update().speakers(speakers).await
}

async fn passwords_left(meetup: &Meetup) -> laravel::Result<String> {
    let meetup = Meetup::find_or_fail(meetup.id).await?;
    let left = meetup.speakers.iter();
    let left: Vec<String> = left
        .map(|speaker| format!("{} {}", speaker.name, speaker.email.as_deref().unwrap_or("none")))
        .collect();
    Ok(left.join(", "))
}

async fn edited_speakers(app: &Application, admin: &User, meetup: &Meetup) -> laravel::Result<Vec<Value>> {
    let page = app
        .halogen()
        .tenant(&forge().await?)
        .edit::<KeyedMeetupResource>(meetup.id)
        .acting_as_past_challenge(admin)
        .await
        .assert_halogen();
    let record = page.prop("record").cloned().unwrap_or_default();
    assert_no_secret("the edit page", &record);
    Ok(serde_json::from_value(record["speakers"].clone())?)
}

#[laravel::test(app = with_keyed_meetups)]
async fn no_read_returns_a_password_in_a_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let mut meetup = keyed_meetup().await?;
    spoken(&mut meetup).await?;
    assert_eq!(edited_speakers(&app, &admin, &meetup).await?.len(), 2);
    let page = app
        .halogen()
        .tenant(&forge)
        .show::<KeyedMeetupResource>(meetup.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    assert_no_secret("the View page", page.prop("record").expect("a record"));
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn a_save_keeps_the_password_that_an_item_leaves_blank(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let mut meetup = keyed_meetup().await?;
    spoken(&mut meetup).await?;
    let save = async |speakers: Value| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<KeyedMeetupResource>(meetup.id, json!({ "title": "Rust Hanoi", "speakers": speakers }))
            .acting_as_past_challenge(&admin)
            .await
    };

    let mut shown = edited_speakers(&app, &admin, &meetup).await?;
    shown[0]["name"] = json!("Lan Anh");
    shown[0]["email"] = Value::Null;
    shown[1]["email"] = json!("");
    let added = json!({ "name": "Hoa", "topic": "Go", "minutes": 20, "email": "" });
    save(json!([shown[1], added, shown[0]])).await.assert_redirect();
    assert_eq!(
        passwords_left(&meetup).await?,
        "Mai s3cret-mai, Hoa none, Lan Anh s3cret-lan"
    );
    let stored = Meetup::find_or_fail(meetup.id).await?;
    assert!(!serde_json::to_string(&stored.speakers)?.contains("_key"));

    let mut shown = edited_speakers(&app, &admin, &meetup).await?;
    shown[2]["email"] = json!("s3cret-new");
    save(json!([shown[0], shown[2]])).await.assert_redirect();
    let left = "Mai s3cret-mai, Lan Anh s3cret-new";
    assert_eq!(passwords_left(&meetup).await?, left);

    // An item without its key, or with one of an item that changed since, loses its password only once it says so.
    let mai = json!({ "name": "Mai", "topic": "Rust", "minutes": 20 });
    let with = |more: Value| {
        let mut item = mai.clone();
        let more = more.as_object().cloned().unwrap_or_default();
        item.as_object_mut().expect("an item").extend(more);
        json!([item])
    };
    for refused in [with(json!({})), with(json!({ "email": null, "_key": "another" }))] {
        save(refused).await.assert_invalid(&["speakers"]);
        assert_eq!(passwords_left(&meetup).await?, left);
    }
    save(with(json!({ "email": null }))).await.assert_redirect();
    assert_eq!(passwords_left(&meetup).await?, "Mai none");
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn a_list_masks_a_column_that_its_records_do_not_serialize(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let venue = create!(Venue::factory() { name: "Toong" }).await?;
    let mut meetup = meetup("Rust Hanoi").await?;
    meetup.update().venue_id(Some(venue.id)).await?;
    let events = event::fake();
    let sent = json!([{ "id": meetup.id, "title": "Rust Hanoi", "stream_key": "s3cret-new" }]);
    app.halogen()
        .tenant(&forge)
        .update_raw::<StreamingVenueResource>(venue.id, json!({ "name": "Toong", "meetups": sent }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let saved = Meetup::find_or_fail(meetup.id).await?;
    assert_eq!(saved.stream_key.as_deref(), Some("s3cret-new"));
    assert_write_event::<RecordUpdated>(&events, |event| {
        let meetups = event.changes.iter().find(|change| change.field == "meetups");
        meetups.is_some_and(|change| change.old == "[redacted]" && change.new == "[redacted]")
    });
    Ok(())
}

#[laravel::test(app = with_keyed_meetups)]
async fn the_history_of_a_save_reads_the_items_of_an_item_once_on_each_side_of_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let venue = create!(Venue::factory() { name: "Toong" }).await?;
    let mut sent = Vec::new();
    for title in ["Rust Hanoi", "Rust Hue"] {
        let mut meetup = meetup(title).await?;
        meetup.update().venue_id(Some(venue.id)).await?;
        create!(AgendaItem::factory() { meetup_id: meetup.id }).await?;
        sent.push(json!({ "id": meetup.id, "title": title }));
    }
    sent[0]["title"] = "Rust Hanoi, again".into();
    let sent_meetups = sent.len();

    let reads = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&reads);
    laravel::db::listen(move |query| {
        let sql = query.sql.to_lowercase();
        seen.fetch_add(
            usize::from(sql.starts_with("select") && sql.contains("agenda_items")),
            Ordering::Relaxed,
        );
    });
    app.halogen()
        .tenant(&forge)
        .update_raw::<StreamingVenueResource>(venue.id, json!({ "name": "Toong", "meetups": sent }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    // The write reads them too, to pair them with those sent.
    assert_eq!(reads.load(Ordering::Relaxed), sent_meetups * (2 + 1));
    Ok(())
}
