//! A field with `existing_media`: it offers the files that the collection takes to whoever may open the Media page, and
//! a save copies the chosen ones.

use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{Cluster, PolicyAbility, i18n::Label};
use halogen_media_library::spatie_medialibrary::{Manipulation, Media, MediaLibrary, MediaRecord, ModelRef};
use halogen_media_library::{MediaLibraryPlugin, MediaResource};
use laravel::Application;
use laravel::container::Inject;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

pub mod support;

use support::{Meetup, MeetupResource, REFUSED, User, ada, configure, create, dan, kept, media, meetup, panel, upload};

const GONE: &str = "The file is gone, or isn't one that you may choose.";

async fn library() -> laravel::Result<Inject<MediaLibrary>> {
    laravel::resolve::<MediaLibrary>().await
}

/// A photo of `meetup` that the field uploads, so that it has the collection's thumbnail.
async fn photo(app: &Application, meetup: &Meetup, name: &str) -> laravel::Result<Media> {
    let mut photos: Vec<Value> = media(meetup, "photos").await?.iter().map(kept).collect();
    let (session, token) = upload(app, "photos", Some(meetup.id), &format!("{name}.png"), None).await;
    photos.push(json!({ "upload": token, "name": name }));
    app.halogen::<User>()
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": meetup.title, "photos": photos }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    Ok(media(meetup, "photos").await?.pop().expect("the photo"))
}

/// A photo that is larger than the field takes, by its row.
async fn large(app: &Application, meetup: &Meetup) -> laravel::Result<Media> {
    let mut large = photo(app, meetup, "Large").await?;
    large.size = 65 * 1024;
    library().await?.save(&mut large).await?;
    Ok(large)
}

async fn notes(meetup: &Meetup) -> laravel::Result<Media> {
    let library = library().await?;
    Ok(library
        .add_media_from_bytes(&ModelRef::from_model(meetup)?, "notes.txt", "plain text")
        .to_media_collection("scans", None)
        .await?)
}

/// The item that copies the file of `media`.
fn copy_of(media: &Media, name: &str) -> Value {
    json!({ "existing": media.uuid.to_string(), "name": name })
}

async fn found(app: &Application, user: &User, field: &'static str, search: &str) -> Vec<Value> {
    app.halogen::<User>()
        .search(search)
        .options::<MeetupResource>(FieldPath::related_value(field))
        .acting_as(user)
        .await
        .assert_ok()
        .json()
        .as_array()
        .expect("options")
        .clone()
}

fn labels(options: &[Value]) -> Vec<&str> {
    options.iter().filter_map(|option| option["label"].as_str()).collect()
}

async fn save(app: &Application, user: &User, meetup: &Meetup, photos: Value) -> TestResponse {
    app.halogen::<User>()
        .update_raw::<MeetupResource>(meetup.id, json!({ "title": meetup.title, "photos": photos }))
        .acting_as(user)
        .await
}

async fn may_choose(app: &Application, user: &User, field: &'static str) -> Value {
    let page = app
        .halogen::<User>()
        .create::<MeetupResource>()
        .acting_as(user)
        .await
        .assert_ok()
        .assert_halogen();
    page.resource::<MeetupResource>()
        .form_field(FieldPath::related_value(field))["props"]["existing"]
        .clone()
}

