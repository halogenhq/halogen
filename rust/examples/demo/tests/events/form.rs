//! The meetup form: its choice, tag and date inputs, the conditions between its logistics, and the
//! stream key that never goes back to the browser.

use app::admin::actions::TestStream;
use app::admin::resources::MeetupResource;
use app::models::{Audience, Level, Meetup, MeetupKind, Role};
use halogen::Status;
use halogen::events::{FieldChange, MASKED, RecordUpdated};
use halogen::testing::assert_write_event;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};
use crate::{STARTS_AT, input, meetup, saved};

#[laravel::test]
async fn test_stream_says_whether_an_online_meetups_stream_answers(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let stream = || {
        FormData::new()
            .set(Meetup::online, true)
            .set(Meetup::stream_url, "https://live.theforge.example/rust")
    };

    let http = client::fake().with("live.theforge.example/*", client::sequence().push(200).push(503));
    for status in ["success", "warning"] {
        app.halogen()
            .tenant(&forge)
            .call_form_action::<MeetupResource, TestStream>(stream())
            .acting_as_past_challenge(&moderator)
            .await
            .assert_json_path("notification.status", status);
    }
    http.assert_sent(|request| request.url() == "https://live.theforge.example/rust");

    app.halogen()
        .tenant(&forge)
        .call_form_action::<MeetupResource, TestStream>(FormData::new().set(Meetup::online, true))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_status(422);
    http.assert_sent_count(2);
    Ok(())
}

#[laravel::test]
async fn each_input_writes_its_column_and_the_edit_page_shows_it_back(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Defaults", json!({})))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let defaults = saved("Defaults").await?;
    assert_eq!((defaults.kind, defaults.level), (MeetupKind::Talk, Level::Open));
    assert_eq!(defaults.languages.0, ["vi"]);
    assert!(!defaults.online && !defaults.paid);
    assert!(defaults.hashtags.0.is_empty() && defaults.audiences.0.is_empty());
    assert_eq!(defaults.keywords, None);
    assert_eq!(defaults.starts_at.to_string(), STARTS_AT);

    // A separated tags input sends a list, which its text column joins.
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input(
            "RustConf Hanoi",
            json!({
                "kind": "workshop",
                "level": "advanced",
                "hashtags": ["rust", "async"],
                "keywords": ["systems", "async rust"],
                "languages": ["en", "vi"],
                "audiences": ["experts", "teams"],
                "ends_at": "2027-03-04T14:30:00Z",
                "registration_closes_at": "2027-03-03T17:00:00Z",
            }),
        ))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let written = saved("RustConf Hanoi").await?;
    assert_eq!((written.kind, written.level), (MeetupKind::Workshop, Level::Advanced));
    assert_eq!(written.hashtags.0, ["rust", "async"]);
    assert_eq!(written.keywords.as_deref(), Some("systems,async rust"));
    assert_eq!(written.languages.0, ["en", "vi"]);
    assert_eq!(written.audiences.0, [Audience::Experts, Audience::Teams]);
    assert_eq!(
        written.ends_at.map(|ends| ends.to_string()).as_deref(),
        Some("2027-03-04T14:30:00Z")
    );

    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(written.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .equals("record.kind", "workshop")
        .equals("record.hashtags", json!(["rust", "async"]))
        .equals("record.keywords", json!(["systems", "async rust"]))
        .equals("record.audiences", json!(["experts", "teams"]))
        .equals("record.starts_at", STARTS_AT);

    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(written.id, input("RustConf Hanoi", json!({ "keywords": [] })))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", written.id));
    let cleared = Meetup::find_or_fail(written.id).await?;
    assert_eq!(cleared.keywords, None);
    assert_eq!(
        cleared.hashtags.0,
        ["rust", "async"],
        "an update that leaves a field out keeps it"
    );
    Ok(())
}

