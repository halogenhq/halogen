//! A record's media field: a save stores each upload in Spatie's collection, keeps the media that the value names in
//! its order, renames and crops them, deletes the rest, and leaves no file when it rolls back. Its check refuses
//! another record's media, its edit page's version leaves out the links, and its words read in English in a panel of
//! another locale. A
//! column reads a page's images with one query, and a private collection's files go out at links that expire.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use halogen::Status;
use halogen::action::ReplicateAction;
use halogen::testing::prelude::*;
use halogen::testing::{EntryName, FieldPath};
use halogen_media_library::MediaLibraryPlugin;
use halogen_media_library::spatie_medialibrary::Manipulation;
use laravel::Application;
use laravel::db;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

pub mod support;

use support::{Meetup, MeetupResource, REFUSED, User, ada, cam, configure, create, kept, media, meetup, panel, upload};

/// Uploads `names` for `field` of the create form, or of `meetup`'s edit form, in one session, with the response
/// whose cookies the save takes: the first's, which starts the session. An upload only reads the session, so the later
/// ones send no cookie.
async fn uploads(
    app: &Application,
    field: &'static str,
    meetup: Option<i64>,
    names: &[&str],
) -> (TestResponse, Vec<Value>) {
    let mut items = Vec::new();
    let mut session: Option<TestResponse> = None;
    for name in names {
        let (response, token) = upload(app, field, meetup, name, session.as_ref()).await;
        items.push(json!({ "upload": token, "name": name }));
        session.get_or_insert(response);
    }
    (session.expect("an upload"), items)
}

