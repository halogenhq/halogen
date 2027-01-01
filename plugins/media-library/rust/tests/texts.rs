//! The texts of a media: the field writes the declared ones over Spatie's custom properties and leaves the rest alone,
//! asks for a required one of every image that isn't decorative, keeps one for each content language, and tells the
//! activity log and the edit page's version of a change. The Media page edits, searches and filters by them.

use halogen::entries::{ImageEntry, Infolist};
use halogen::events::RecordUpdated;
use halogen::form::{Form, RelatedValue, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{AnyPanel, Panel, Plugin};
use halogen_media_library::spatie_medialibrary::{Collection, Media, MediaLibrary, MediaRecord, ModelRef};
use halogen_media_library::{
    EditMedia, EditMediaInput, MediaCollection, MediaLibraryPlugin, MediaProperty, MediaResource, MediaTextsValue,
    MediaUpload,
};
use laravel::Application;
use laravel::event;
use laravel::http::client::Attachment;
use laravel::model::model;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::{Map, Value, json};

pub mod support;

use support::{User, ada, configure, create, kept, panel, upload};

/// An album, whose photos have texts of one language and whose slides have an alternative text in each.
#[model]
pub struct Album {
    pub id: i64,
    pub title: String,
}

pub struct AlbumPolicy;

impl AlbumPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _album: &Album) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _album: &Album) -> bool {
        true
    }

    pub fn delete(_user: &User, _album: &Album) -> bool {
        false
    }
}

fn photos() -> MediaCollection<Album> {
    MediaCollection::new(Collection::new("photos"))
        .image_editor()
        .existing_media()
        .properties([
            MediaProperty::alternative_text()
                .required()
                .helper_text("Say what the photo shows."),
            MediaProperty::caption(),
            MediaProperty::credit(),
            MediaProperty::new("licence").max_length(10),
        ])
}

fn slides() -> MediaCollection<Album> {
    MediaCollection::new(Collection::new("slides")).properties([
        MediaProperty::alternative_text().translatable().required(),
        MediaProperty::credit().key("photographer"),
    ])
}

#[halogen::resource(model = Album, policy = AlbumPolicy, user = User, record_title_attribute = Album::title)]
impl halogen::ResourceHooks for AlbumResource {
    fn form(form: Form<Album>) -> Form<Album> {
        form.components((
            TextInput::new(Album::title).required(),
            MediaUpload::related("photos", photos()),
            MediaUpload::related("slides", slides()),
        ))
    }

    fn table(table: Table<Album>) -> Table<Album> {
        table.columns([TextColumn::new(Album::title)])
    }

    fn infolist(infolist: Infolist<Album>) -> Infolist<Album> {
        infolist.components((
            ImageEntry::related::<MediaCollection<Album>>("photos"),
            ImageEntry::related::<MediaCollection<Album>>("slides"),
        ))
    }
}

fn albums() -> Panel<User> {
    panel(MediaLibraryPlugin::default().properties([
        MediaProperty::alternative_text().translatable(),
        MediaProperty::credit(),
    ]))
    .content_locale("en", "English")
    .content_locale("vi", "Vietnamese")
    .resource::<AlbumResource>()
}

fn gallery() -> Application {
    configure(albums()).create()
}

// A PNG image of one transparent pixel.
const PIXEL: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49,
    0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00, 0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00,
    0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

async fn album() -> laravel::Result<Album> {
    Album::create().title("Harbour night".to_owned()).await
}

/// A media of `album` with the custom `properties`, added as an application's own code adds one.
async fn stored(album: &Album, collection: &str, name: &str, properties: Value) -> laravel::Result<Media> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    Ok(library
        .add_media_from_bytes(
            &ModelRef::from_model(album)?,
            format!("{}.png", name.to_lowercase()),
            PIXEL,
        )
        .using_name(name)
        .with_custom_properties(properties)
        .to_media_collection(collection, None)
        .await?)
}

async fn properties(media: &Media) -> laravel::Result<Value> {
    Ok(laravel::resolve::<MediaLibrary>()
        .await?
        .find(media.id)
        .await?
        .custom_properties)
}

/// The value of a kept media with `changes`.
fn with(media: &Media, changes: Value) -> Value {
    let mut item = kept(media);
    let changes = changes.as_object().expect("an object").clone();
    item.as_object_mut().expect("an object").extend(changes);
    item
}

