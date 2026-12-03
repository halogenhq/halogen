//! The has-many Repeater (T32.2), on the agenda of the demo's meetups: `AgendaItem` records that the
//! meetup's save writes in order, each authorized by `AgendaItemPolicy`, inside the save's
//! transaction.

use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::models::{AgendaItem, Meetup, User};
use halogen::Status;
use halogen::events::{FieldChange, RecordUpdated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

async fn meetup(title: &str, slots: &[(&str, Option<i32>)]) -> laravel::Result<Meetup> {
    let meetup = Meetup::create()
        .title(title)
        .starts_at(civil::time(18, 0, 0, 0))
        .await?;
    for (position, (title, minutes)) in slots.iter().enumerate() {
        meetup
            .agenda_items()
            .create()
            .title(*title)
            .minutes(*minutes)
            .position(i32::try_from(position).unwrap() + 1)
            .await?;
    }
    Ok(meetup)
}

/// The meetup's slots, by position: their titles, minutes and positions.
async fn agenda(meetup: &Meetup) -> laravel::Result<Vec<(String, Option<i32>, i32)>> {
    let slots = meetup.agenda_items().order_by(AgendaItem::position).get().await?;
    Ok(slots
        .into_iter()
        .map(|slot| (slot.title, slot.minutes, slot.position))
        .collect())
}

/// What `agenda` reads of `slots`, which take their positions in order.
fn ordered(slots: &[(&str, i32)]) -> Vec<(String, Option<i32>, i32)> {
    (1..)
        .zip(slots)
        .map(|(position, (title, minutes))| ((*title).to_owned(), Some(*minutes), position))
        .collect()
}

async fn key_of(meetup: &Meetup, title: &str) -> laravel::Result<i64> {
    let slot = meetup
        .agenda_items()
        .filter(AgendaItem::title.eq(title))
        .first_or_fail()
        .await?;
    Ok(slot.id)
}

/// A save's input of a meetup that starts at six, with its agenda's `slots`.
fn input(title: &str, slots: Value) -> Value {
    json!({ "title": title, "starts_at": "18:00", "agenda_items": slots })
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

#[laravel::test]
async fn a_has_many_repeater_describes_its_item_form_to_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let agenda = create.form_field("agenda_items");
    assert_eq!(
        (&agenda["component"], &agenda["label"], &agenda["default"]),
        (&json!("Repeater"), &json!("Agenda"), &json!([]))
    );
    assert_eq!(
        (&agenda["itemLabel"], &agenda["maxItems"], &agenda["cloneable"]),
        (&json!("title"), &json!(12), &json!(true))
    );
    assert!(
        agenda.get("reorderable").is_none(),
        "its order column lets the user reorder it"
    );
    let children: Vec<_> = agenda["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["name"].as_str().unwrap())
        .collect();
    assert_eq!(children, ["title", "minutes"]);
    Ok(())
}

#[laravel::test]
async fn a_create_writes_the_items_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .store_raw::<MeetupResource>(json!({
            "title": "RustConf",
            "starts_at": "18:00",
            "agenda_items": [
                { "title": "Doors open", "minutes": 15 },
                { "title": "Talks", "minutes": 90 },
            ],
        }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("RustConf"))
        .await?
        .expect("created");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15), ("Talks", 90)]));

    let doors = key_of(&saved, "Doors open").await?;
    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.agenda_items.0.id", doors)
        .equals("record.agenda_items.0.title", "Doors open")
        .equals("record.agenda_items.1.title", "Talks")
        .equals("record.agenda_items.1.minutes", 90)
        .missing("record.agenda_items.0.position")
        .missing("record.agenda_items.0.meetup_id");
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_creates_changes_reorders_and_deletes_the_records(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup(
        "RustConf",
        &[("Doors open", Some(15)), ("Talks", Some(90)), ("Drinks", Some(60))],
    )
    .await?;
    let (doors, talks, drinks) = (
        key_of(&saved, "Doors open").await?,
        key_of(&saved, "Talks").await?,
        key_of(&saved, "Drinks").await?,
    );
    // The talks move first and run longer, the doors stay as they are, the drinks go, a new slot
    // comes last, and a clone of the doors, which carries their key again, is a slot of its own.
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "RustConf",
                json!([
                    { "id": talks, "title": "Talks", "minutes": 120 },
                    { "id": doors, "title": "Doors open", "minutes": 15 },
                    { "id": doors, "title": "Doors open", "minutes": 15 },
                    { "title": "Raffle", "minutes": 10 },
                ]),
            ),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(
        agenda(&saved).await?,
        ordered(&[("Talks", 120), ("Doors open", 15), ("Doors open", 15), ("Raffle", 10)])
    );
    assert_eq!(key_of(&saved, "Talks").await?, talks, "an item updates its record");
    assert!(
        AgendaItem::find(drinks).await?.is_none(),
        "a record left out is deleted"
    );
    assert!(AgendaItem::find(doors).await?.is_some());

    // An update that leaves the field out leaves the records as they are.
    app.halogen()
        .update_raw::<MeetupResource>(saved.id, json!({ "title": "RustConf 2027", "starts_at": "18:00" }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(agenda(&saved).await?.len(), 4);
    Ok(())
}

#[laravel::test]
async fn an_item_creates_a_record_unless_it_carries_the_key_of_one_of_the_records_own(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let other = meetup("Other", &[("Keynote", Some(45))]).await?;
    let keynote = key_of(&other, "Keynote").await?;
    let saved = meetup("RustConf", &[]).await?;
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input("RustConf", json!([{ "id": keynote, "title": "Stolen", "minutes": 5 }])),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(agenda(&saved).await?, ordered(&[("Stolen", 5)]));
    assert_eq!(
        agenda(&other).await?,
        ordered(&[("Keynote", 45)]),
        "another meetup's record is never written"
    );
    Ok(())
}

#[laravel::test]
async fn each_item_is_validated_and_its_errors_name_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15))]).await?;
    let invalid = app
        .halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "Renamed",
                json!([
                    { "title": "Doors open", "minutes": 15 },
                    { "title": "", "minutes": 1 },
                ]),
            ),
        )
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(
        error_names(&invalid),
        ["agenda_items.1.title", "agenda_items.1.minutes"]
    );
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15)]));
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "RustConf");
    Ok(())
}

