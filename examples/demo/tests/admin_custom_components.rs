//! The host registry (T34.3): the demo's asset module, which the panel loads with the import map of
//! its shared modules; the meetup form's map picker, a host field with typed props; and the reports
//! page, which the host's React renders inside the panel's layout.

use app::admin::resources::MeetupResource;
use app::models::{Meetup, Post, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::json;

#[laravel::test]
async fn the_panel_loads_the_asset_module_with_its_shared_modules(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let html = app.get("/admin").acting_as(&admin).await.text();
    let map = html
        .find(r#"<script type="importmap">"#)
        .expect("the page has an import map");
    let script = html
        .find(r#"<script type="module""#)
        .expect("the page loads Halogen's script");
    assert!(map < script, "the import map precedes every module script: {html}");
    for specifier in [
        "\"react\":",
        "\"react/jsx-runtime\":",
        "\"react-dom\":",
        "\"@inertiajs/react\":",
        "\"@halogenhq/react\":",
        "\"@halogenhq/react/registry\":\"http://localhost/vendor/halogen/runtime/halogen-registry.js?id=",
    ] {
        assert!(html.contains(specifier), "the import map maps {specifier}: {html}");
    }
    assert!(html.contains(r#"<link rel="modulepreload" href="/build/halogen-extensions.js">"#));

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("panel.assetModules", ["/build/halogen-extensions.js"]);
    Ok(())
}

#[laravel::test]
async fn a_host_field_receives_its_typed_props(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let create = app.halogen().create::<MeetupResource>().acting_as(&admin).await;
    let page = create.assert_halogen();
    let picker = page.form_field("location");
    assert_eq!(picker["component"], "MapPicker");
    assert_eq!(picker["custom"], "field");
    assert_eq!(picker["label"], "Location");
    assert_eq!(picker["helperText"], "Where the meetup takes place.");
    assert_eq!(picker["props"], json!({ "center": [21.0285, 105.8542], "zoom": 13 }));
    Ok(())
}

#[laravel::test]
async fn a_host_field_round_trips_its_value(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let location = json!({ "lat": 10.7769, "lng": 106.7009 });

    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust Saigon")
                .set(Meetup::starts_at, civil::time(18, 0, 0, 0))
                .set(Meetup::location, Some(Json(location.clone()))),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust Saigon"))
        .await?
        .expect("created");
    assert_eq!(saved.location, Some(Json(location.clone())));

    app.halogen()
        .edit::<MeetupResource>(saved.id)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("record.location", &location);

    // Clearing the picker stores no location.
    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust Saigon", "starts_at": "18:00", "location": null }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(Meetup::find_or_fail(saved.id).await?.location, None);
    Ok(())
}

#[laravel::test]
async fn a_host_page_renders_its_component_with_its_props(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    create!(Post::factory() { published: true }).await?;
    create!(Post::factory() { published: false }).await?;
    create!(Post::factory() { published: false }).await?;

    app.get("/admin/reports")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen()
        .component("Reports")
        .equals("title", "Reports")
        .equals("props", json!({ "published": 1, "drafts": 2 }));
    Ok(())
}

#[laravel::test]
async fn a_host_page_has_a_sidebar_item_in_its_group(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("panel.navigation.1.label", "Content")
        .equals("panel.navigation.1.items.3.label", "Reports")
        .equals("panel.navigation.1.items.3.url", "/admin/reports")
        .equals("panel.navigation.1.items.3.icon", "chart-column");
    Ok(())
}

#[laravel::test]
async fn a_guest_is_sent_to_log_in(app: Application) -> laravel::Result<()> {
    app.get("/admin/reports").await.assert_redirect_to("/admin/login");
    Ok(())
}
