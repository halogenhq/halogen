//! The has-many Repeater, on a meetup's agenda: `AgendaItem` records that the meetup's save writes
//! in order, each authorized by `AgendaItemPolicy`, inside the save's transaction. The agenda is the
//! editors' programme: moderators edit a meetup's logistics but not its slots, and a confirmed slot
//! can't be removed.

use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::models::{AgendaItem, Meetup, Role};
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::events::{FieldChange, RecordUpdated};
use halogen::macro_support::ResourceCapabilities;
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use halogen::{ErasedRecord, Status};
use laravel::event;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

use crate::support::{error_names, forge, staff};
use crate::{input, meetup};

/// A meetup with its agenda's `slots`, by title and minutes, each starting at half past six.
async fn programme(title: &str, slots: &[(&str, Option<i32>)]) -> laravel::Result<Meetup> {
    let meetup = meetup(title).await?;
    for (position, (title, minutes)) in (1..).zip(slots) {
        meetup
            .agenda_items()
            .create()
            .title(*title)
            .starts_at(civil::time(18, 30, 0, 0))
            .minutes(*minutes)
            .position(position)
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

/// A slot of a save's input, which starts at half past six, as the edit page shows it: the time
/// picker sends a stored time back as it got it until the user changes it.
fn slot(key: Option<i64>, title: &str, minutes: i32) -> Value {
    let mut slot = json!({ "title": title, "starts_at": "18:30:00", "minutes": minutes });
    if let Some(key) = key {
        slot["id"] = json!(key);
    }
    slot
}

/// A save's input of a meetup called `title`, with its agenda's `slots`.
fn with_agenda(title: &str, slots: Value) -> Value {
    input(title, json!({ "agenda_items": slots }))
}

#[laravel::test]
async fn a_create_writes_the_items_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(with_agenda(
            "Rust Hanoi",
            json!([slot(None, "Doors open", 15), slot(None, "Talks", 90)]),
        ))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_contains("/edit");
    let saved = crate::saved("Rust Hanoi").await?;
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15), ("Talks", 90)]));

    let doors = key_of(&saved, "Doors open").await?;
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .equals("record.agenda_items.0.id", doors)
        .equals("record.agenda_items.0.title", "Doors open")
        .equals("record.agenda_items.0.starts_at", "18:30:00")
        .equals("record.agenda_items.1.title", "Talks")
        .equals("record.agenda_items.1.minutes", 90)
        .missing("record.agenda_items.0.position")
        .missing("record.agenda_items.0.meetup_id");
    Ok(())
}

#[laravel::test]
async fn an_update_keeps_creates_changes_reorders_and_deletes_the_records(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = programme(
        "Rust Hanoi",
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
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda(
                "Rust Hanoi",
                json!([
                    slot(Some(talks), "Talks", 120),
                    slot(Some(doors), "Doors open", 15),
                    slot(Some(doors), "Doors open", 15),
                    slot(None, "Raffle", 10),
                ]),
            ),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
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
        .tenant(&forge)
        .update_raw::<MeetupResource>(saved.id, input("Rust Hanoi 2027", json!({})))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    assert_eq!(agenda(&saved).await?.len(), 4);
    Ok(())
}

#[laravel::test]
async fn an_item_creates_a_record_unless_it_carries_the_key_of_one_of_the_records_own(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let other = programme("Rust Saigon", &[("Keynote", Some(45))]).await?;
    let keynote = key_of(&other, "Keynote").await?;
    let saved = programme("Rust Hanoi", &[]).await?;
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda("Rust Hanoi", json!([slot(Some(keynote), "Stolen", 5)])),
        )
        .acting_as_past_challenge(&editor)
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
async fn a_slot_starts_on_a_five_minute_step(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15))]).await?;
    let mut late = slot(None, "Lightning talks", 30);
    late["starts_at"] = json!("19:07");
    let refused = app
        .halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(saved.id, with_agenda("Rust Hanoi", json!([late])))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&refused), ["agenda_items.0.starts_at"]);
    assert_eq!(
        refused.json()["errors"]["agenda_items.0.starts_at"][0],
        "The starts at field's minutes must be a multiple of 5."
    );

    let mut on_step = slot(None, "Lightning talks", 30);
    on_step["starts_at"] = json!("19:05");
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(saved.id, with_agenda("Rust Hanoi", json!([on_step])))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
    let slots = saved.agenda_items().get().await?;
    assert_eq!(
        slots.iter().map(|slot| slot.starts_at).collect::<Vec<_>>(),
        [civil::time(19, 5, 0, 0)]
    );

    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(saved.id)
        .update_raw::<AgendaItemResource>(slots[0].id, json!({ "title": "Q&A", "starts_at": "20:02" }))
        .acting_as_past_challenge(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["starts_at"]);
    Ok(())
}