#[laravel::test]
async fn an_item_that_changes_nothing_needs_no_policy(app: Application) -> laravel::Result<()> {
    let reader = create!(User::factory() { email: "reader@readonly.test" }).await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15))]).await?;
    let doors = key_of(&saved, "Doors open").await?;
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "Renamed",
                json!([{ "id": doors, "title": "Doors open", "minutes": 15 }]),
            ),
        )
        .acting_as(&reader)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Renamed");

    // Changing the slot is the policy's to allow, which denies it, and the save writes nothing.
    let edit = format!("/admin/meetups/{}/edit", saved.id);
    let refused = app
        .halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "Renamed again",
                json!([{ "id": doors, "title": "Doors", "minutes": 15 }]),
            ),
        )
        .acting_as(&reader)
        .from(&edit)
        .await;
    refused.assert_redirect_to(&edit);
    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&reader)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can't change the agenda.");
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Renamed");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15)]));
    Ok(())
}

#[laravel::test]
async fn a_denied_record_rolls_back_the_whole_save(app: Application) -> laravel::Result<()> {
    // A contributor may change a slot, but not remove one: the change before the removal rolls back
    // with it, and so does the meetup's own.
    let contributor = create!(User::factory() { email: "ann@contributor.test" }).await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15)), ("Talks", Some(90))]).await?;
    let doors = key_of(&saved, "Doors open").await?;
    let edit = format!("/admin/meetups/{}/edit", saved.id);
    let refused = app
        .halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input("Renamed", json!([{ "id": doors, "title": "Doors", "minutes": 30 }])),
        )
        .acting_as(&contributor)
        .from(&edit)
        .await;
    refused.assert_redirect_to(&edit);
    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&contributor)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can't remove a slot from the agenda.");
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "RustConf");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15), ("Talks", 90)]));

    // A user whom the policy doesn't let add a slot can't create a meetup with one.
    let reader = create!(User::factory() { email: "reader@readonly.test" }).await?;
    app.halogen()
        .store_raw::<MeetupResource>(input("Denied", json!([{ "title": "Doors open", "minutes": 15 }])))
        .acting_as(&reader)
        .from("/admin/meetups/create")
        .await
        .assert_redirect_to("/admin/meetups/create");
    assert!(Meetup::first_where(Meetup::title.eq("Denied")).await?.is_none());
    assert_eq!(AgendaItem::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn the_records_that_a_save_writes_are_in_its_changes(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15))]).await?;
    let doors = key_of(&saved, "Doors open").await?;
    let events = event::fake();
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "RustConf",
                json!([{ "id": doors, "title": "Doors open", "minutes": 30 }]),
            ),
        )
        .acting_as(&admin)
        .await
        .assert_redirect();
    let item = |minutes: i32| json!([{ "id": doors, "title": "Doors open", "minutes": minutes }]);
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.changes
            == [FieldChange {
                field: "agenda_items".into(),
                old: item(15),
                new: item(30),
            }]
    });
    Ok(())
}

