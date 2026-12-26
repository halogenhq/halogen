//! The items and the related records that a save changed, as the history of a meetup and of a post shows them: the
//! log keeps an item that stayed as its key alone, and a title shows to whoever may read the record that it names.

use app::admin::resources::{MeetupResource, PostResource};
use app::models::{ActivityEntry, AgendaItem, Meetup, Post, Role, Stage, Tag, User};
use halogen::activity_log::NewActivity;
use halogen::events::{FieldChange, Origin};
use halogen::schema::SelectOption;
use halogen::store::ActivityLogStore;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{draft, edit_of, forge, staff};

/// The changes of the newest update in the history of `post`, as `reader` sees them.
async fn changes_of_post(app: &Application, reader: &User, post: &Post) -> laravel::Result<Value> {
    let page = app
        .halogen()
        .tenant(&forge().await?)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(reader)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    Ok(newest_update(page.prop("activity.data")))
}

async fn changes_of_meetup(app: &Application, reader: &User, meetup: &Meetup) -> laravel::Result<Value> {
    let page = app
        .halogen()
        .tenant(&forge().await?)
        .show::<MeetupResource>(meetup.id)
        .acting_as_past_challenge(reader)
        .await
        .assert_halogen()
        .reload_only(&["activity"])
        .await;
    Ok(newest_update(page.prop("activity.data")))
}

fn newest_update(entries: Option<&Value>) -> Value {
    let entries = entries.and_then(Value::as_array).expect("the history loads");
    let update = entries.iter().find(|entry| entry["event"] == "updated");
    update.expect("the history holds an update")["changes"].clone()
}

async fn log(resource: &str, key: i64, tenant: i64, change: FieldChange) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    ActivityEntry::record(NewActivity {
        user: json!(editor.id),
        origin: Origin::Panel,
        panel: "/admin".to_owned(),
        resource: Some(resource.to_owned()),
        record_key: Some(key.to_string()),
        record_title: None,
        event: "updated".to_owned(),
        batch: None,
        tenant: Some(tenant.to_string()),
        changes: vec![change],
        restored_from: None,
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn an_item_that_stayed_as_it_was_is_its_key_in_the_log(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let doors = create!(AgendaItem::factory() { meetup_id: meetup.id, title: "Doors open", minutes: 15 }).await?;
    let talks = create!(AgendaItem::factory() { meetup_id: meetup.id, title: "Talks", minutes: 60 }).await?;
    let slot = |item: &AgendaItem, minutes: i32| json!({ "id": item.id, "title": item.title, "starts_at": "18:30:00", "minutes": minutes });
    let save = async |minutes: i32| {
        let agenda = json!([slot(&doors, 15), slot(&talks, minutes)]);
        app.halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(
                meetup.id,
                json!({
                    "title": "Rust Hanoi",
                    "starts_at": "2027-03-10T18:30:00Z",
                    "ends_at": "2027-03-10T21:30:00Z",
                    "agenda_items": agenda,
                }),
            )
            .acting_as_past_challenge(&editor)
            .await
            .assert_redirect();
    };
    // The first save sets when each slot starts.
    save(60).await;
    save(90).await;

    let changes = changes_of_meetup(&app, &editor, &meetup).await?;
    let minutes = |minutes: i32| json!([{ "id": doors.id }, { "id": talks.id, "title": "Talks", "starts_at": "18:30:00", "minutes": minutes }]);
    assert_eq!(changes.as_array().map(Vec::len), Some(1), "{changes}");
    assert_eq!((&changes[0]["old"], &changes[0]["new"]), (&minutes(60), &minutes(90)));
    assert_eq!(changes[0]["itemKeys"], json!({ "agenda_items": "id" }));

    let entries = ActivityEntry::query().count().await?;
    save(90).await;
    assert_eq!(
        ActivityEntry::query().count().await?,
        entries,
        "a save that changes nothing"
    );
    Ok(())
}

#[laravel::test]
async fn an_entry_with_whole_lists_shows_the_fields_of_the_form(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let slot = |title: &str, room: &str| json!([{ "id": 7, "title": title, "minutes": 15, "room": room }]);
    let change = |old: Value, new: Value| FieldChange {
        field: "agenda_items".to_owned(),
        old,
        new,
        ..FieldChange::default()
    };
    log(
        "meetups",
        meetup.id,
        forge.id,
        change(slot("Doors", "A"), slot("Doors open", "B")),
    )
    .await?;
    let changes = changes_of_meetup(&app, &editor, &meetup).await?;
    assert_eq!(
        (&changes[0]["old"], &changes[0]["new"]),
        (
            &json!([{ "id": 7, "title": "Doors", "minutes": 15 }]),
            &json!([{ "id": 7, "title": "Doors open", "minutes": 15 }])
        )
    );

    log(
        "meetups",
        meetup.id,
        forge.id,
        change(slot("Doors", "A"), slot("Doors", "B")),
    )
    .await?;
    assert_eq!(changes_of_meetup(&app, &editor, &meetup).await?, json!([]));
    Ok(())
}

#[laravel::test]
async fn the_tags_of_a_post_show_by_their_names(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Tagged").await?;
    let rust = create!(Tag::factory().recycle(&forge) { name: "Rust" }).await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set_relationship(Post::tags, [rust.id]))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let named = json!({ "tags": [{ "value": rust.id.to_string(), "label": "Rust" }] });
    let of_tags = |changes: &Value| {
        let changes = changes.as_array().expect("a list of changes");
        let tags = changes.iter().find(|change| change["field"] == "tags");
        tags.expect("the tags changed")["optionLabels"].clone()
    };
    assert_eq!(of_tags(&changes_of_post(&app, &editor, &post).await?), named);

    rust.delete().await?;
    assert_eq!(
        of_tags(&changes_of_post(&app, &editor, &post).await?),
        named,
        "the entry keeps the name of a tag that is gone"
    );
    Ok(())
}

#[laravel::test]
async fn a_deleted_tag_is_named_in_the_history_of_its_own_title_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let anvil = crate::support::anvil().await?;
    let admin = staff(Role::Admin).await?;
    let post = draft(&admin, "Tagged").await?;
    let gone = || FieldChange {
        field: "tags".to_owned(),
        old: json!([]),
        new: json!(["987654"]),
        labels: [("tags".to_owned(), vec![SelectOption::new("987654", "Gone")])].into(),
        ..FieldChange::default()
    };
    log("posts", post.id, forge.id, gone()).await?;
    let changes = changes_of_post(&app, &admin, &post).await?;
    assert_eq!(changes[0]["optionLabels"]["tags"][0]["label"], "Gone", "{changes}");

    log("posts", post.id, anvil.id, gone()).await?;
    let changes = changes_of_post(&app, &admin, &post).await?;
    assert_eq!(changes[0]["new"], json!(["987654"]));
    assert!(changes[0].get("optionLabels").is_none(), "{changes}");
    Ok(())
}