#[laravel::test]
async fn each_input_rejects_what_its_column_doesnt_take(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let saved = meetup("Rust Hanoi").await?;
    let edit = app.halogen().tenant(&forge).edit_url::<MeetupResource>(saved.id);
    let invalid = [
        (json!({ "kind": "party" }), "kind"),
        (json!({ "kind": null }), "kind"),
        (json!({ "level": "masterclass" }), "level"),
        (json!({ "hashtags": "rust" }), "hashtags"),
        (json!({ "languages": [] }), "languages"),
        (json!({ "languages": ["vi", "en", "fr", "ja"] }), "languages"),
        (json!({ "languages": ["tlh"] }), "languages"),
        (json!({ "audiences": ["managers"] }), "audiences"),
        (json!({ "starts_at": "next Tuesday" }), "starts_at"),
        (json!({ "starts_at": null }), "starts_at"),
        (json!({ "ends_at": "2027-03-04T10:00:00Z" }), "ends_at"),
        (json!({ "ends_at": null }), "ends_at"),
        (json!({ "starts_at": "2027-03-04T11:10:00Z" }), "starts_at"),
        (
            json!({ "registration_closes_at": "2027-03-04T12:00:00Z" }),
            "registration_closes_at",
        ),
    ];
    for (fields, name) in invalid {
        let mut body = input("Rust Hanoi", fields.clone());
        if name == "starts_at" {
            body["starts_at"] = fields["starts_at"].clone();
        }
        let rejected = app
            .halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(saved.id, body)
            .acting_as_past_challenge(&moderator)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.halogen()
            .tenant(&forge)
            .edit::<MeetupResource>(saved.id)
            .acting_as_past_challenge(&moderator)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has(&format!("errors.{name}"));
    }
    let unchanged = Meetup::find_or_fail(saved.id).await?;
    assert_eq!((unchanged.kind, unchanged.level), (MeetupKind::Talk, Level::Open));
    assert_eq!(unchanged.starts_at, saved.starts_at);

    app.halogen()
        .tenant(&forge)
        .store::<MeetupResource>(FormData::new().set(Meetup::title, "No time"))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_unprocessable()
        .assert_invalid(&["starts_at"]);
    Ok(())
}

#[laravel::test]
async fn a_group_that_its_expression_hides_writes_none_of_its_fields(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input(
            "In person",
            json!({ "online": false, "stream_url": "not a url", "stream_key": "live_123" }),
        ))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let in_person = saved("In person").await?;
    assert_eq!(
        (in_person.stream_url, in_person.stream_key),
        (None, None),
        "the hidden group's fields are neither validated nor written"
    );

    // Streams are HTTPS links, which the error names by their validation attribute.
    for stream_url in [json!(null), json!("http://example.com/live")] {
        app.halogen()
            .tenant(&forge)
            .store_raw::<MeetupResource>(input("Online", json!({ "online": true, "stream_url": stream_url })))
            .acting_as_past_challenge(&moderator)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&["stream_url"]);
    }
    let insecure = app
        .halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input(
            "Online",
            json!({ "online": true, "stream_url": "http://example.com/live" }),
        ))
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .await;
    let message = insecure.json()["errors"]["stream_url"][0]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(message.contains("stream address"), "{message}");

    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input(
            "Online",
            json!({ "online": true, "stream_url": "https://live.theforge.example/rust", "stream_key": "live_123" }),
        ))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let online = saved("Online").await?;
    assert_eq!(online.stream_url.as_deref(), Some("https://live.theforge.example/rust"));
    assert_eq!(online.stream_key.as_deref(), Some("live_123"));
    Ok(())
}

#[laravel::test]
async fn a_price_is_only_for_paid_entry(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    for (price, invalid) in [
        (json!(null), "price"),
        (json!(5_000), "price"),
        (json!(15_500), "price"),
    ] {
        app.halogen()
            .tenant(&forge)
            .store_raw::<MeetupResource>(input("Workshop", json!({ "paid": true, "price": price })))
            .acting_as_past_challenge(&moderator)
            .header("accept", "application/json")
            .await
            .assert_unprocessable()
            .assert_invalid(&[invalid]);
    }
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Workshop", json!({ "paid": true, "price": 150_000 })))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("Workshop").await?.price, Some(150_000));

    // Free entry disables the price, which then sends nothing and writes nothing.
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Social", json!({ "paid": false, "price": 150_000 })))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(saved("Social").await?.price, None);
    Ok(())
}

