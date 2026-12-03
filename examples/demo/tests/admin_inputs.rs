//! The choice, tag, key-value, color and time inputs, and the groups, fieldsets and callouts that
//! lay a form out, on the demo's meetups.

use std::collections::BTreeMap;

use app::admin::resources::MeetupResource;
use app::models::{Meetup, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil;

async fn meetup(title: &str) -> laravel::Result<Meetup> {
    Ok(Meetup::first_where(Meetup::title.eq(title)).await?.expect("created"))
}

#[laravel::test]
async fn the_inputs_and_layouts_describe_themselves_to_the_page(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    let kind = create.form_field("kind");
    assert_eq!(kind["component"], "ToggleButtons");
    assert_eq!(kind["options"][1], json!({ "value": "workshop", "label": "Workshop" }));
    assert_eq!(kind["colors"], json!({ "social": "success", "workshop": "warning" }));
    assert_eq!(kind["icons"]["talk"], "presentation");
    assert_eq!((&kind["default"], &kind["grouped"]), (&json!("talk"), &json!(true)));
    let topics = create.form_field("topics");
    assert_eq!(topics["component"], "TagsInput");
    assert_eq!(topics["default"], json!([]));
    assert_eq!(topics["suggestions"], json!(["rust", "laravel", "react"]));
    assert_eq!(create.form_field("keywords")["separator"], ",");
    let details = create.form_field("details");
    assert_eq!(details["component"], "KeyValue");
    assert_eq!(
        (&details["default"], &details["keyLabel"]),
        (&json!({}), &json!("Detail"))
    );
    let color = create.form_field("color");
    assert_eq!(
        (&color["component"], &color["nullable"]),
        (&json!("ColorPicker"), &json!(true))
    );
    let starts = create.form_field("starts_at");
    assert_eq!(starts["component"], "TimePicker");
    assert_eq!(
        (&starts["required"], &starts["withoutSeconds"]),
        (&json!(true), &json!(true))
    );

    let components = create.prop("resource.form.components").expect("the form's components");
    let layouts: Vec<_> = components
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|component| component["component"].as_str())
        .filter(|name| ["Group", "Fieldset"].contains(name))
        .collect();
    assert_eq!(layouts, ["Group", "Fieldset", "Group"]);
    let online = &components[6];
    assert_eq!(online["visibleWhen"], json!({ "op": "isTrue", "field": "online" }));
    assert_eq!(online["children"][0]["component"], "Callout");
    assert_eq!(online["children"][0]["status"], "info");
    assert_eq!(online["children"][1]["visibleWhen"], online["visibleWhen"]);
    assert_eq!(components[4]["label"], "Discovery");
    Ok(())
}