#[laravel::test]
async fn more_records_than_the_repeater_processes_are_a_413(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let items = json!(vec![json!({ "title": "Talk", "minutes": 10 }); 501]);
    app.halogen()
        .store_raw::<MeetupResource>(input("Crowded", items))
        .acting_as(&admin)
        .header("accept", "application/json")
        .header("precognition", "true")
        .await
        .assert_status(413)
        .assert_json_path("message", "The `agenda_items` field processes at most 500 items.");
    assert_eq!(Meetup::query().count().await?, 0);
    Ok(())
}

/// The version of the meetup that the edit page shows.
async fn version_on_edit(app: &Application, user: &User, meetup: &Meetup) -> Value {
    let page = app
        .halogen()
        .edit::<MeetupResource>(meetup.id)
        .acting_as(user)
        .await
        .assert_halogen();
    page.prop("record.version")
        .cloned()
        .expect("the edit page's record has a version")
}

/// A save from the edit page opened at `version`, which changes the doors' slot, keeps the talks'
/// as it was opened, and leaves any other slot out.
async fn stale_save(
    app: &Application,
    user: &User,
    meetup: &Meetup,
    version: &Value,
    (doors, talks): (i64, i64),
) -> TestResponse {
    let edit = format!("/admin/meetups/{}/edit", meetup.id);
    let mut body = input(
        "RustConf",
        json!([
            { "id": doors, "title": "Doors open", "minutes": 30 },
            { "id": talks, "title": "Talks", "minutes": 90 },
        ]),
    );
    body["version"] = version.clone();
    app.halogen()
        .update_raw::<MeetupResource>(meetup.id, body)
        .acting_as(user)
        .from(&edit)
        .follow_redirects()
        .await
}

#[laravel::test]
async fn a_save_conflicts_with_a_record_that_changed_since_the_page_opened(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15)), ("Talks", Some(90))]).await?;
    let keys = (key_of(&saved, "Doors open").await?, key_of(&saved, "Talks").await?);
    let opened = version_on_edit(&app, &admin, &saved).await;

    // The talks' slot changes through its own resource, which leaves the meetup as it was.
    app.halogen()
        .update_raw::<AgendaItemResource>(keys.1, json!({ "title": "Talks", "minutes": 120 }))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let current = version_on_edit(&app, &admin, &saved).await;
    assert_ne!(current, opened, "the agenda is part of the meetup's version");

    stale_save(&app, &admin, &saved, &opened, keys)
        .await
        .assert_halogen()
        .flash("conflict.version", &current)
        .flash("conflict.theirs.agenda_items.1.minutes", 120)
        .missing_flash("toast");
    assert_eq!(
        agenda(&saved).await?,
        ordered(&[("Doors open", 15), ("Talks", 120)]),
        "the stale save writes nothing"
    );

    // The save from the current version writes the agenda.
    stale_save(&app, &admin, &saved, &current, keys)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Saved.");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 30), ("Talks", 90)]));
    Ok(())
}

#[laravel::test]
async fn a_save_conflicts_with_a_record_added_or_deleted_since_the_page_opened(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let saved = meetup("RustConf", &[("Doors open", Some(15)), ("Talks", Some(90))]).await?;
    let keys = (key_of(&saved, "Doors open").await?, key_of(&saved, "Talks").await?);

    // A slot added since the page opened is never deleted as one that the save left out.
    let opened = version_on_edit(&app, &admin, &saved).await;
    saved
        .agenda_items()
        .create()
        .title("Raffle")
        .minutes(Some(10))
        .position(3)
        .await?;
    stale_save(&app, &admin, &saved, &opened, keys)
        .await
        .assert_halogen()
        .flash("conflict.theirs.agenda_items.2.title", "Raffle");
    assert_eq!(
        agenda(&saved).await?,
        ordered(&[("Doors open", 15), ("Talks", 90), ("Raffle", 10)])
    );

    // A slot deleted since the page opened is never created again from the item that held it.
    let opened = version_on_edit(&app, &admin, &saved).await;
    AgendaItem::find_or_fail(keys.1).await?.delete().await?;
    stale_save(&app, &admin, &saved, &opened, keys)
        .await
        .assert_halogen()
        .flash("conflict.theirs.agenda_items.1.title", "Raffle");
    assert_eq!(
        agenda(&saved).await?,
        [
            ("Doors open".to_owned(), Some(15), 1),
            ("Raffle".to_owned(), Some(10), 3)
        ]
    );
    Ok(())
}