#[laravel::test]
async fn sponsors_seats_fit_the_room(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Crowded", json!({ "capacity": 40, "reserved_seats": 41 })))
        .acting_as_past_challenge(&moderator)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["reserved_seats"]);
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Sponsored", json!({ "capacity": 40, "reserved_seats": 10 })))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let sponsored = saved("Sponsored").await?;
    assert_eq!((sponsored.capacity, sponsored.reserved_seats), (Some(40), 10));

    // An unlimited meetup keeps no seats, so the field is hidden and not compared.
    app.halogen()
        .tenant(&forge)
        .store_raw::<MeetupResource>(input("Open doors", json!({ "capacity": null, "reserved_seats": 10 })))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_contains("/edit");
    let open = saved("Open doors").await?;
    assert_eq!((open.capacity, open.reserved_seats), (None, 0));
    Ok(())
}

#[laravel::test]
async fn the_stream_key_never_reaches_the_browser(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let live = create!(Meetup::factory() {
        title: "Live",
        online: true,
        stream_url: "https://live.theforge.example/live",
        stream_key: "live_secret",
    })
    .await?;

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(live.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .resource::<MeetupResource>();
    assert_eq!(edit.form_field(Meetup::stream_key)["type"], "password");
    edit.has("record.stream_url").missing("record.stream_key");

    // A blank key keeps the secret, and a filled one replaces it.
    let update = |stream_key: &'static str| {
        app.halogen().tenant(&forge)
            .update_raw::<MeetupResource>(
                live.id,
                input(
                    "Live",
                    json!({ "online": true, "stream_url": "https://live.theforge.example/live", "stream_key": stream_key }),
                ),
            )
            .acting_as_past_challenge(&moderator)
    };
    update("")
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", live.id));
    assert_eq!(
        Meetup::find_or_fail(live.id).await?.stream_key.as_deref(),
        Some("live_secret")
    );

    let events = event::fake();
    update("live_rotated")
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/edit", live.id));
    assert_eq!(
        Meetup::find_or_fail(live.id).await?.stream_key.as_deref(),
        Some("live_rotated")
    );
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.changes.contains(&FieldChange {
            field: "stream_key".into(),
            label: None,
            old: json!(MASKED),
            new: json!(MASKED),
            ..FieldChange::default()
        })
    });
    Ok(())
}

#[laravel::test]
async fn the_community_team_organises_meetups_and_everyone_reads_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let author = staff(Role::Author).await?;
    let saved = meetup("Rust Hanoi").await?;
    let index = app.halogen().tenant(&forge).index_url::<MeetupResource>();
    for reader in [&viewer, &author] {
        app.halogen()
            .tenant(&forge)
            .index::<MeetupResource>()
            .acting_as_past_challenge(reader)
            .await
            .assert_halogen()
            .assert_can_see_table_records([saved.id]);
        app.halogen()
            .tenant(&forge)
            .create::<MeetupResource>()
            .acting_as_past_challenge(reader)
            .await
            .assert_forbidden();
        app.halogen()
            .tenant(&forge)
            .edit::<MeetupResource>(saved.id)
            .acting_as_past_challenge(reader)
            .await
            .assert_forbidden();
        let refused = app
            .halogen()
            .tenant(&forge)
            .update_raw::<MeetupResource>(saved.id, input("Theirs", json!({})))
            .acting_as_past_challenge(reader)
            .from(&index)
            .await;
        refused.assert_redirect_to(&index);
        app.halogen()
            .tenant(&forge)
            .index::<MeetupResource>()
            .acting_as_past_challenge(reader)
            .with_cookies_from(&refused)
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "The community team organises meetups");
    }
    assert_eq!(Meetup::find_or_fail(saved.id).await?.title, "Rust Hanoi");
    Ok(())
}