#[laravel::test]
async fn each_input_writes_its_column_and_the_edit_page_shows_it_back(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Defaults")
                .set(Meetup::starts_at, civil::time(18, 30, 0, 0)),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let defaults = meetup("Defaults").await?;
    assert_eq!(defaults.kind, "talk");
    assert!(defaults.topics.0.is_empty() && defaults.details.0.is_empty());
    assert_eq!((defaults.color, defaults.keywords), (None, None));
    assert_eq!(defaults.starts_at, civil::time(18, 30, 0, 0));

    // A separated tags input sends a list, which its text column doesn't take as a value.
    app.halogen()
        .store_raw::<MeetupResource>(json!({
            "title": "RustConf",
            "kind": "workshop",
            "color": "#f59e0b",
            "topics": ["rust", "async"],
            "keywords": ["systems", "async rust"],
            "details": { "venue": "Hall A", "floor": "2" },
            "starts_at": "09:00",
            "ends_at": "17:30:15",
        }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let written = meetup("RustConf").await?;
    assert_eq!(written.kind, "workshop");
    assert_eq!(written.color.as_deref(), Some("#f59e0b"));
    assert_eq!(written.topics.0, ["rust", "async"]);
    assert_eq!(
        written.keywords.as_deref(),
        Some("systems,async rust"),
        "a text column joins the tags"
    );
    assert_eq!(
        written.details.0,
        BTreeMap::from([("floor".into(), "2".into()), ("venue".into(), "Hall A".into())])
    );
    assert_eq!(
        (written.starts_at, written.ends_at),
        (civil::time(9, 0, 0, 0), Some(civil::time(17, 30, 15, 0)))
    );

    app.halogen()
        .edit::<MeetupResource>(written.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.kind", "workshop")
        .equals("record.topics", json!(["rust", "async"]))
        .equals("record.keywords", json!(["systems", "async rust"]))
        .equals("record.details", json!({ "floor": "2", "venue": "Hall A" }))
        .equals("record.starts_at", "09:00:00");

    app.halogen()
        .update_raw::<MeetupResource>(
            written.id,
            json!({
                "title": "RustConf",
                "starts_at": "09:00",
                "color": null,
                "keywords": [],
                "details": {},
                "ends_at": null,
            }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", written.id));
    let cleared = Meetup::find_or_fail(written.id).await?;
    assert_eq!((cleared.color, cleared.keywords, cleared.ends_at), (None, None, None));
    assert!(cleared.details.0.is_empty());
    assert_eq!(
        cleared.topics.0,
        ["rust", "async"],
        "an update that leaves a field out keeps it"
    );
    Ok(())
}

#[laravel::test]
async fn each_input_rejects_what_its_column_doesnt_take(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Meetup")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0)),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = meetup("Meetup").await?;
    let edit = app.halogen().edit_url::<MeetupResource>(saved.id);
    let invalid = [
        (json!({ "kind": "party" }), "kind"),
        (json!({ "kind": null }), "kind"),
        (json!({ "color": "orange" }), "color"),
        (json!({ "color": "#f59e0" }), "color"),
        (json!({ "topics": "rust" }), "topics"),
        (json!({ "topics": [1] }), "topics"),
        (json!({ "details": { "floor": 2 } }), "details"),
        (json!({ "details": ["Hall A"] }), "details"),
        (json!({ "starts_at": "25:00" }), "starts_at"),
        (json!({ "starts_at": "6pm" }), "starts_at"),
        (json!({ "starts_at": null }), "starts_at"),
    ];
    for (mut input, name) in invalid {
        input["title"] = json!("Meetup");
        if name != "starts_at" {
            input["starts_at"] = json!("18:00");
        }
        let rejected = app
            .halogen()
            .update_raw::<MeetupResource>(saved.id, input.clone())
            .acting_as(&admin)
            .submitted_from(&edit)
            .await;
        rejected.assert_redirect_back_with_errors(&[name]);
        app.halogen()
            .edit::<MeetupResource>(saved.id)
            .acting_as(&admin)
            .with_cookies_from(&rejected)
            .await
            .assert_halogen()
            .has(&format!("errors.{name}"));
    }
    let unchanged = Meetup::find_or_fail(saved.id).await?;
    assert_eq!((unchanged.kind.as_str(), unchanged.color), ("talk", None));
    assert_eq!(unchanged.starts_at, civil::time(18, 0, 0, 0));

    app.halogen()
        .store::<MeetupResource>(FormData::new().set(Meetup::title, "No time"))
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["starts_at"]);
    Ok(())
}

#[laravel::test]
async fn a_group_that_its_condition_hides_writes_none_of_its_fields(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "In person")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::online, false)
                .set(Meetup::stream_url, "not a url"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(
        meetup("In person").await?.stream_url,
        None,
        "the hidden group's required field is neither validated nor written"
    );

    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Online")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::online, true),
        )
        .acting_as(&admin)
        .await
        .assert_unprocessable()
        .assert_invalid(&["stream_url"]);
    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Online")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::online, true)
                .set(Meetup::stream_url, "https://example.com/live"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    assert_eq!(
        meetup("Online").await?.stream_url.as_deref(),
        Some("https://example.com/live")
    );
    Ok(())
}
