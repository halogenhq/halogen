//! The Repeater, on a meetup's guest speakers: a JSON list of `Speaker`s, each item validated with
//! its own form's rules and conditions, GitHub accounts distinct across the items, headshots that
//! upload inside an item, and the default cap on the items a save processes.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, Speaker, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};
use crate::{ENDS_AT, STARTS_AT, error_names, input, saved};

fn speaker(name: &str) -> Speaker {
    Speaker {
        name: name.into(),
        topic: "Async Rust".into(),
        minutes: 30,
        email: None,
        keynote: false,
        github: None,
        headshot: None,
    }
}

fn speakers(items: Value) -> Value {
    input("Rust Hanoi", json!({ "speakers": items }))
}

#[laravel::test]
async fn a_repeater_describes_its_item_form_to_the_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&moderator)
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
        (&json!(true), &json!(true), &json!({ "default": 1, "md": 2 }))
    );
    assert!(
        speakers.get("reorderable").is_none(),
        "the organisers drag the speakers into their running order"
    );
    assert_eq!(speakers["itemNumbers"], json!(true));
    assert_eq!(
        (
            &speakers["extraItemActions"][0]["label"],
            &speakers["extraItemActions"][0]["transform"]
        ),
        (&json!("Copy email"), &json!({ "type": "copy", "field": "email" }))
    );
    let children: Vec<_> = speakers["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|child| child["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        children,
        ["name", "topic", "minutes", "github", "keynote", "email", "headshot"]
    );
    assert_eq!(speakers["children"][6]["component"], "FileUpload");
    assert_eq!(speakers["children"][3]["prefix"], "github.com/");
    assert_eq!(
        speakers["children"][5]["requiredWhen"],
        json!({ "op": "isTrue", "field": "keynote" })
    );
    Ok(())
}

#[laravel::test]
async fn a_repeater_writes_its_items_in_order_and_the_edit_page_shows_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let keynote = Speaker {
        email: Some("linh@example.com".into()),
        keynote: true,
        github: Some("linh-tran".into()),
        ..speaker("Linh")
    };
    app.halogen()
        .tenant(&forge)
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust Hanoi")
                .set(Meetup::starts_at, STARTS_AT.parse::<Timestamp>()?)
                .set(Meetup::ends_at, Some(ENDS_AT.parse::<Timestamp>()?))
                .set(Meetup::speakers, Json(vec![keynote.clone(), speaker("Grace")])),
        )
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let saved = saved("Rust Hanoi").await?;
    assert_eq!(saved.speakers.0, [keynote, speaker("Grace")]);

    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .equals("record.speakers.0.name", "Linh")
        .equals("record.speakers.0.github", "linh-tran")
        .equals("record.speakers.1.name", "Grace");

    // A reordered list, whose items send a key their form doesn't hold and a number as text.
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            speakers(json!([
                { "name": "Grace", "topic": "Compilers", "minutes": "45", "keynote": false, "admin": true },
                { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": true, "email": "linh@example.com" },
            ])),
        )
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", saved.id));
    let reordered = Meetup::find_or_fail(saved.id).await?.speakers.0;
    assert_eq!(
        reordered
            .iter()
            .map(|speaker| (speaker.name.as_str(), speaker.minutes))
            .collect::<Vec<_>>(),
        [("Grace", 45), ("Linh", 20)]
    );
    Ok(())
}

#[laravel::test]
async fn each_item_is_validated_on_its_own_and_its_errors_name_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let invalid = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!([
            { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false },
            { "name": "", "topic": "Compilers", "minutes": 45, "keynote": true },
            { "name": "Minh", "topic": "Kernels", "minutes": 500, "keynote": false, "github": "minh.nguyen" },
        ])))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(
        error_names(&invalid),
        [
            "speakers.1.name",
            "speakers.1.email",
            "speakers.2.minutes",
            "speakers.2.github"
        ]
    );
    assert_eq!(
        invalid.json()["errors"]["speakers.1.name"],
        json!(["The name field is required."])
    );
    assert_eq!(Meetup::query().count().await?, 0, "nothing is written");

    // The list's own rules, and an item that isn't an object.
    let nine = vec![json!({ "name": "Linh", "topic": "Engines", "minutes": 20 }); 9];
    let too_many = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!(nine)))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&too_many), ["speakers"]);
    let not_an_item = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!(["Linh"])))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&not_an_item), ["speakers.0"]);
    Ok(())
}

