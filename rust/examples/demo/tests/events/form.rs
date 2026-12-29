//! The meetup form: its choice, tag and date inputs, the conditions between its logistics, and the
//! stream key that never goes back to the browser.

use app::admin::actions::TestStream;
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role};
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
use crate::{input, meetup, saved};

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
        event
            .changes
            .contains(&FieldChange::new("stream_key", json!(MASKED), json!(MASKED)))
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