#[laravel::test]
async fn an_item_that_changes_nothing_needs_no_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // A moderator runs the meetup's logistics, and leaves its programme to the editors.
    let moderator = staff(Role::Moderator).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15))]).await?;
    let doors = key_of(&saved, "Doors open").await?;
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda("Renamed", json!([slot(Some(doors), "Doors open", 15)])),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Renamed");

    // Changing the slot is the policy's to allow, which denies it, and the save writes nothing.
    let edit = format!("/admin/forge/meetups/{}/edit", saved.id);
    let refused = app
        .halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda("Renamed again", json!([slot(Some(doors), "Doors", 15)])),
        )
        .acting_as_past_challenge(&moderator)
        .from(&edit)
        .await;
    refused.assert_redirect_to(&edit);
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_past_challenge(&moderator)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors set the programme");
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Renamed");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15)]));
    Ok(())
}

#[laravel::test]
async fn a_denied_record_rolls_back_the_whole_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // An editor may reschedule a confirmed slot, but not remove it: the change before the removal
    // rolls back with it, and so does the meetup's own.
    let editor = staff(Role::Editor).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15)), ("Keynote", Some(45))]).await?;
    let keynote = key_of(&saved, "Keynote").await?;
    AgendaItem::find_or_fail(keynote)
        .await?
        .update()
        .confirmed(true)
        .await?;
    let doors = key_of(&saved, "Doors open").await?;
    let edit = format!("/admin/forge/meetups/{}/edit", saved.id);
    let refused = app
        .halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda("Renamed", json!([slot(Some(doors), "Doors", 30)])),
        )
        .acting_as_past_challenge(&editor)
        .from(&edit)
        .await;
    refused.assert_redirect_to(&edit);
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_past_challenge(&editor)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "A confirmed slot can't be removed, only rescheduled");
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Rust Hanoi");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 15), ("Keynote", 45)]));

    // Rescheduling the confirmed slot is allowed.
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda(
                "Rust Hanoi",
                json!([slot(Some(keynote), "Keynote", 30), slot(Some(doors), "Doors open", 15)]),
            ),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(&edit);
    assert_eq!(agenda(&saved).await?, ordered(&[("Keynote", 30), ("Doors open", 15)]));

    // A moderator, whom the policy doesn't let add a slot, can't create a meetup with one.
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(with_agenda("Denied", json!([slot(None, "Doors open", 15)])))
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/meetups/create")
        .await
        .assert_redirect_to("/admin/forge/meetups/create");
    assert!(Meetup::first_where(Meetup::title.eq("Denied")).await?.is_none());
    assert_eq!(AgendaItem::query().count().await?, 2);
    Ok(())
}

