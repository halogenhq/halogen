//! The Repeater (P32), on the speakers of the demo's meetups: a JSON list of `Speaker`s, each item
//! validated with its own form's rules and conditions.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Speaker, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

fn speaker(name: &str) -> Speaker {
    Speaker {
        name: name.into(),
        topic: "Async Rust".into(),
        minutes: 30,
        email: None,
        keynote: false,
    }
}

fn meetup(speakers: Value) -> Value {
    json!({ "title": "RustConf", "starts_at": "18:00", "speakers": speakers })
}

/// The names of the fields that a JSON response's errors name, in order.
#[track_caller]
fn error_names(response: &TestResponse) -> Vec<String> {
    response.assert_status(422);
    let errors = response.json()["errors"].clone();
    errors.as_object().expect("the errors").keys().cloned().collect()
}

#[laravel::test]
async fn a_repeater_describes_its_item_form_to_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let speakers = create.form_field("speakers");
    assert_eq!(speakers["component"], "Repeater");
    assert_eq!(speakers["default"], json!([]));
    assert_eq!(
        (
            &speakers["itemLabel"],
            &speakers["addActionLabel"],
            &speakers["maxItems"]
        ),
        (&json!("name"), &json!("Add speaker"), &json!(8))
    );
    assert_eq!(
        (&speakers["cloneable"], &speakers["collapsible"], &speakers["columns"]),
        (&json!(true), &json!(true), &json!({ "sm": 2 }))
    );
    let children: Vec<_> = speakers["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["name"].as_str().unwrap())
        .collect();
    assert_eq!(children, ["name", "topic", "minutes", "keynote", "email"]);
    assert_eq!(
        speakers["children"][4]["requiredWhen"],
        json!({ "op": "isTrue", "field": "keynote" })
    );
    Ok(())
}

#[laravel::test]
async fn a_repeater_writes_its_items_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let keynote = Speaker {
        email: Some("ada@example.com".into()),
        keynote: true,
        ..speaker("Ada")
    };
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "RustConf")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::speakers, Json(vec![keynote.clone(), speaker("Grace")])),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("RustConf"))
        .await?
        .expect("created");
    assert_eq!(saved.speakers.0, [keynote, speaker("Grace")]);

    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.speakers.0.name", "Ada")
        .equals("record.speakers.1.name", "Grace");

    // A reordered list, whose items send a key their form doesn't hold and a number as text.
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            meetup(json!([
                { "name": "Grace", "topic": "Compilers", "minutes": "45", "keynote": false, "admin": true },
                { "name": "Ada", "topic": "Engines", "minutes": 20, "keynote": true, "email": "ada@example.com" },
            ])),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    let reordered = Meetup::find_or_fail(saved.id).await?.speakers.0;
    assert_eq!(
        reordered
            .iter()
            .map(|speaker| (speaker.name.as_str(), speaker.minutes))
            .collect::<Vec<_>>(),
        [("Grace", 45), ("Ada", 20)]
    );
    Ok(())
}

#[laravel::test]
async fn each_item_is_validated_on_its_own_and_its_errors_name_it(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let invalid = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(json!([
            { "name": "Ada", "topic": "Engines", "minutes": 20, "keynote": false },
            { "name": "", "topic": "Compilers", "minutes": 45, "keynote": true },
            { "name": "Linus", "topic": "Kernels", "minutes": 500, "keynote": false },
        ])))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(
        error_names(&invalid),
        ["speakers.1.name", "speakers.1.email", "speakers.2.minutes"]
    );
    assert_eq!(
        invalid.json()["errors"]["speakers.1.name"],
        json!(["The name field is required."])
    );
    assert_eq!(Meetup::query().count().await?, 0, "nothing is written");

    // The list's own rules, and an item that isn't an object.
    let nine = vec![json!({ "name": "Ada", "topic": "Engines", "minutes": 20 }); 9];
    let too_many = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(json!(nine)))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&too_many), ["speakers"]);
    let not_an_item = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(json!(["Ada"])))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&not_an_item), ["speakers.0"]);
    Ok(())
}

#[laravel::test]
async fn more_items_than_a_repeater_processes_are_a_413(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let items = |count: usize| json!(vec![json!({ "name": "Ada", "topic": "Engines", "minutes": 20 }); count]);
    let message = "The `speakers` field processes at most 500 items.";
    app.halogen()
        .store_raw::<MeetupResource>(meetup(items(501)))
        .acting_as(&admin)
        .header("accept", "application/json")
        .header("precognition", "true")
        .await
        .assert_status(413)
        .assert_json_path("message", message);

    // A save goes back to its form with the error, as any write that fails for the user does.
    let refused = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(items(501)))
        .acting_as(&admin)
        .from("/admin/meetups/create")
        .await;
    refused.assert_redirect_to("/admin/meetups/create");
    app.halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, message);
    assert_eq!(Meetup::query().count().await?, 0);

    // Five hundred items are processed, and only fail the list's `max_items`.
    let processed = app
        .halogen()
        .store_raw::<MeetupResource>(meetup(items(500)))
        .acting_as(&admin)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&processed), ["speakers"]);

    // A record that holds more than the repeater processes can't be opened through the form.
    let crowded = Meetup::create()
        .title("Crowded")
        .starts_at(civil::time(18, 0, 0, 0))
        .speakers(Json(vec![speaker("Ada"); 501]))
        .await?;
    app.halogen()
        .edit::<MeetupResource>(crowded.id)
        .acting_as(&admin)
        .await
        .assert_status(413);
    Ok(())
}