#[laravel::test(app = create)]
async fn the_field_offers_the_files_that_the_collection_takes(app: Application) -> laravel::Result<()> {
    let harbour = meetup("Harbour night").await?;
    let boat = photo(&app, &harbour, "Boat").await?;
    let pier = photo(&app, &harbour, "Pier").await?;
    notes(&harbour).await?;
    let large = large(&app, &harbour).await?;

    assert_eq!(may_choose(&app, &ada(), "photos").await, json!(true));
    assert_eq!(may_choose(&app, &ada(), "scans").await, json!(false));

    let options = found(&app, &ada(), "photos", "").await;
    assert_eq!(labels(&options), ["Pier", "Boat"]);
    assert_eq!(options[1]["value"], json!(boat.uuid.to_string()));
    assert_eq!(options[1]["description"], json!("Boat.png"));
    let image = options[1]["image"].as_str().expect("an image");
    assert!(image.ends_with("-thumb.jpg"), "{image}");

    assert_eq!(labels(&found(&app, &ada(), "photos", "BOA").await), ["Boat"]);
    assert_eq!(
        labels(&found(&app, &ada(), "photos", "pier.p").await),
        ["Pier"],
        "by the file's name"
    );
    assert!(found(&app, &ada(), "photos", "%").await.is_empty());
    let (pier, large) = (pier.uuid.to_string(), large.uuid.to_string());
    let named = app
        .halogen::<User>()
        .query([
            ("values[]", pier.as_str()),
            ("values[]", large.as_str()),
            ("values[]", "boat"),
        ])
        .options::<MeetupResource>(FieldPath::related_value("photos"))
        .acting_as(&ada())
        .await;
    assert_eq!(labels(named.assert_ok().json().as_array().expect("options")), ["Pier"]);
    assert!(found(&app, &ada(), "scans", "").await.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn the_newest_files_come_first(app: Application) -> laravel::Result<()> {
    let boat = photo(&app, &meetup("Harbour night").await?, "Boat").await?;
    let row = MediaRecord::query().find(boat.id).await?.expect("the boat's row");
    for _ in 0..60 {
        let mut data = row.data.clone();
        data.uuid = uuid::Uuid::new_v4();
        data.name = "Boat again".to_owned();
        MediaRecord::create()
            .owner_kind(row.owner_kind.clone())
            .owner_id(row.owner_id.clone())
            .collection_name(row.collection_name.clone())
            .revision(row.revision)
            .data(data)
            .await?;
    }
    let options = found(&app, &ada(), "photos", "").await;
    assert_eq!(options.len(), 51, "one more than the window shows");
    assert!(!labels(&options).contains(&"Boat"));
    Ok(())
}

#[laravel::test(app = create)]
async fn who_may_not_open_the_media_page_chooses_none(app: Application) -> laravel::Result<()> {
    let (harbour, pier) = (meetup("Harbour night").await?, meetup("Pier day").await?);
    let boat = photo(&app, &harbour, "Boat").await?;
    assert_eq!(may_choose(&app, &dan(), "photos").await, json!(false));
    assert!(found(&app, &dan(), "photos", "").await.is_empty());
    save(&app, &dan(), &pier, json!([copy_of(&boat, "Boat")]))
        .await
        .assert_invalid_messages(&[("photos.0", GONE)]);
    assert!(media(&pier, "photos").await?.is_empty());
    Ok(())
}

fn without_the_page() -> Application {
    configure(panel(MediaLibraryPlugin::default().without_media_page())).create()
}

#[laravel::test(app = without_the_page)]
async fn a_panel_without_the_media_page_keeps_the_field_alone(app: Application) -> laravel::Result<()> {
    let harbour = meetup("Harbour night").await?;
    photo(&app, &harbour, "Boat").await?;
    assert_eq!(media(&harbour, "photos").await?.len(), 1);
    app.get("/admin/media-library")
        .acting_as(&ada())
        .await
        .assert_not_found();
    assert_eq!(may_choose(&app, &ada(), "photos").await, json!(false));
    assert!(found(&app, &ada(), "photos", "").await.is_empty());
    Ok(())
}

async fn grants_dan_the_media_page(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok((ability.name() == "MediaPolicy::view_any").then(|| user.id == dan().id))
}

fn granting() -> Application {
    configure(panel(MediaLibraryPlugin::default()).authorize_with(grants_dan_the_media_page)).create()
}

#[laravel::test(app = granting)]
async fn a_panels_grant_answers_who_chooses(app: Application) -> laravel::Result<()> {
    photo(&app, &meetup("Harbour night").await?, "Boat").await?;
    assert_eq!(labels(&found(&app, &dan(), "photos", "").await), ["Boat"]);
    assert!(found(&app, &ada(), "photos", "").await.is_empty());
    Ok(())
}

async fn refuses_view(_user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok((ability.name() == "MediaPolicy::view").then_some(false))
}

fn refusing_view() -> Application {
    configure(panel(MediaLibraryPlugin::default()).authorize_with(refuses_view)).create()
}

#[laravel::test(app = refusing_view)]
async fn a_hook_that_refuses_view_hides_no_file_on_the_page_or_in_the_window(app: Application) -> laravel::Result<()> {
    photo(&app, &meetup("Harbour night").await?, "Boat").await?;
    app.halogen::<User>()
        .index::<MediaResource<User>>()
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .equals("records.data.0.name", "Boat");
    assert_eq!(labels(&found(&app, &ada(), "photos", "").await), ["Boat"]);
    Ok(())
}

struct Events;

impl Cluster for Events {
    const SLUG: &'static str = "events";

    fn title() -> Label {
        "Events".into()
    }
}

fn in_a_cluster() -> Application {
    configure(panel(MediaLibraryPlugin::default().cluster::<Events>())).create()
}

#[laravel::test(app = in_a_cluster)]
async fn a_page_in_a_cluster_answers_who_chooses(app: Application) -> laravel::Result<()> {
    photo(&app, &meetup("Harbour night").await?, "Boat").await?;
    assert_eq!(labels(&found(&app, &ada(), "photos", "").await), ["Boat"]);
    assert!(found(&app, &dan(), "photos", "").await.is_empty());
    Ok(())
}

fn crop(width: u32, height: u32) -> [Manipulation; 1] {
    [Manipulation::Crop {
        x: 0,
        y: 0,
        width,
        height,
    }]
}

#[laravel::test(app = create)]
async fn a_save_copies_the_file(app: Application) -> laravel::Result<()> {
    let (harbour, pier) = (meetup("Harbour night").await?, meetup("Pier day").await?);
    let mut boat = photo(&app, &harbour, "Boat").await?;
    boat.custom_properties = json!({ "credit": "Lan" });
    library().await?.save(&mut boat).await?;
    let mut chosen = copy_of(&boat, "The boat");
    chosen["crop"] = json!({ "x": 0, "y": 0, "width": 12, "height": 6 });
    save(&app, &ada(), &pier, json!([chosen])).await.assert_redirect();

    let [copied] = <[_; 1]>::try_from(media(&pier, "photos").await?).expect("one photo");
    assert_eq!(
        (copied.name.as_str(), copied.file_name.as_str(), copied.order_column),
        ("The boat", "Boat.png", 1)
    );
    assert_ne!(copied.uuid, boat.uuid);
    assert_eq!(copied.custom_properties["credit"], json!("Lan"));
    assert_eq!(copied.manipulations["*"], crop(12, 6));
    assert!(copied.has_generated_conversion("thumb"));
    let source = &media(&harbour, "photos").await?[0];
    assert_eq!(source.name, "Boat");
    assert!(source.manipulations.is_empty());

    // A copy without a crop of its own keeps its source's.
    save(&app, &ada(), &pier, json!([kept(&copied), copy_of(&copied, "Again")]))
        .await
        .assert_redirect();
    let again = media(&pier, "photos").await?;
    assert_eq!(again.len(), 2);
    assert!(again[0].manipulations.is_empty());
    assert_eq!(again[1].manipulations["*"], crop(12, 6));

    library().await?.delete_media(boat.id).await?;
    assert!(storage::disk("public")?.exists(&copied.original_path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_file_that_the_field_doesnt_take_is_refused_at_its_place(app: Application) -> laravel::Result<()> {
    let (harbour, pier) = (meetup("Harbour night").await?, meetup("Pier day").await?);
    let boat = photo(&app, &harbour, "Boat").await?;
    let large = large(&app, &harbour).await?;
    let notes = notes(&harbour).await?;

    for (at, message, photos) in [
        (
            "photos.1",
            "The file is chosen twice.",
            json!([copy_of(&boat, "Boat"), copy_of(&boat, "Boat")]),
        ),
        (
            "photos.0",
            GONE,
            json!([{ "existing": uuid::Uuid::new_v4().to_string(), "name": "None" }]),
        ),
        ("photos.0", GONE, json!([{ "existing": "boat", "name": "None" }])),
        (
            "photos.0",
            "The collection doesn't take this type of file.",
            json!([copy_of(&notes, "Notes")]),
        ),
        (
            "photos.0",
            "The file is larger than the media library takes.",
            json!([copy_of(&large, "Large")]),
        ),
    ] {
        save(&app, &ada(), &pier, photos)
            .await
            .assert_invalid_messages(&[(at, message)]);
    }
    app.halogen::<User>()
        .update_raw::<MeetupResource>(
            pier.id,
            json!({ "title": pier.title, "scans": [copy_of(&boat, "Boat")] }),
        )
        .acting_as(&ada())
        .await
        .assert_invalid_messages(&[("scans.0", GONE)]);

    storage::disk("public")?.delete(&boat.original_path).await?;
    save(&app, &ada(), &pier, json!([copy_of(&boat, "Boat")]))
        .await
        .assert_invalid_messages(&[("photos.0", GONE)]);
    assert!(media(&pier, "photos").await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_takes_at_most_500_existing_files_in_one_field(app: Application) -> laravel::Result<()> {
    let (harbour, pier) = (meetup("Harbour night").await?, meetup("Pier day").await?);
    let boat = photo(&app, &harbour, "Boat").await?;
    for (count, at, message) in [
        (501, "scans", "Choose at most 500 existing files."),
        (500, "scans.0", GONE),
    ] {
        app.halogen::<User>()
            .update_raw::<MeetupResource>(
                pier.id,
                json!({ "title": pier.title, "scans": vec![copy_of(&boat, "Boat"); count] }),
            )
            .acting_as(&ada())
            .await
            .assert_invalid_messages(&[(at, message)]);
    }
    assert!(media(&pier, "scans").await?.is_empty());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_may_choose_the_file_that_it_takes_out(app: Application) -> laravel::Result<()> {
    let pier = meetup("Pier day").await?;
    let boat = photo(&app, &pier, "Boat").await?;
    save(&app, &ada(), &pier, json!([copy_of(&boat, "Boat again")]))
        .await
        .assert_redirect();
    let [copied] = <[_; 1]>::try_from(media(&pier, "photos").await?).expect("one photo");
    assert_eq!(copied.name, "Boat again");
    let public = storage::disk("public")?;
    assert!(public.exists(&copied.original_path).await?);
    assert!(!public.exists(&boat.original_path).await?);
    Ok(())
}

async fn files() -> laravel::Result<Vec<String>> {
    storage::disk("public")?.all_files("").try_collect().await
}

#[laravel::test(app = create)]
async fn a_save_that_rolls_back_leaves_no_copy(app: Application) -> laravel::Result<()> {
    let (harbour, pier) = (meetup("Harbour night").await?, meetup("Pier day").await?);
    let boat = photo(&app, &harbour, "Boat").await?;
    let mut before = files().await?;
    let panel = app.halogen::<User>();
    panel
        .update_raw::<MeetupResource>(pier.id, json!({ "title": REFUSED, "photos": [copy_of(&boat, "Boat")] }))
        .acting_as(&ada())
        .from(&panel.edit_url::<MeetupResource>(pier.id))
        .await;
    let mut after = files().await?;
    before.sort();
    after.sort();
    assert_eq!(before, after);
    assert!(media(&pier, "photos").await?.is_empty());
    Ok(())
}