#[laravel::test]
async fn a_meetup_goes_only_with_a_programme_its_deleter_may_remove(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // Deleting a meetup deletes its agenda: moderators delete only a meetup without one, and nobody
    // one whose agenda has a confirmed slot, alone or among the selected.
    let (moderator, editor) = (staff(Role::Moderator).await?, staff(Role::Editor).await?);
    let planned = programme("Planned", &[("Doors open", Some(15))]).await?;
    let confirmed = programme("Confirmed", &[("Keynote", Some(45))]).await?;
    AgendaItem::find_or_fail(key_of(&confirmed, "Keynote").await?)
        .await?
        .update()
        .confirmed(true)
        .await?;
    let empty = meetup("Empty").await?;
    let panel = app.halogen().tenant(&forge);

    panel
        .call_action::<MeetupResource, DeleteAction>(planned.id, ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/meetups")
        .await
        .assert_forbidden()
        .assert_see("The editors set the programme: they clear its agenda first");
    panel
        .call_bulk_action::<MeetupResource, DeleteBulkAction>([planned.id, confirmed.id, empty.id], ())
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/meetups")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Deleted 1, skipped 2");
    assert!(Meetup::find(empty.id).await?.is_none());

    panel
        .call_action::<MeetupResource, DeleteAction>(confirmed.id, ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/meetups")
        .await
        .assert_forbidden()
        .assert_see("Its agenda has a confirmed slot, which can't be removed, only rescheduled");
    panel
        .call_action::<MeetupResource, DeleteAction>(planned.id, ())
        .acting_as_past_challenge(&editor)
        .from("/admin/forge/meetups")
        .await
        .assert_redirect();
    assert!(Meetup::find(planned.id).await?.is_none());
    assert!(Meetup::find(confirmed.id).await?.is_some());
    assert_eq!(AgendaItem::query().count().await?, 1, "the confirmed slot stays");
    Ok(())
}

#[laravel::test]
async fn the_records_that_a_save_writes_are_in_its_changes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15))]).await?;
    let doors = key_of(&saved, "Doors open").await?;
    let events = event::fake();
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            with_agenda("Rust Hanoi", json!([slot(Some(doors), "Doors open", 30)])),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let item =
        |minutes: i32| json!([{ "id": doors, "title": "Doors open", "starts_at": "18:30:00", "minutes": minutes }]);
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.changes.contains(&FieldChange {
            field: "agenda_items".into(),
            label: None,
            old: item(15),
            new: item(30),
            ..FieldChange::default()
        })
    });
    Ok(())
}

/// The version of the meetup that the edit page shows.
async fn version_on_edit(app: &Application, meetup: &Meetup) -> laravel::Result<Value> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(meetup.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    Ok(page
        .prop("record.version")
        .cloned()
        .expect("the edit page's record has a version"))
}

/// A save from the edit page opened at `version`, which changes the doors' slot, keeps the talks'
/// as it was opened, and leaves any other slot out.
async fn stale_save(app: &Application, meetup: &Meetup, version: &Value, (doors, talks): (i64, i64)) -> TestResponse {
    let forge = forge().await.expect("The Forge");
    let editor = staff(Role::Editor).await.expect("an editor");
    let edit = format!("/admin/forge/meetups/{}/edit", meetup.id);
    let mut body = with_agenda(
        "Rust Hanoi",
        json!([slot(Some(doors), "Doors open", 30), slot(Some(talks), "Talks", 90)]),
    );
    body["version"] = version.clone();
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(meetup.id, body)
        .acting_as_past_challenge(&editor)
        .from(&edit)
        .follow_redirects()
        .await
}

#[laravel::test]
async fn a_save_conflicts_with_a_record_that_changed_since_the_page_opened(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15)), ("Talks", Some(90))]).await?;
    let keys = (key_of(&saved, "Doors open").await?, key_of(&saved, "Talks").await?);
    let opened = version_on_edit(&app, &saved).await?;

    // The talks' slot changes on its own page under the meetup, which leaves the meetup as it was.
    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(saved.id)
        .update_raw::<AgendaItemResource>(
            keys.1,
            json!({ "title": "Talks", "starts_at": "18:30", "minutes": 120 }),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let current = version_on_edit(&app, &saved).await?;
    assert_ne!(current, opened, "the agenda is part of the meetup's version");

    stale_save(&app, &saved, &opened, keys)
        .await
        .assert_halogen()
        .flash("conflict.version", &current)
        .flash("conflict.theirs.agenda_items.1.minutes", 120)
        .missing_flash("toasts");
    assert_eq!(
        agenda(&saved).await?,
        ordered(&[("Doors open", 15), ("Talks", 120)]),
        "the stale save writes nothing"
    );

    // The save from the current version writes the agenda.
    stale_save(&app, &saved, &current, keys)
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Meetup saved");
    assert_eq!(agenda(&saved).await?, ordered(&[("Doors open", 30), ("Talks", 90)]));
    Ok(())
}

