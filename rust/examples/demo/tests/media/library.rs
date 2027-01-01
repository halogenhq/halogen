//! The Media library at `/admin/media`, a resource over `MediaStore`: the editors browse the images by
//! name, size and date, rename them from their edit page under the version check, beside the saves of
//! the articles that show them, and delete the ones
//! that no article shows, the board browses them, and the writers and moderators get a `403`. An
//! editor's AI client lists them as she does.

use app::admin::resources::{MediaResource, PostResource};
use app::models::{Post, Role, User};
use app::stores::MediaFile;
use halogen::action::DeleteAction;
use halogen::ai::Tool;
use halogen::events::{RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, assert_write_event};
use halogen::{RecordAbility, Status};
use laravel::model::update;
use laravel::testing::prelude::*;
use laravel::{event, storage, task};
use serde_json::{Value, json};

use crate::store::{ROOM, STAGE, fill_the_folder};
use crate::support::{draft, forge, staff, version_tag};

/// The image names of the list's page, in its order.
fn names(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("records.data")
        .and_then(|records| records.as_array())
        .expect("the list's records")
        .iter()
        .map(|record| record["name"].as_str().expect("the image's name").to_owned())
        .collect()
}

/// The version that `image`'s edit page holds, as `editor` opens it.
async fn opened_version(app: &Application, editor: &User, image: &str) -> String {
    let forge = forge().await.expect("The Forge");
    app.halogen()
        .tenant(&forge)
        .edit::<MediaResource>(image)
        .acting_as_past_challenge(editor)
        .await
        .assert_ok()
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the edit page's record has a version")
}

#[laravel::test]
async fn the_photo_desk_weighs_the_files_that_its_search_finds(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let editor = staff(Role::Editor).await?;
    let slides = async |range: std::ops::Range<usize>| -> laravel::Result<()> {
        for i in range {
            local.put(&format!("posts/slide-{i:02}.PNG"), "slide").await?;
        }
        Ok(())
    };
    let list = async || {
        app.get("/admin/forge/media?search=SLIDE&per_page=25")
            .acting_as_past_challenge(&editor)
            .await
            .assert_ok()
            .assert_halogen()
    };

    // One page holds the three slides, which the footer weighs once.
    slides(0..3).await?;
    let whole = list().await;
    whole.equals("pageSummaries", Value::Null);
    whole
        .reload_only(&["allSummaries"])
        .await
        .equals("allSummaries", json!({ "size": { "sum": 15 } }));

    // The store pages 27 slides, so the footer weighs the first page's 25 alone, and none of the rest, which the
    // store sums up nowhere.
    slides(3..27).await?;
    let paged = list().await;
    paged.equals("pageSummaries", json!({ "size": { "sum": 125 } }));
    paged
        .reload_only(&["allSummaries"])
        .await
        .equals("allSummaries", Value::Null);
    Ok(())
}

#[laravel::test]
async fn editors_browse_the_images_by_name_size_and_date(app: Application) -> laravel::Result<()> {
    fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;

    let by_name = app
        .get("/admin/forge/media?sort=name")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .assert_halogen();
    by_name
        .component("Halogen/Resources/Index")
        .equals("records.total", 3)
        .equals("resource.table.columns.2.numeric.divideBy", 1000);
    assert_eq!(
        names(&by_name),
        ["hanoi-room-copy.jpg", "hanoi-room.jpg", "saigon-stage.jpg"],
        "the library lists the folder's images alone, without its notes, its hidden file or the covers"
    );
    by_name
        .resource::<MediaResource>()
        .assert_record_allowed(RecordAbility::Update, "hanoi-room.jpg")
        .assert_record_allowed(RecordAbility::Delete, "hanoi-room.jpg");

    // The largest first: the two copies of the room's photo tie on their size, and their names order them.
    let by_size = app
        .get("/admin/forge/media?sort=-size")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let larger = if ROOM.len() > STAGE.len() {
        ["hanoi-room-copy.jpg", "hanoi-room.jpg", "saigon-stage.jpg"]
    } else {
        ["saigon-stage.jpg", "hanoi-room-copy.jpg", "hanoi-room.jpg"]
    };
    assert_eq!(names(&by_size), larger);

    let found = app
        .get("/admin/forge/media?search=saigon")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(names(&found), ["saigon-stage.jpg"]);

    app.get("/admin/forge/media?sort=-modified_at")
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.total", 3);
    Ok(())
}