#[laravel::test]
async fn a_deleted_colleague_is_named_to_nobody_since_the_staff_list_keeps_them_from_some(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let reviewer = staff(Role::Editor).await?;
    let post =
        create!(Post::factory().recycle(&forge) { user: &admin, title: "In review", stage: Stage::InReview }).await?;
    app.halogen()
        .tenant(&forge)
        .update::<PostResource>(post.id, edit_of(&post).set(Post::reviewer_id, reviewer.id))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    let names = |changes: &Value| changes.to_string().contains(&reviewer.email);
    assert!(names(&changes_of_post(&app, &admin, &post).await?));

    User::query().filter(User::id.eq(reviewer.id)).delete().await?;
    assert!(!names(&changes_of_post(&app, &admin, &post).await?));
    Ok(())
}

#[laravel::test]
async fn an_entry_of_a_field_that_held_text_still_reads(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let post =
        create!(Post::factory().recycle(&forge) { user: &admin, title: "In review", stage: Stage::InReview }).await?;
    for (field, old, new) in [
        ("tags", json!(["rust"]), json!(["2.5"])),
        ("reviewer_id", json!("draft"), json!("published")),
    ] {
        let change = FieldChange {
            field: field.to_owned(),
            old: old.clone(),
            new: new.clone(),
            ..FieldChange::default()
        };
        log("posts", post.id, forge.id, change).await?;
        let changes = changes_of_post(&app, &admin, &post).await?;
        assert_eq!((&changes[0]["old"], &changes[0]["new"]), (&old, &new));
        assert!(changes[0].get("optionLabels").is_none(), "{changes}");
    }
    Ok(())
}