#[laravel::test]
async fn a_save_conflicts_with_a_record_added_or_deleted_since_the_page_opened(
    app: Application,
) -> laravel::Result<()> {
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15)), ("Talks", Some(90))]).await?;
    let keys = (key_of(&saved, "Doors open").await?, key_of(&saved, "Talks").await?);

    // A slot added since the page opened is never deleted as one that the save left out.
    let opened = version_on_edit(&app, &saved).await?;
    saved
        .agenda_items()
        .create()
        .title("Raffle")
        .starts_at(civil::time(21, 0, 0, 0))
        .minutes(Some(10))
        .position(3)
        .await?;
    stale_save(&app, &saved, &opened, keys)
        .await
        .assert_halogen()
        .flash("conflict.theirs.agenda_items.2.title", "Raffle");
    assert_eq!(
        agenda(&saved).await?,
        ordered(&[("Doors open", 15), ("Talks", 90), ("Raffle", 10)])
    );

    // A slot deleted since the page opened is never created again from the item that held it.
    let opened = version_on_edit(&app, &saved).await?;
    AgendaItem::find_or_fail(keys.1).await?.delete().await?;
    stale_save(&app, &saved, &opened, keys)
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

/// The meetup's own version, which a row of the list carries for its cells and an undoable run keeps.
async fn version_in_list(meetup: &Meetup) -> laravel::Result<Value> {
    let meetup = Meetup::find_or_fail(meetup.id).await?;
    let resource = MeetupResource::new();
    let record = ErasedRecord::new("meetups", &meetup);
    let version = resource.reads().record_version(&record).await?;
    Ok(version.expect("a meetup's saves check its version"))
}

/// Moves the doors' slot by a quarter of an hour, which leaves the meetup as it was.
async fn move_doors(meetup: &Meetup) -> laravel::Result<()> {
    AgendaItem::find_or_fail(key_of(meetup, "Doors open").await?)
        .await?
        .update()
        .starts_at(civil::time(18, 45, 0, 0))
        .await?;
    Ok(())
}

#[laravel::test]
async fn a_save_that_writes_no_slot_holds_at_the_version_of_the_meetup_s_row(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15))]).await?;
    let row = version_in_list(&saved).await?;
    let save = async |body: Value| {
        app.halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(saved.id, body)
            .acting_as_past_challenge(&editor)
            .from(&format!("/admin/forge/meetups/{}/edit", saved.id))
            .follow_redirects()
            .await
    };

    // A cell writes its own column, so a slot that moved since is no conflict.
    move_doors(&saved).await?;
    save(input("Rust Hanoi at night", json!({ "version": row })))
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Meetup saved");
    let renamed = crate::saved("Rust Hanoi at night").await?;
    assert_eq!(agenda(&renamed).await?, ordered(&[("Doors open", 15)]));

    // The row doesn't know the agenda, so its version never overwrites one.
    let mut body = with_agenda("Rust Hanoi", json!([]));
    body["version"] = version_in_list(&renamed).await?;
    save(body)
        .await
        .assert_halogen()
        .flash("conflict.theirs.agenda_items.0.title", "Doors open");
    assert_eq!(agenda(&renamed).await?, ordered(&[("Doors open", 15)]));
    Ok(())
}

#[laravel::test]
async fn an_action_runs_at_the_version_of_the_meetup_s_row_or_of_its_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let delete = async |meetup: &Meetup, version: Value| {
        app.halogen()
            .tenant(&forge)
            .versions([(meetup.id, version)])
            .call_action::<MeetupResource, DeleteAction>(meetup.id, ())
            .acting_as_past_challenge(&editor)
            .from("/admin/forge/meetups")
            .follow_redirects()
            .await
            .assert_halogen()
    };
    let saved = programme("Rust Hanoi", &[("Doors open", Some(15))]).await?;

    // The page shows the agenda, as the API does, so a slot that moved since its version is a change of the meetup.
    let opened = version_on_edit(&app, &saved).await?;
    let stored = Meetup::find_or_fail(saved.id).await?;
    let read = MeetupResource::new()
        .reads()
        .page_version(&ErasedRecord::new("meetups", &stored))
        .await?;
    assert_eq!(read.as_ref(), Some(&opened), "the API reads the edit page's version");
    move_doors(&saved).await?;
    delete(&saved, opened)
        .await
        .assert_notified(Status::Danger, "The meetup has changed. Reload and try again.");
    assert!(Meetup::find(saved.id).await?.is_some());
    delete(&saved, version_on_edit(&app, &saved).await?).await;
    assert!(Meetup::find(saved.id).await?.is_none());

    // The row doesn't, so its version holds.
    let saved = programme("Rust Saigon", &[("Doors open", Some(15))]).await?;
    let row = version_in_list(&saved).await?;
    move_doors(&saved).await?;
    delete(&saved, row).await;
    assert!(Meetup::find(saved.id).await?.is_none());
    Ok(())
}