#[laravel::test]
async fn an_editor_renames_an_image_from_its_edit_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let events = event::fake();
    let version = opened_version(&app, &editor, "hanoi-room.jpg").await;

    app.halogen()
        .tenant(&forge)
        .update::<MediaResource>(
            "hanoi-room.jpg",
            FormData::new()
                .set(MediaFile::name, "hanoi-meetup-room.jpg".to_owned())
                .version(version),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    local.assert_missing("posts/hanoi-room.jpg").await;
    local.assert_contents("posts/hanoi-meetup-room.jpg", ROOM).await;
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.resource == "media"
            && event.key == "hanoi-meetup-room.jpg"
            && event
                .change("name")
                .is_some_and(|change| change.old == "hanoi-room.jpg")
    });

    // A name that another image holds is the form's error, and overwrites nothing.
    app.halogen()
        .tenant(&forge)
        .update::<MediaResource>(
            "hanoi-meetup-room.jpg",
            FormData::new().set(MediaFile::name, "saigon-stage.jpg".to_owned()),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_invalid(&["name"]);
    local.assert_contents("posts/saigon-stage.jpg", STAGE).await;
    Ok(())
}

/// Two editors give two images one name at once: one of them learns that it's taken, and both images stay.
#[laravel::test]
async fn two_renames_to_one_name_keep_both_images(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let rename = |image: &'static str| {
        app.halogen()
            .tenant(&forge)
            .update::<MediaResource>(image, FormData::new().set(MediaFile::name, "cover.jpg".to_owned()))
            .acting_as_past_challenge(&editor)
            .into_future()
    };

    let (room, stage) = task::join!(rename("hanoi-room.jpg"), rename("saigon-stage.jpg"));
    let (kept, content, refused) = if room.status().is_redirection() {
        ("posts/saigon-stage.jpg", (ROOM, STAGE), stage)
    } else {
        ("posts/hanoi-room.jpg", (STAGE, ROOM), room)
    };
    refused.assert_invalid(&["name"]);
    local.assert_contents("posts/cover.jpg", content.0).await;
    local.assert_contents(kept, content.1).await;
    Ok(())
}

