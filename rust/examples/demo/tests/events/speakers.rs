//! The Repeater, on a meetup's guest speakers: a JSON list of `Speaker`s, each item validated with
//! its own form's rules and conditions, headshots that upload inside an item, and the default cap on
//! the items a save processes.

use app::admin::resources::{IssueResource, MeetupResource};
use app::models::{Issue, IssueSection, Meetup, Role, Speaker, SponsorBlock};
use halogen::Status;
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::support::{error_names, forge, staff};
use crate::{ENDS_AT, STARTS_AT, input, saved};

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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .resource::<MeetupResource>();
    let speakers = create.form_field(Meetup::speakers);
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
    // An icon alone on a phone, so that the speaker's name keeps the item's header.
    assert_eq!(
        (
            &speakers["extraItemActions"][0]["label"],
            &speakers["extraItemActions"][0]["icon"],
            &speakers["extraItemActions"][0]["transform"]
        ),
        (
            &json!("Copy email"),
            &json!("mail"),
            &json!({ "type": "copy", "field": "email" })
        )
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
    assert_eq!(
        speakers["children"][4]["hiddenWhen"],
        json!({ "op": "eq", "field": "../kind", "value": "social" })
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let saved = saved("Rust Hanoi").await?;
    assert_eq!(saved.speakers.0, [keynote, speaker("Grace")]);

    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(saved.id)
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&too_many), ["speakers"]);
    let not_an_item = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!(["Linh"])))
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .precognitive()
        .await
        .assert_status(413)
        .assert_json_path("message", message);

    // A save goes back to its form with the error, as any write that fails for the user does.
    let refused = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(items(501)))
        .acting_as_past_challenge(&moderator)
        .from("/admin/forge/meetups/create")
        .await;
    refused.assert_redirect_to("/admin/forge/meetups/create");
    app.halogen()
        .tenant(&forge)
        .create::<MeetupResource>()
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .await;
    assert_eq!(error_names(&processed), ["speakers"]);

    // A record that holds more than the repeater processes can't be opened through the form.
    let crowded = create!(Meetup::factory() { title: "Crowded", speakers: Json(vec![speaker("Linh"); 501]) }).await?;
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(crowded.id)
        .acting_as_past_challenge(&moderator)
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
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("resource.infolist.components.14.component", "RepeatableEntry")
        .equals("resource.infolist.components.14.name", "speakers")
        .equals("resource.infolist.components.14.table.0.label", "Speaker")
        .equals("resource.infolist.components.14.table.3.hiddenHeaderLabel", true)
        .equals("resource.infolist.components.14.children.3.iconOnly", true)
        .equals("record.speakers.0.values.name", "Linh")
        .equals("record.speakers.0.values.keynote", true)
        .equals("record.speakers.1.values.name", "Grace")
        .equals("record.speakers.1.values.minutes", 30)
        // A row holds what its cells show, never the speaker's email.
        .missing("record.speakers.0.values.email");
    Ok(())
}

/// A portrait, which a headshot or a sponsor's logo takes.
fn portrait() -> Attachment {
    Attachment::fake_image("portrait.png", 64, 64)
}

#[laravel::test]
async fn a_speakers_headshot_uploads_inside_its_item(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let uploaded = app
        .halogen()
        .tenant(&forge)
        .upload::<MeetupResource>(FieldPath::item(Meetup::speakers, Speaker::headshot), portrait())
        .acting_as_past_challenge(&admin)
        .await;
    let headshot = uploaded.assert_upload_token();
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(speakers(json!([
            { "name": "Linh", "topic": "Engines", "minutes": 20, "keynote": false, "headshot": headshot },
            { "name": "Grace", "topic": "Compilers", "minutes": 45, "keynote": false, "headshot": null },
        ])))
        .acting_as_past_challenge(&admin)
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
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    let urls = edit.prop("fileUrls").expect("the files' URLs").clone();
    let url = urls["speakers.headshot"][path.as_str()]
        .as_str()
        .expect("the headshot's URL");
    assert!(url.ends_with(&path), "{url}");

    // A token uploaded for the items of another list, or a path the record doesn't hold, fills no
    // headshot.
    let logo = app
        .halogen()
        .tenant(&forge)
        .upload::<IssueResource>(
            FieldPath::block(Issue::sections, IssueSection::sponsor, SponsorBlock::logo),
            portrait(),
        )
        .acting_as_past_challenge(&admin)
        .await;
    for forged in [logo.assert_upload_token(), "speakers/someone-else.png".to_owned()] {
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
            .acting_as_past_challenge(&admin)
            .with_cookies_from(&logo)
            .header("accept", "application/json")
            .await;
        assert_eq!(error_names(&refused), ["speakers.1.headshot"], "{forged}");
    }
    assert_eq!(Meetup::find_or_fail(saved.id).await?.speakers.0[1].headshot, None);
    Ok(())
}
