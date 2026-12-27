//! The Media library plugin, the crate `halogen-media-library`: a meetup's photos are Spatie's media of the collection
//! `photos`, which the community team adds on the meetup, and which the editors keep on the Photos page of the Events
//! desk, across both titles. The crate's own tests cover the field, the thumbnails and the page in depth.

use app::admin::photos::plugin;
use app::admin::resources::MeetupResource;
use app::models::{Meetup, Role, User};
use halogen::action::ReplicateAction;
use halogen::testing::prelude::*;
use halogen::testing::{FieldPath, assert_plugin_conforms};
use halogen_media_library::spatie_medialibrary::{Media, MediaLibrary, ModelRef};
use halogen_media_library::{MediaResource, RenameInput, RenameMedia};
use halogen_react::React;
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{Masthead, forge, staff};
use crate::{input, meetup};

type PhotosPage = MediaResource<User>;

const STAGE: &[u8] = include_bytes!("../../../../../examples/forge/media/meetups/stage.jpg");

/// The seed's photo of a stage, added to `meetup` as the seed adds it.
async fn stage(meetup: &Meetup) -> laravel::Result<Media> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    Ok(library
        .add_media_from_bytes(&ModelRef::from_model(meetup)?, "stage.jpg", STAGE)
        .to_media_collection("photos", None)
        .await?)
}

#[test]
fn the_media_library_plugin_conforms() {
    assert_plugin_conforms::<User, React>(plugin());
}

#[laravel::test]
async fn the_community_team_adds_a_meetups_photos_which_its_page_and_the_list_show(
    app: Application,
) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let saved = meetup("Rust Hanoi").await?;
    let panel = app.halogen().tenant(&forge);
    let edit = panel.edit_url::<MeetupResource>(saved.id);

    let uploaded = panel
        .edit_upload::<MeetupResource>(
            saved.id,
            FieldPath::<Meetup>::related_value("photos"),
            Attachment::fake_image("crowd.png", 64, 48),
        )
        .acting_as_past_challenge(&moderator)
        .await;
    panel
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "Rust Hanoi",
                json!({ "photos": [{ "upload": uploaded.assert_upload_token(), "name": "The crowd" }] }),
            ),
        )
        .acting_as_past_challenge(&moderator)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect_to(&edit);

    panel
        .show::<MeetupResource>(saved.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.photos.0.name", "The crowd");
    let list = app
        .get("/admin/forge/meetups")
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen();
    list.reload_only(&["lazyStates"])
        .await
        .equals(&format!("lazyStates.{}.thumbnails.0.name", saved.id), "The crowd");
    Ok(())
}

#[laravel::test]
async fn the_editors_keep_the_photos_page_which_the_community_team_reads(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let stage = stage(&meetup("Rust Hanoi").await?).await?;

    for member in [&masthead.editor, &masthead.moderator] {
        app.get("/admin/forge/media-library")
            .acting_as_past_challenge(member)
            .await
            .assert_ok()
            .assert_halogen()
            .assert_count_table_records(1)
            .equals("records.data.0.name", "stage")
            .equals("records.data.0.owner", "Rust Hanoi")
            .equals("records.data.0.collection", "photos");
    }
    for member in [&masthead.author, &masthead.contributor, &masthead.viewer] {
        app.get("/admin/forge/media-library")
            .acting_as_past_challenge(member)
            .await
            .assert_forbidden();
    }

    let panel = app.halogen().tenant(&forge);
    let rename = || RenameInput {
        name: "Lan Phan on stage".into(),
    };
    panel
        .call_action::<PhotosPage, RenameMedia<User>>(stage.id, rename())
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_forbidden();
    panel
        .call_action::<PhotosPage, RenameMedia<User>>(stage.id, rename())
        .acting_as_past_challenge(&masthead.editor)
        .await;
    let library = laravel::resolve::<MediaLibrary>().await?;
    assert_eq!(library.find(stage.id).await?.name, "Lan Phan on stage");
    Ok(())
}

#[laravel::test]
async fn a_meetups_photos_stay_with_it_when_its_duplicated_as_next_months(app: Application) -> laravel::Result<()> {
    let _public = storage::fake("public")?;
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let march = meetup("Rust Hanoi").await?;
    stage(&march).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, ReplicateAction>(march.id, ())
        .acting_as_past_challenge(&moderator)
        .await;
    let april = Meetup::first_where(Meetup::id.ne(march.id)).await?.expect("the copy");
    let library = laravel::resolve::<MediaLibrary>().await?;
    let (kept, taken) = (
        library.get_media(&ModelRef::from_model(&march)?, "photos").await?,
        library.get_media(&ModelRef::from_model(&april)?, "photos").await?,
    );
    assert_eq!(
        (kept.len(), taken.len()),
        (1, 0),
        "this month's photo stays this month's"
    );
    Ok(())
}

#[laravel::test]
async fn the_meetups_form_loads_the_plugins_module_and_the_dashboard_doesnt(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = meetup("Rust Hanoi").await?;
    let files = r#"href="http://localhost/vendor/media-library-panel/"#;
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&editor).await.text();
    assert!(
        !dashboard.contains(files),
        "the dashboard, which shows no photos, loads the Media library plugin's module"
    );
    assert!(dashboard.contains(r#"<meta name="halogen-module-stylesheets" content="">"#));
    let edit = app.halogen().tenant(&forge).edit_url::<MeetupResource>(saved.id);
    let form = app.get(&edit).acting_as_past_challenge(&editor).await.text();
    assert!(form.contains(&format!(r#"<link rel="modulepreload" {files}media-library.js?id="#)));
    assert!(form.contains(&format!(r#"<link rel="stylesheet" {files}media-library.css?id="#)));
    Ok(())
}