#[laravel::test]
async fn the_activity_page_lists_a_rename_with_no_link_since_an_image_has_no_page(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let admin = staff(Role::Admin).await?;
    let version = opened_version(&app, &editor, "hanoi-room.jpg").await;
    app.halogen()
        .tenant(&forge)
        .update::<MediaResource>(
            "hanoi-room.jpg",
            FormData::new()
                .set(MediaFile::name, "hanoi-meetup-room.jpg".to_owned())
                .version(version),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let log = app
        .get("/admin/forge/activity?filter%5Bresource%5D%5B%5D=media")
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    log.equals("records.data.0.record_key", "hanoi-meetup-room.jpg");
    let entry = log
        .prop("records.data.0.id")
        .and_then(Value::as_str)
        .expect("the entry's id");
    log.equals(&format!("recordUrls.{entry}"), json!(null));
    Ok(())
}

#[laravel::test]
async fn a_rename_and_a_save_of_an_article_that_shows_the_image_never_overwrite_each_other(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let mut shown = draft(&writer, "The Hanoi meetup, in pictures").await?;
    let article = r#"<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-room.jpg">"#;
    update!(shown {
        content: Some(article.to_owned())
    })
    .await?;
    let shown = Post::find_or_fail(shown.id).await?;
    let image_version = opened_version(&app, &editor, "hanoi-room.jpg").await;
    let edit = app.halogen().tenant(&forge).edit_url::<PostResource>(shown.id);

    // The writer saves a new title, from the version his edit page opened, as the editor renames the
    // image. Whichever goes first, the other never writes over it: the rename follows the image into
    // the saved article, or the writer's save finds the article changed and writes nothing.
    let rename = app
        .halogen()
        .tenant(&forge)
        .update::<MediaResource>(
            "hanoi-room.jpg",
            FormData::new()
                .set(MediaFile::name, "hanoi-meetup-room.jpg".to_owned())
                .version(image_version),
        )
        .acting_as_past_challenge(&editor)
        .into_future();
    let save = app
        .halogen()
        .tenant(&forge)
        .update::<PostResource>(
            shown.id,
            FormData::new()
                .set(Post::title, "The Hanoi meetup, in twelve pictures")
                .set(Post::excerpt, shown.excerpt.clone())
                .set(Post::cover_licensed, shown.cover_licensed)
                .set(Post::content, shown.content.clone())
                .version(version_tag(shown.id, shown.lock_version)),
        )
        .acting_as_past_challenge(&writer)
        .from(&edit)
        .follow_redirects()
        .into_future();
    let (renamed, saved) = task::join!(rename, save);
    renamed.assert_redirect();
    let saved = saved.assert_halogen();
    let conflicted = saved.page().flash.get("conflict").is_some();

    let reloaded = Post::find_or_fail(shown.id).await?;
    assert_eq!(
        reloaded.content.as_deref(),
        Some(r#"<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-meetup-room.jpg">"#),
        "the article shows the image by its new name"
    );
    let expected = if conflicted {
        ("The Hanoi meetup, in pictures", shown.lock_version + 1)
    } else {
        ("The Hanoi meetup, in twelve pictures", shown.lock_version + 2)
    };
    assert_eq!((reloaded.title.as_str(), reloaded.lock_version), expected);
    Ok(())
}

#[laravel::test]
async fn a_rename_from_a_page_opened_before_the_image_changed_writes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let version = opened_version(&app, &editor, "hanoi-room.jpg").await;

    // A writer's save replaces the photo under its name while the editor's page is open.
    local.put("posts/hanoi-room.jpg", STAGE).await?;

    app.halogen()
        .tenant(&forge)
        .update::<MediaResource>(
            "hanoi-room.jpg",
            FormData::new()
                .set(MediaFile::name, "hanoi-meetup-room.jpg".to_owned())
                .version(version),
        )
        .acting_as_past_challenge(&editor)
        .from(&app.halogen().tenant(&forge).edit_url::<MediaResource>("hanoi-room.jpg"))
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .flash("conflict.theirs.name", "hanoi-room.jpg");
    local.assert_contents("posts/hanoi-room.jpg", STAGE).await;
    local.assert_missing("posts/hanoi-meetup-room.jpg").await;
    Ok(())
}

#[laravel::test]
async fn an_editor_deletes_an_image_that_no_article_shows(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let mut shown = draft(&writer, "The Hanoi meetup, in pictures").await?;
    let article = r#"<p>The room filled early.</p><img alt="The room" data-id="posts/hanoi-room.jpg">"#;
    update!(shown {
        content: Some(article.to_owned())
    })
    .await?;
    let events = event::fake();

    app.get("/admin/forge/media")
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .resource::<MediaResource>()
        .assert_record_forbidden(RecordAbility::Delete, "hanoi-room.jpg")
        .assert_record_allowed(RecordAbility::Delete, "hanoi-room-copy.jpg");

    app.halogen()
        .tenant(&forge)
        .call_action::<MediaResource, DeleteAction>("hanoi-room.jpg", ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    local.assert_exists("posts/hanoi-room.jpg").await;

    app.halogen()
        .tenant(&forge)
        .call_action::<MediaResource, DeleteAction>("hanoi-room-copy.jpg", ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    local.assert_missing("posts/hanoi-room-copy.jpg").await;
    assert_write_event::<RecordDeleted>(&events, |event| {
        event.resource == "media" && event.key == "hanoi-room-copy.jpg"
    });
    Ok(())
}

#[laravel::test]
async fn the_activity_page_lists_the_deletion_of_an_image_that_is_gone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    fill_the_folder().await?;
    let editor = staff(Role::Editor).await?;
    let admin = staff(Role::Admin).await?;
    app.halogen()
        .tenant(&forge)
        .call_action::<MediaResource, DeleteAction>("hanoi-room-copy.jpg", ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    let log = app
        .get("/admin/forge/activity?filter%5Bresource%5D%5B%5D=media&filter%5Bevent%5D%5B%5D=deleted")
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    log.equals("records.data.0.record_key", "hanoi-room-copy.jpg")
        .equals("records.data.0.entry.kind", "deleted");
    let entry = log
        .prop("records.data.0.id")
        .and_then(Value::as_str)
        .expect("the entry's id");
    log.equals(&format!("recordUrls.{entry}"), json!(null));
    Ok(())
}

#[laravel::test]
async fn the_board_browses_the_library_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    let viewer = staff(Role::Viewer).await?;

    app.get("/admin/forge/media")
        .acting_as_past_challenge(&viewer)
        .await
        .assert_ok()
        .assert_halogen()
        .resource::<MediaResource>()
        .assert_can_see_table_records(["hanoi-room.jpg", "saigon-stage.jpg"])
        .assert_record_forbidden(RecordAbility::Update, "hanoi-room.jpg")
        .assert_record_forbidden(RecordAbility::Delete, "hanoi-room.jpg");
    app.halogen()
        .tenant(&forge)
        .edit::<MediaResource>("hanoi-room.jpg")
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<MediaResource, DeleteAction>("saigon-stage.jpg", ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    local.assert_exists("posts/saigon-stage.jpg").await;
    Ok(())
}

#[laravel::test]
async fn writers_and_moderators_get_a_403(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let local = fill_the_folder().await?;
    for role in [Role::Author, Role::Contributor, Role::Moderator] {
        let member = staff(role).await?;
        app.get("/admin/forge/media")
            .acting_as_past_challenge(&member)
            .await
            .assert_forbidden();
        app.halogen()
            .tenant(&forge)
            .edit::<MediaResource>("hanoi-room.jpg")
            .acting_as_past_challenge(&member)
            .await
            .assert_forbidden();
        app.halogen()
            .tenant(&forge)
            .update::<MediaResource>(
                "hanoi-room.jpg",
                FormData::new().set(MediaFile::name, "mine.jpg".to_owned()),
            )
            .acting_as_past_challenge(&member)
            .from("/admin/forge")
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "The editors keep the articles' images");
        app.halogen()
            .tenant(&forge)
            .call_action::<MediaResource, DeleteAction>("hanoi-room.jpg", ())
            .acting_as_past_challenge(&member)
            .await
            .assert_forbidden();
    }
    local.assert_exists("posts/hanoi-room.jpg").await;
    local.assert_missing("posts/mine.jpg").await;
    Ok(())
}

#[laravel::test]
async fn an_editor_s_ai_client_lists_the_images(app: Application) -> laravel::Result<()> {
    fill_the_folder().await?;
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mcp = app.halogen().tenant(&forge).mcp(&editor);

    mcp.tool(Tool::DescribeResources, json!({ "resource": "media" }))
        .await
        .assert_ok()
        .assert_structured(json!({ "resources": [{ "resource": "media" }] }));
    let listed = mcp
        .tool(Tool::ListRecords, json!({ "resource": "media", "sort": "name" }))
        .await;
    listed.assert_ok();
    let page = listed.structured();
    let titles: Vec<&str> = page["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|record| record["title"].as_str())
        .collect();
    assert_eq!(titles, ["hanoi-room-copy.jpg", "hanoi-room.jpg", "saigon-stage.jpg"]);

    // A writer's client is refused as the writer is.
    let writer = staff(Role::Author).await?;
    app.halogen()
        .tenant(&forge)
        .mcp(&writer)
        .tool(Tool::ListRecords, json!({ "resource": "media" }))
        .await
        .assert_tool_error("forbidden");
    Ok(())
}