#[laravel::test]
async fn more_items_than_a_repeater_processes_are_a_413(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let items = |count: usize| {
        json!(vec![
            json!({ "name": "Linh", "topic": "Engines", "minutes": 20 });
            count
        ])
    };
    let message = "The `speakers` field processes at most 500 items.";
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(items(501)))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .header("precognition", "true")
        .await
        .assert_status(413)
        .assert_json_path("message", message);

    // A save goes back to its form with the error, as any write that fails for the user does.
    let refused = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(items(501)))
        .acting_as_staff(&moderator)
        .from("/admin/forge/meetups/create")
        .await;
    refused.assert_redirect_to("/admin/forge/meetups/create");
    app.halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_staff(&moderator)
        .with_cookies_from(&refused)
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, message);
    assert_eq!(Meetup::query().count().await?, 0);

    // Five hundred items are processed, and only fail the list's `max_items`.
    let processed = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(items(500)))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&processed), ["speakers"]);

    // A record that holds more than the repeater processes can't be opened through the form.
    let crowded = create!(Meetup::factory() { title: "Crowded", speakers: Json(vec![speaker("Linh"); 501]) }).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(crowded.id)
        .acting_as_staff(&moderator)
        .await
        .assert_status(413);
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_speakers_as_a_running_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let keynote = Speaker {
        keynote: true,
        email: Some("linh@example.com".into()),
        ..speaker("Linh")
    };
    let meetup = create!(Meetup::factory() { speakers: Json(vec![keynote, speaker("Grace")]) }).await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<MeetupResource>(meetup.id)
        .acting_as_staff(&moderator)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("resource.infolist.components.9.component", "RepeatableEntry")
        .equals("resource.infolist.components.9.name", "speakers")
        .equals("resource.infolist.components.9.table.0.label", "Speaker")
        .equals("resource.infolist.components.9.table.3.hiddenHeaderLabel", true)
        .equals("resource.infolist.components.9.children.3.iconOnly", true)
        .equals("record.speakers.0.values.name", "Linh")
        .equals("record.speakers.0.values.keynote", true)
        .equals("record.speakers.1.values.name", "Grace")
        .equals("record.speakers.1.values.minutes", 30)
        // A row holds what its cells show, never the speaker's email.
        .missing("record.speakers.0.values.email");
    Ok(())
}

#[laravel::test]
async fn two_speakers_can_not_share_a_github_account(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let invalid = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!([
            { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "github": "linh-tran" },
            { "name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "github": null },
            { "name": "Minh", "topic": "Kernels", "minutes": 30, "keynote": false, "github": "" },
            { "name": "Lan", "topic": "Parsers", "minutes": 30, "keynote": false, "github": "linh-tran" },
        ])))
        .acting_as_staff(&moderator)
        .header("accept", "application/json")
        .await;
    // The later speaker holds the duplicate; speakers without an account don't count.
    assert_eq!(error_names(&invalid), ["speakers.3.github"]);
    assert_eq!(
        invalid.json()["errors"]["speakers.3.github"],
        json!(["The GitHub account field has a duplicate value."])
    );
    assert_eq!(Meetup::query().count().await?, 0, "nothing is written");
    Ok(())
}

/// Uploads a portrait for the file field at `field` of `resource`'s create form, as `user`.
async fn portrait(app: &Application, user: &User, resource: &str, field: &str) -> TestResponse {
    let uploaded = app
        .post("/admin/forge/uploads")
        .acting_as_staff(user)
        .header("accept", "application/json")
        .form([("resource", resource), ("field", field)])
        .attach("file", Attachment::fake_image("portrait.png", 64, 64))
        .await;
    uploaded.assert_ok();
    uploaded
}

fn token(upload: &TestResponse) -> String {
    upload.json()["token"].as_str().expect("the upload's token").to_owned()
}

#[laravel::test]
async fn a_speakers_headshot_uploads_inside_its_item(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let uploaded = portrait(&app, &admin, "meetups", "speakers.headshot").await;
    let headshot = token(&uploaded);
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!([
            { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "headshot": headshot },
            { "name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "headshot": null },
        ])))
        .acting_as_staff(&admin)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_contains("/edit");
    let saved = saved("Rust Hanoi").await?;
    let path = saved.speakers.0[0].headshot.clone().expect("Linh's headshot");
    assert!(path.starts_with("speakers/") && path.ends_with(".png"), "{path}");
    public.assert_exists(&path).await;
    assert_eq!(saved.speakers.0[1].headshot, None);

    // The edit page previews it from its public URL, under the item field's path.
    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    let urls = edit.prop("fileUrls").expect("the files' URLs").clone();
    let url = urls["speakers.headshot"][path.as_str()]
        .as_str()
        .expect("the headshot's URL");
    assert!(url.ends_with(&path), "{url}");

    // A token uploaded for the items of another list, or a path the record doesn't hold, fills no
    // headshot.
    let logo = portrait(&app, &admin, "issues", "sections.sponsor.logo").await;
    for forged in [token(&logo), "speakers/someone-else.png".to_owned()] {
        let refused = app
            .halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(
                saved.id,
                speakers(json!([
                    { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "headshot": path },
                    { "name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "headshot": forged },
                ])),
            )
            .acting_as_staff(&admin)
            .with_cookies_from(&logo)
            .header("accept", "application/json")
            .await;
        assert_eq!(error_names(&refused), ["speakers.1.headshot"], "{forged}");
    }
    assert_eq!(Meetup::find_or_fail(saved.id).await?.speakers.0[1].headshot, None);
    Ok(())
}