async fn create_with_photos(app: &Application, names: &[&str]) -> laravel::Result<Meetup> {
    let (session, photos) = uploads(app, "photos", None, names).await;
    app.halogen::<User>()
        .store_raw::<MeetupResource>(json!({ "title": "Rust meetup", "photos": photos, "scans": [] }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    Ok(Meetup::query()
        .order_by(Meetup::id.desc())
        .first()
        .await?
        .expect("the meetup"))
}

async fn files(disk: &str) -> laravel::Result<Vec<String>> {
    storage::disk(disk)?.all_files("").try_collect().await
}

#[laravel::test(app = create)]
async fn a_create_stores_each_upload_with_its_name_and_crop(app: Application) -> laravel::Result<()> {
    let (session, mut photos) = uploads(&app, "photos", None, &["stage.png", "crowd.png"]).await;
    photos[0]["name"] = json!("The stage");
    photos[1]["crop"] = json!({ "x": 2, "y": 2, "width": 16, "height": 12 });
    app.halogen::<User>()
        .store_raw::<MeetupResource>(json!({ "title": "Rust meetup", "photos": photos, "scans": [] }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    let meetup = Meetup::query().first().await?.expect("the meetup");
    let stored = media(&meetup, "photos").await?;
    let names: Vec<&str> = stored.iter().map(|media| media.name.as_str()).collect();
    assert_eq!(names, ["The stage", "crowd.png"]);
    assert_eq!(
        stored[1].manipulations["*"],
        [Manipulation::Crop {
            x: 2,
            y: 2,
            width: 16,
            height: 12
        }]
    );
    let public = storage::disk("public")?;
    for media in &stored {
        assert!(public.exists(&media.original_path).await?, "{}", media.original_path);
        assert!(media.has_generated_conversion("thumb"));
    }

    let page = app
        .halogen::<User>()
        .edit::<MeetupResource>(meetup.id)
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    page.equals("record.photos.0.uuid", stored[0].uuid.to_string()).equals(
        "record.photos.1.crop",
        json!({ "x": 2, "y": 2, "width": 16, "height": 12 }),
    );
    let url = page
        .prop("record.photos.0.url")
        .and_then(Value::as_str)
        .expect("a preview");
    assert!(url.ends_with("-thumb.jpg"), "{url}");
    Ok(())
}

#[laravel::test(app = create)]
async fn an_edit_reorders_renames_crops_and_deletes(app: Application) -> laravel::Result<()> {
    let meetup = create_with_photos(&app, &["stage.png", "crowd.png", "hall.png"]).await?;
    let [stage, crowd, hall] = <[_; 3]>::try_from(media(&meetup, "photos").await?).expect("three photos");
    let mut renamed = kept(&hall);
    renamed["name"] = json!("The hall");
    let mut cropped = kept(&stage);
    cropped["crop"] = json!({ "x": 0, "y": 0, "width": 10, "height": 10 });

    app.halogen::<User>()
        .update_raw::<MeetupResource>(
            meetup.id,
            json!({ "title": "Rust meetup", "photos": [renamed, cropped] }),
        )
        .acting_as(&ada())
        .await
        .assert_redirect();

    let stored = media(&meetup, "photos").await?;
    let order: Vec<_> = stored.iter().map(|media| (media.uuid, media.name.as_str())).collect();
    assert_eq!(order, [(hall.uuid, "The hall"), (stage.uuid, "stage.png")]);
    assert_eq!(
        stored[1].manipulations["*"],
        [Manipulation::Crop {
            x: 0,
            y: 0,
            width: 10,
            height: 10
        }]
    );
    assert!(!storage::disk("public")?.exists(&crowd.original_path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_media_that_isnt_the_records_is_the_fields_error_at_its_place(app: Application) -> laravel::Result<()> {
    let other = create_with_photos(&app, &["stage.png"]).await?;
    let foreign = kept(&media(&other, "photos").await?[0]);
    let panel = app.halogen::<User>();
    panel
        .store_raw::<MeetupResource>(json!({ "title": "Go meetup", "photos": [foreign], "scans": [] }))
        .acting_as(&ada())
        .await
        .assert_invalid(&["photos.0"]);

    let mine = meetup("Go meetup").await?;
    let taking = json!({ "title": "Go meetup", "photos": [foreign] });
    panel
        .update_raw::<MeetupResource>(mine.id, &taking)
        .precognitive()
        .acting_as(&ada())
        .await
        .assert_header("precognition", "true")
        .assert_invalid(&["photos.0"]);
    panel
        .update_raw::<MeetupResource>(mine.id, &taking)
        .acting_as(&ada())
        .await
        .assert_invalid(&["photos.0"]);
    assert!(media(&mine, "photos").await?.is_empty());
    assert_eq!(media(&other, "photos").await?.len(), 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_count_counts_the_kept_media_and_the_new_files(app: Application) -> laravel::Result<()> {
    let meetup = create_with_photos(&app, &["stage.png", "crowd.png"]).await?;
    let stored = media(&meetup, "photos").await?;
    let (session, new) = uploads(&app, "photos", Some(meetup.id), &["hall.png", "bar.png"]).await;
    let photos: Vec<Value> = stored.iter().map(kept).chain(new).collect();
    app.halogen::<User>()
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": "Rust meetup", "photos": photos }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_invalid_messages(&[("photos", "The gallery field holds at most 3 files.")]);
    assert_eq!(media(&meetup, "photos").await?.len(), 2);
    Ok(())
}

// The photos write their file, then the meetup's resource refuses the save, which rolls it back.
#[laravel::test(app = create)]
async fn a_save_that_rolls_back_leaves_no_file(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let (session, photos) = uploads(&app, "photos", Some(meetup.id), &["stage.png"]).await;
    let panel = app.halogen::<User>();
    panel
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": REFUSED, "photos": photos }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .from(&panel.edit_url::<MeetupResource>(meetup.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Refused.");

    assert!(media(&meetup, "photos").await?.is_empty());
    assert_eq!(files("public").await?, Vec::<String>::new());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_copy_has_copies_of_the_media(app: Application) -> laravel::Result<()> {
    let meetup = create_with_photos(&app, &["stage.png"]).await?;
    app.halogen::<User>()
        .call_action::<MeetupResource, ReplicateAction>(meetup.id, ())
        .acting_as(&ada())
        .await;

    let copy = Meetup::query()
        .order_by(Meetup::id.desc())
        .first()
        .await?
        .expect("the copy");
    assert_ne!(copy.id, meetup.id);
    let (original, copied) = (&media(&meetup, "photos").await?[0], &media(&copy, "photos").await?[0]);
    assert_eq!(copied.name, original.name);
    assert_ne!(copied.uuid, original.uuid);
    assert!(storage::disk("public")?.exists(&copied.original_path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_records_policy_decides_who_changes_its_media(app: Application) -> laravel::Result<()> {
    let meetup = create_with_photos(&app, &["stage.png"]).await?;
    app.halogen::<User>()
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": "Rust meetup", "photos": [] }))
        .acting_as(&cam())
        .await
        .assert_redirect();
    assert_eq!(
        media(&meetup, "photos").await?.len(),
        1,
        "the refused edit kept the photo"
    );
    Ok(())
}

#[laravel::test(app = create)]
async fn a_private_files_link_is_signed_and_expires(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let (session, scans) = uploads(&app, "scans", Some(meetup.id), &["ticket.png"]).await;
    app.halogen::<User>()
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": "Rust meetup", "scans": scans }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    let page = app
        .halogen::<User>()
        .edit::<MeetupResource>(meetup.id)
        .acting_as(&ada())
        .await
        .assert_halogen();
    let url = page
        .prop("record.scans.0.url")
        .and_then(Value::as_str)
        .expect("a link")
        .to_owned();
    assert!(
        url.contains("/media-library/files/") && url.contains("signature="),
        "{url}"
    );

    app.get(url.as_str()).await.assert_ok();
    app.get(url.replace("signature=", "signature=0").as_str())
        .await
        .assert_forbidden();
    app.travel(31.minutes());
    app.get(url.as_str()).await.assert_forbidden();
    Ok(())
}

// Each read signs the scan's link again, which the edit page's version leaves out.
#[laravel::test(app = create)]
async fn a_private_collections_edit_page_saves_after_its_links_change(app: Application) -> laravel::Result<()> {
    let meetup = meetup("Rust meetup").await?;
    let (session, scans) = uploads(&app, "scans", Some(meetup.id), &["ticket.png"]).await;
    let panel = app.halogen::<User>();
    panel
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": "Rust meetup", "scans": scans }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    let opened = || async {
        let page = panel
            .edit::<MeetupResource>(meetup.id)
            .acting_as(&ada())
            .await
            .assert_halogen();
        let read = |path| page.prop(path).cloned().expect(path);
        (read("record.scans.0.url"), read("record.$version"))
    };

    let (link, version) = opened().await;
    app.travel(1.minutes());
    let (later, same) = opened().await;
    assert_ne!(link, later, "the link is signed again");
    assert_eq!(version, same);

    let edit = panel.edit_url::<MeetupResource>(meetup.id);
    panel
        .update::<MeetupResource>(
            meetup.id,
            FormData::new()
                .set(Meetup::title, "Go meetup")
                .version(version.as_str().expect("the record's version")),
        )
        .acting_as(&ada())
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .missing_flash("conflict");
    assert_eq!(Meetup::find_or_fail(meetup.id).await?.title, "Go meetup");
    Ok(())
}

fn in_vietnamese() -> Application {
    configure(panel(MediaLibraryPlugin::default()).locale("vi".to_owned())).create()
}

fn in_french() -> Application {
    configure(
        panel(MediaLibraryPlugin::default())
            .translations("fr", r#"{ "actions.cancel": "Annuler" }"#)
            .locale("fr".to_owned()),
    )
    .create()
}

async fn drop_label(app: &Application) -> laravel::Result<Value> {
    let page = app
        .halogen::<User>()
        .create::<MeetupResource>()
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    let photos = page
        .resource::<MeetupResource>()
        .form_field(FieldPath::related_value("photos"))
        .clone();
    Ok(photos["props"]["labels"]["drop"].clone())
}

#[laravel::test(app = in_vietnamese)]
async fn a_panel_in_vietnamese_shows_the_fields_words_in_vietnamese(app: Application) -> laravel::Result<()> {
    assert_eq!(drop_label(&app).await?, "Thả các tệp vào đây, hoặc");
    Ok(())
}

#[laravel::test(app = in_vietnamese)]
async fn a_panel_in_vietnamese_names_the_field_by_its_label_in_its_limits_message(
    app: Application,
) -> laravel::Result<()> {
    let (session, photos) = uploads(&app, "photos", None, &["a.png", "b.png", "c.png", "d.png"]).await;
    app.halogen::<User>()
        .store_raw::<MeetupResource>(json!({ "title": "Rust meetup", "photos": photos, "scans": [] }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_invalid_messages(&[("photos", "Trường gallery chỉ chứa tối đa 3 tệp.")]);
    Ok(())
}

#[laravel::test(app = in_french)]
async fn a_panel_in_a_locale_that_the_plugin_lacks_shows_the_fields_words_in_english(
    app: Application,
) -> laravel::Result<()> {
    assert_eq!(drop_label(&app).await?, "Drop files here, or");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_image_column_reads_a_page_with_one_query(app: Application) -> laravel::Result<()> {
    let stage = create_with_photos(&app, &["stage.png"]).await?;
    let hall = create_with_photos(&app, &["hall.png"]).await?;
    let queries = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&queries);
    db::listen(move |query| {
        if query.sql.contains("media") {
            counted.fetch_add(1, Ordering::SeqCst);
        }
    });

    let page = app
        .halogen::<User>()
        .index::<MeetupResource>()
        .acting_as(&ada())
        .await
        .assert_halogen();
    queries.store(0, Ordering::SeqCst);
    page.reload_only(&["lazyStates"])
        .await
        .equals(&format!("lazyStates.{}.photos.0.name", stage.id), "stage.png")
        .equals(&format!("lazyStates.{}.photos.0.name", hall.id), "hall.png");
    assert_eq!(queries.load(Ordering::SeqCst), 1);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_view_page_shows_the_photos(app: Application) -> laravel::Result<()> {
    let meetup = create_with_photos(&app, &["stage.png"]).await?;
    app.halogen::<User>()
        .show::<MeetupResource>(meetup.id)
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.photos.0.name", "stage.png")
        .resource::<MeetupResource>()
        .assert_infolist_entry_exists(EntryName::related_value("photos"));
    Ok(())
}
