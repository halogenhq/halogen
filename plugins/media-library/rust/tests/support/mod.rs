//! The application of the crate's tests: a meetup whose photos and scans are media collections, in a panel with the
//! plugin, on SQLite or the database that `DATABASE_URL` names. Each test's disks live in a directory of its own.
//!
//! It is Halogen's plugin harness with a user of its own: a model's resource queues its actions' runs with the user,
//! which Halogen's `User` can't be read back as.

use std::path::PathBuf;

use halogen::action::{Actions, ReplicateAction};
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen::{Panel, any_user};
use halogen_media_library::spatie_medialibrary::{Collection, Conversion, Media, MediaLibrary, ModelRef};
use halogen_media_library::{MediaCollection, MediaLibraryPlugin, MediaThumbnails, MediaUpload, MediaUser, Thumbnails};
use halogen_react::React;
use laravel::Application;
use laravel::auth::{Authenticatable, UserProvider};
use laravel::config::filesystems::LocalDisk;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::http::client::Attachment;
use laravel::model::model;
use laravel::testing::TestResponse;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

laravel::db::migrations!(fn migrations = "tests/database/migrations");

/// A meetup, whose photos and scans are media.
#[model]
pub struct Meetup {
    pub id: i64,
    pub title: String,
}

/// A member of the staff, whom the session keeps by key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub name: String,
}

impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl MediaUser for User {
    fn can_view_media(&self) -> bool {
        self.id != dan().id
    }

    fn can_manage_media(&self) -> bool {
        self.id == ada().id
    }
}

struct Staff;

impl UserProvider for Staff {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        Ok([ada(), bao(), cam(), dan()].into_iter().find(|user| user.id == *id))
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Ok(())
    }

    async fn update_remember_token(&self, _user: &User, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

/// Every user reads and creates meetups, but Cam changes none and reads no secret one.
pub struct MeetupPolicy;

impl MeetupPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, meetup: &Meetup) -> bool {
        user.id != cam().id || !meetup.title.starts_with("Secret")
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, _meetup: &Meetup) -> bool {
        user.id != cam().id
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }
}

/// The meetup's photos, at most three of 64 kilobytes, on the public disk, with a thumbnail that the sync queue makes,
/// uploaded or copied from any record's.
pub fn photos() -> MediaCollection<Meetup> {
    let collection = Collection::new("photos")
        .accepts_mime_types(["image/png", "image/jpeg"])
        .conversion(Conversion::new("thumb").width(8).non_optimized());
    MediaCollection::new(collection)
        .preview("thumb")
        .max_files(3)
        .max_size(64)
        .reorderable()
        .image_editor()
        .existing_media()
}

/// The meetup's scans, on a private disk that signs no URL.
pub fn scans() -> MediaCollection<Meetup> {
    MediaCollection::new(Collection::new("scans").use_disk("private"))
}

#[halogen::resource(model = Meetup, policy = MeetupPolicy, user = User, record_title_attribute = Meetup::title)]
impl halogen::ResourceHooks for MeetupResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            MediaUpload::related("photos", photos()).label("Gallery"),
            MediaUpload::related("scans", scans()),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((
            TextColumn::new(Meetup::title),
            MediaThumbnails::column("thumbnails", Thumbnails::new(photos())),
        ))
    }

    fn infolist(infolist: Infolist<Meetup>) -> Infolist<Meetup> {
        infolist.components((TextEntry::new(Meetup::title), MediaThumbnails::entry("photos")))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<ReplicateAction>()
    }

    // It runs once the media have written their files, which the refusal's rollback removes.
    async fn after_save(meetup: &Meetup, _input: &(), _user: &User) -> laravel::Result<()> {
        if meetup.title == REFUSED {
            laravel::abort!(409, "Refused.");
        }
        Ok(())
    }
}

/// The title of a meetup whose save its resource refuses.
pub const REFUSED: &str = "Refused";

fn user(id: i64, name: &str) -> User {
    User {
        id,
        name: name.to_owned(),
    }
}

/// Who manages the media library.
pub fn ada() -> User {
    user(1, "Ada")
}

/// Who sees it alone.
pub fn bao() -> User {
    user(2, "Bao")
}

/// Who changes no meetup.
pub fn cam() -> User {
    user(3, "Cam")
}

/// Who changes meetups and never sees the media library.
pub fn dan() -> User {
    user(4, "Dan")
}

fn root() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "halogen-media-library-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    root
}

/// The panel of the meetups, with `plugin`.
pub fn panel(plugin: MediaLibraryPlugin) -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<React>()
        .plugin_with(plugin)
        .resource::<MeetupResource>()
}

pub fn configure(panel: Panel<User>) -> ApplicationBuilder {
    let root = root();
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
        .with_services(|app| {
            app.instance(Staff);
        })
        .with_auth(|auth, _| {
            auth.session::<Staff>();
        })
        .with_providers(|providers| {
            providers.add(panel);
        })
        .with_migrations(migrations())
        .with_config(move |config, _| {
            let disks = &mut config.filesystems;
            disks.add_disk(
                "local",
                LocalDisk::new(root.join("local")).mount("/storage/private/local"),
            );
            disks.add_disk("public", LocalDisk::new(root.join("public")).mount("/storage").public());
            disks.add_disk("private", LocalDisk::new(root.join("private")));
        });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

pub fn create() -> Application {
    configure(panel(MediaLibraryPlugin::default())).create()
}

pub async fn meetup(title: &str) -> laravel::Result<Meetup> {
    Meetup::create().title(title.to_owned()).await
}

/// Uploads an image for the field `field` of the create form, or of the edit form of `meetup`, in the session of
/// `session` when there is one, and answers the upload with its token.
pub async fn upload(
    app: &Application,
    field: &'static str,
    meetup: Option<i64>,
    name: &str,
    session: Option<&TestResponse>,
) -> (TestResponse, String) {
    let panel = app.halogen::<User>();
    let (field, image) = (FieldPath::related_value(field), Attachment::fake_image(name, 32, 24));
    let mut request = match meetup {
        Some(id) => panel.edit_upload::<MeetupResource>(id, field, image),
        None => panel.upload::<MeetupResource>(field, image),
    }
    .acting_as(&ada());
    if let Some(session) = session {
        request = request.with_cookies_from(session);
    }
    let response = request.await;
    let token = response.assert_upload_token();
    (response, token)
}

pub async fn media(meetup: &Meetup, collection: &str) -> laravel::Result<Vec<Media>> {
    let library = laravel::resolve::<MediaLibrary>().await?;
    Ok(library.get_media(&ModelRef::from_model(meetup)?, collection).await?)
}

/// The value of a kept media, as the field sends it back.
pub fn kept(media: &Media) -> Value {
    json!({ "uuid": media.uuid.to_string(), "name": media.name })
}
