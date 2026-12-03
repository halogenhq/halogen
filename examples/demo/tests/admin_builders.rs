//! The Builder (P32), on the agenda of the demo's meetups: a JSON list of `AgendaBlock`s, each block
//! validated with the form of its type.

use app::admin::resources::MeetupResource;
use app::models::{AgendaBlock, HeadingBlock, Meetup, TalkBlock, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

fn heading(content: &str) -> AgendaBlock {
    AgendaBlock::Heading(HeadingBlock {
        content: content.into(),
    })
}

fn talk(title: &str, minutes: i32) -> AgendaBlock {
    AgendaBlock::Talk(TalkBlock {
        title: title.into(),
        minutes,
        speaker: None,
    })
}

fn meetup(agenda: Value) -> Value {
    json!({ "title": "RustConf", "starts_at": "18:00", "agenda": agenda })
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

#[laravel::test]
async fn a_builder_describes_each_type_of_block_to_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let agenda = create.form_field("agenda");
    assert_eq!(
        (&agenda["component"], &agenda["default"], &agenda["addActionLabel"]),
        (&json!("Builder"), &json!([]), &json!("Add to agenda"))
    );
    let blocks: Vec<_> = agenda["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|block| (block["name"].as_str().unwrap(), block["label"].as_str().unwrap()))
        .collect();
    assert_eq!(blocks, [("heading", "Heading"), ("talk", "Talk")]);
    let talk_fields: Vec<_> = agenda["blocks"][1]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["name"].as_str().unwrap())
        .collect();
    assert_eq!(talk_fields, ["title", "minutes", "speaker"]);
    Ok(())
}

#[laravel::test]
async fn a_builder_writes_its_blocks_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "RustConf")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::agenda, Json(vec![heading("Morning"), talk("Async Rust", 30)])),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("RustConf"))
        .await?
        .expect("created");
    assert_eq!(saved.agenda.0, [heading("Morning"), talk("Async Rust", 30)]);

    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.agenda.0.type", "heading")
        .equals("record.agenda.1.data.title", "Async Rust");

    // A reordered list, whose blocks send a key their form doesn't hold and a number as text.
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            meetup(json!([
                { "type": "talk", "data": { "title": "Compilers", "minutes": "45", "level": 3 } },
                { "type": "heading", "data": { "content": "Evening" } },
            ])),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(
        Meetup::find_or_fail(saved.id).await?.agenda.0,
        [talk("Compilers", 45), heading("Evening")]
    );
    Ok(())
}

#[laravel::test]
async fn each_block_is_validated_with_its_type_form_and_its_errors_name_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let invalid = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(json!([
            { "type": "heading", "data": { "content": "Morning" } },
            { "type": "talk", "data": { "title": "", "minutes": 500 } },
            { "type": "quiz", "data": {} },
        ])))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(
        error_names(&invalid),
        ["agenda.1.data.title", "agenda.1.data.minutes", "agenda.2"]
    );
    assert_eq!(
        invalid.json()["errors"]["agenda.1.data.title"],
        json!(["The title field is required."])
    );
    assert_eq!(Meetup::query().count().await?, 0, "nothing is written");
    Ok(())
}

#[laravel::test]
async fn more_blocks_than_a_builder_processes_are_a_413(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let blocks = |count: usize| json!(vec![json!({ "type": "heading", "data": { "content": "Hi" } }); count]);
    app.halogen()
        .store_raw::<MeetupResource>(meetup(blocks(501)))
        .acting_as(&admin)
        .header("accept", "application/json")
        .header("precognition", "true")
        .await
        .assert_status(413)
        .assert_json_path("message", "The `agenda` field processes at most 500 items.");

    let processed = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(blocks(500)))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&processed), ["agenda"]);
    Ok(())
}