async fn save(app: &Application, album: &Album, field: &str, item: Value) -> TestResponse {
    let mut input = json!({ "title": album.title });
    input[field] = json!([item]);
    app.halogen::<User>()
        .update_raw::<AlbumResource>(album.id, input)
        .acting_as(&ada())
        .await
}

async fn refused(app: &Application, album: &Album, field: &str, item: Value, problem: &str) {
    let at = format!("{field}.0");
    save(app, album, field, item)
        .await
        .assert_invalid_messages(&[(at.as_str(), problem)]);
}

async fn loaded(app: &Application, album: &Album, path: &str) -> Option<Value> {
    app.halogen::<User>()
        .edit::<AlbumResource>(album.id)
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .prop(path)
        .cloned()
}

async fn shown(app: &Application, album: &Album, path: &str) -> Option<Value> {
    app.halogen::<User>()
        .show::<AlbumResource>(album.id)
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen()
        .prop(path)
        .cloned()
}

#[laravel::test(app = gallery)]
async fn a_new_file_gets_its_texts(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let uploaded = app
        .halogen::<User>()
        .edit_upload::<AlbumResource>(
            album.id,
            FieldPath::related_value("photos"),
            Attachment::fake_image("boat.png", 32, 24),
        )
        .acting_as(&ada())
        .await;
    let photo = json!({
        "upload": uploaded.assert_upload_token(),
        "name": "Boat",
        "properties": { "alt": " A red boat ", "caption": "", "credit": "Lan Phan", "owner": "nobody" },
    });
    app.halogen::<User>()
        .update_raw::<AlbumResource>(album.id, json!({ "title": album.title, "photos": [photo] }))
        .acting_as(&ada())
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();

    let boat = MediaRecord::query().first().await?.expect("the photo").data;
    assert_eq!(
        boat.custom_properties,
        json!({ "alt": "A red boat", "credit": "Lan Phan" })
    );
    assert_eq!(
        loaded(&app, &album, "record.photos.0.properties").await,
        Some(json!({ "alt": "A red boat", "caption": null, "credit": "Lan Phan", "licence": null }))
    );
    assert_eq!(
        loaded(&app, &album, "record.photos.0.decorative").await,
        Some(json!(false))
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn the_field_knows_its_texts_and_the_panels_languages(app: Application) -> laravel::Result<()> {
    let page = app
        .halogen::<User>()
        .create::<AlbumResource>()
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    let page = page.resource::<AlbumResource>();
    let photos = &page.form_field(FieldPath::related_value("photos"))["props"];
    let keys: Vec<_> = photos["properties"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| &one["key"])
        .collect();
    assert_eq!(keys, ["alt", "caption", "credit", "licence"]);
    assert_eq!(
        photos["properties"][0],
        json!({
            "key": "alt",
            "label": "Alternative text",
            "helperText": "Say what the photo shows.",
            "multiline": false,
            "maxLength": 255,
            "required": true,
            "translatable": false,
            "decorative": true,
        })
    );
    assert_eq!(photos["languages"], json!([]));
    let slides = &page.form_field(FieldPath::related_value("slides"))["props"];
    assert_eq!(
        slides["languages"],
        json!([{ "code": "en", "label": "English" }, { "code": "vi", "label": "Vietnamese" }])
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_write_keeps_what_it_leaves_out_and_what_the_field_doesnt_declare(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let before = json!({ "alt": "A red boat", "credit": "Lan", "focus": { "x": 1 } });
    let boat = stored(&album, "photos", "Boat", before.clone()).await?;
    save(&app, &album, "photos", kept(&boat)).await.assert_redirect();
    assert_eq!(properties(&boat).await?, before);
    assert_eq!(loaded(&app, &album, "record.photos.0.properties.focus").await, None);

    let changes = json!({ "properties": { "credit": null, "caption": "At the pier\nin May", "focus": "x" } });
    save(&app, &album, "photos", with(&boat, changes))
        .await
        .assert_redirect();
    assert_eq!(
        properties(&boat).await?,
        json!({ "alt": "A red boat", "caption": "At the pier\nin May", "focus": { "x": 1 } })
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_required_text_is_asked_of_every_image_that_isnt_decorative(app: Application) -> laravel::Result<()> {
    const MISSING: &str = "Alternative text of Boat is required.";
    let album = album().await?;
    let boat = stored(&album, "photos", "Boat", json!({})).await?;
    refused(&app, &album, "photos", kept(&boat), MISSING).await;

    let decorative = json!({ "properties": { "alt": null }, "decorative": true });
    save(&app, &album, "photos", with(&boat, decorative))
        .await
        .assert_redirect();
    assert_eq!(properties(&boat).await?, json!({ "alt": "" }));
    save(&app, &album, "photos", kept(&boat)).await.assert_redirect();
    assert_eq!(
        loaded(&app, &album, "record.photos.0.decorative").await,
        Some(json!(true))
    );
    assert_eq!(shown(&app, &album, "record.photos.0.name").await, Some(json!("")));

    let described = with(&boat, json!({ "decorative": false }));
    refused(&app, &album, "photos", described, MISSING).await;
    Ok(())
}

#[laravel::test(app = gallery)]
async fn another_file_than_an_image_has_no_alternative_text(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let library = laravel::resolve::<MediaLibrary>().await?;
    let notes = library
        .add_media_from_bytes(&ModelRef::from_model(&album)?, "notes.txt", "Bring rope.")
        .to_media_collection("photos", None)
        .await?;
    save(&app, &album, "photos", kept(&notes)).await.assert_redirect();
    assert_eq!(
        loaded(&app, &album, "record.photos.0.properties").await,
        Some(json!({ "caption": null, "credit": null, "licence": null }))
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_text_that_the_field_doesnt_take_is_refused_at_its_place(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let long = "longer than the field takes";
    let boat = stored(
        &album,
        "photos",
        "Boat",
        json!({ "alt": "A red boat", "licence": long }),
    )
    .await?;
    let texts = |texts: Value| with(&boat, json!({ "properties": texts }));
    refused(
        &app,
        &album,
        "photos",
        texts(json!({ "alt": "a".repeat(256) })),
        "Alternative text of Boat is longer than 255 characters.",
    )
    .await;
    refused(
        &app,
        &album,
        "photos",
        texts(json!({ "alt": { "en": "A boat" } })),
        "The media's texts aren't valid.",
    )
    .await;
    save(&app, &album, "photos", texts(json!({ "licence": long })))
        .await
        .assert_redirect();
    refused(
        &app,
        &album,
        "photos",
        texts(json!({ "licence": "longer still" })),
        "Licence of Boat is longer than 10 characters.",
    )
    .await;
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_property_in_another_shape_is_left_alone(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let shape = json!({ "alt": { "text": "A boat" }, "credit": "Lan" });
    let boat = stored(&album, "photos", "Boat", shape.clone()).await?;
    assert_eq!(
        loaded(&app, &album, "record.photos.0.properties").await,
        Some(json!({ "caption": null, "credit": "Lan", "licence": null }))
    );
    let changes = json!({ "properties": { "alt": "Mine", "credit": "Lan" }, "decorative": true });
    save(&app, &album, "photos", with(&boat, changes))
        .await
        .assert_redirect();
    assert_eq!(properties(&boat).await?, shape);
    assert_eq!(shown(&app, &album, "record.photos.0.name").await, Some(json!("Boat")));
    assert_eq!(shown(&app, &album, "record.photos.0.caption").await, Some(json!("Lan")));
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_translatable_text_has_one_in_each_content_language(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let slide = stored(&album, "slides", "Boat", json!({ "alt": "A red boat" })).await?;
    assert_eq!(
        loaded(&app, &album, "record.slides.0.properties").await,
        Some(json!({ "alt": { "en": "A red boat", "vi": null }, "photographer": null }))
    );

    let changes = json!({ "properties": { "alt": { "vi": "Thuyền đỏ", "fr": "Un bateau" } } });
    save(&app, &album, "slides", with(&slide, changes))
        .await
        .assert_redirect();
    let texts = json!({ "alt": { "en": "A red boat", "vi": "Thuyền đỏ" } });
    assert_eq!(properties(&slide).await?, texts);
    assert_eq!(
        shown(&app, &album, "record.slides.0.name").await,
        Some(json!("A red boat"))
    );

    let blank = with(&slide, json!({ "properties": { "alt": { "en": null } } }));
    refused(
        &app,
        &album,
        "slides",
        blank,
        "Alternative text (English) of Boat is required.",
    )
    .await;
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_write_keeps_the_text_of_a_language_that_the_panel_doesnt_have(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let texts = json!({ "alt": { "en": "A red boat", "fr": "Un bateau" } });
    let slide = stored(&album, "slides", "Boat", texts).await?;
    let changes = json!({ "properties": { "alt": { "en": "A boat", "vi": null }, "photographer": "Lan" } });
    save(&app, &album, "slides", with(&slide, changes))
        .await
        .assert_redirect();
    assert_eq!(
        properties(&slide).await?,
        json!({ "alt": { "en": "A boat", "fr": "Un bateau" }, "photographer": "Lan" })
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_change_says_which_text_or_crop_changed(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let boat = stored(&album, "photos", "Boat", json!({ "alt": "A red boat" })).await?;
    let steps = [
        (
            json!({ "properties": { "credit": "Lan Phan" } }),
            "Boat",
            "Boat (Credit: Lan Phan)",
        ),
        (
            json!({ "decorative": true }),
            "Boat (Alternative text: A red boat)",
            "Boat (Alternative text: Decorative image)",
        ),
        (
            json!({ "crop": { "x": 5, "y": 6, "width": 20, "height": 10 } }),
            "Boat",
            "Boat (Cropped: 20 × 10, 5, 6)",
        ),
    ];
    let events = event::fake();
    for (place, (changes, old, new)) in steps.into_iter().enumerate() {
        save(&app, &album, "photos", with(&boat, changes))
            .await
            .assert_redirect();
        let updated = events.dispatched::<RecordUpdated>();
        let change = updated[place].change("photos").expect("the photos changed");
        assert_eq!((&change.old, &change.new), (&json!([old]), &json!([new])));
    }
    Ok(())
}

#[laravel::test(app = gallery)]
async fn an_existing_file_brings_its_texts(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let texts = json!({ "alt": "A red boat", "credit": "Lan", "focus": "left" });
    let boat = stored(&album, "photos", "Boat", texts.clone()).await?;
    let options = app
        .halogen::<User>()
        .options::<AlbumResource>(FieldPath::related_value("photos"))
        .acting_as(&ada())
        .await;
    assert_eq!(
        options.assert_ok().json()[0]["props"],
        json!({
            "mimeType": "image/png",
            "properties": { "alt": "A red boat", "caption": null, "credit": "Lan", "licence": null },
            "decorative": false,
        })
    );

    let copy = json!({ "existing": boat.uuid.to_string(), "name": "Again", "properties": { "credit": "Minh" } });
    app.halogen::<User>()
        .update_raw::<AlbumResource>(album.id, json!({ "title": album.title, "photos": [kept(&boat), copy] }))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert_eq!(properties(&boat).await?, texts);
    let newest = MediaRecord::query().order_by(MediaRecord::id.desc()).first().await?;
    let copied = newest.expect("the copy").data;
    assert_eq!(
        (copied.name.as_str(), &copied.custom_properties),
        (
            "Again",
            &json!({ "alt": "A red boat", "credit": "Minh", "focus": "left" })
        )
    );
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_change_of_a_text_is_a_newer_version(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    let mut boat = stored(&album, "photos", "Boat", json!({ "alt": "A red boat" })).await?;
    let version = loaded(&app, &album, "record.$version").await;
    assert!(version.is_some());
    boat.custom_properties["credit"] = json!("Lan");
    laravel::resolve::<MediaLibrary>().await?.save(&mut boat).await?;
    assert_ne!(loaded(&app, &album, "record.$version").await, version);
    Ok(())
}

fn texts(properties: Value, decorative: Option<bool>) -> EditMediaInput {
    let properties: Map<String, Value> = properties.as_object().cloned().expect("an object");
    EditMediaInput {
        name: "Boat".into(),
        texts: Some(MediaTextsValue {
            properties: Some(properties),
            decorative,
            ..MediaTextsValue::default()
        }),
    }
}

#[laravel::test(app = gallery)]
async fn the_media_page_edits_the_texts(app: Application) -> laravel::Result<()> {
    let boat = stored(&album().await?, "photos", "Boat", json!({})).await?;
    let edit = |input: EditMediaInput| {
        app.halogen::<User>()
            .call_action::<MediaResource<User>, EditMedia<User>>(boat.id, input)
            .acting_as(&ada())
    };
    let described = json!({ "alt": { "en": "A red boat" }, "credit": "Lan Phan" });
    edit(texts(described.clone(), Some(false))).await.assert_redirect();
    assert_eq!(properties(&boat).await?, described);

    edit(texts(json!({ "credit": "a".repeat(256) }), None))
        .await
        .assert_invalid_messages(&[("texts", "Credit of Boat is longer than 255 characters.")]);
    edit(texts(json!({}), Some(true))).await.assert_redirect();
    assert_eq!(properties(&boat).await?, json!({ "alt": "", "credit": "Lan Phan" }));
    Ok(())
}

async fn listed(app: &Application, search: &str, described: Option<&str>) -> Vec<String> {
    let mut panel = app.halogen::<User>();
    if !search.is_empty() {
        panel = panel.search(search);
    }
    if let Some(described) = described {
        panel = panel.filter_named("has_alternative_text", described);
    }
    let page = panel
        .index::<MediaResource<User>>()
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_halogen();
    let rows = page.prop("records.data").and_then(Value::as_array).expect("the rows");
    let names = rows.iter().filter_map(|row| row["name"].as_str());
    names.map(str::to_owned).collect()
}

// Each database reads a path of its JSON in a way of its own.
#[laravel::test(app = gallery)]
async fn the_media_page_finds_the_texts_and_the_images_without_one(app: Application) -> laravel::Result<()> {
    let album = album().await?;
    for (name, texts) in [
        ("Bare", json!({})),
        ("Null", json!({ "alt": null })),
        ("Decorative", json!({ "alt": "", "credit": "Photo: Lan" })),
        ("Half", json!({ "alt": { "en": "A red boat" } })),
        (
            "Whole",
            json!({ "alt": { "en": "A blue pier", "vi": "Cầu tàu xanh" }, "credit": "Minh Trần" }),
        ),
    ] {
        stored(&album, "photos", name, texts).await?;
    }
    let library = laravel::resolve::<MediaLibrary>().await?;
    library
        .add_media_from_bytes(&ModelRef::from_model(&album)?, "notes.txt", "Bring rope.")
        .to_media_collection("papers", None)
        .await?;

    assert_eq!(listed(&app, "", Some("0")).await, ["Half", "Null", "Bare"]);
    assert_eq!(listed(&app, "", Some("1")).await, ["Whole", "Decorative"]);
    for (search, found) in [
        ("RED", "Half"),
        ("blue", "Whole"),
        ("cầu tàu", "Whole"),
        ("minh", "Whole"),
        ("lan", "Decorative"),
        ("notes", "notes"),
    ] {
        assert_eq!(listed(&app, search, None).await, [found], "{search}");
    }
    assert!(listed(&app, "credit", None).await.is_empty(), "a key is no text");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_media_page_without_texts_edits_the_name_alone(app: Application) -> laravel::Result<()> {
    let meetup = support::meetup("Harbour night").await?;
    let (session, token) = upload(&app, "photos", Some(meetup.id), "boat.png", None).await;
    let photo = json!({ "upload": token, "name": "Boat" });
    app.halogen::<User>()
        .update_raw::<support::MeetupResource>(meetup.id, json!({ "title": meetup.title, "photos": [photo] }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    let index = app
        .halogen::<User>()
        .index::<MediaResource<User>>()
        .acting_as(&ada())
        .await;
    let page = index.assert_ok().assert_halogen();
    let filters = page.prop("filters").and_then(Value::as_array).expect("the filters");
    assert!(filters.iter().all(|filter| filter["name"] != "has_alternative_text"));

    let boat = &support::media(&meetup, "photos").await?[0];
    app.halogen::<User>()
        .call_action::<MediaResource<User>, EditMedia<User>>(boat.id, texts(json!({ "alt": "A red boat" }), Some(true)))
        .acting_as(&ada())
        .await
        .assert_redirect();
    assert_eq!(properties(boat).await?, json!({}));
    Ok(())
}

#[laravel::test(app = create)]
async fn two_properties_of_one_key_are_refused(_app: Application) {
    let twice = || [MediaProperty::credit(), MediaProperty::new("credit")];
    let plugin = MediaLibraryPlugin::default().properties(twice());
    let panel: &AnyPanel<User> = &panel(plugin.clone());
    let error = <MediaLibraryPlugin as Plugin<User>>::boot(&plugin, panel, &())
        .await
        .expect_err("two texts would have one place");
    assert!(
        error.to_string().contains("two properties have the key `credit`"),
        "{error}"
    );
    assert_eq!(
        RelatedValue::<Album>::problems(&photos().properties(twice())),
        ["two properties have the key `credit`"]
    );
}
