//! A select of records that have files, as the records of a shared library do: its table shows the thumbnails, and its
//! create form uploads the files.

use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen_media_library::MediaLibraryPlugin;
use laravel::Application;
use laravel::model::{BelongsTo, model};
use laravel::testing::prelude::*;
use serde_json::json;

pub mod support;

use support::{Meetup, MeetupResource, User, ada, configure, media, meetup, panel, upload};

/// A talk of a meetup, which its form chooses from the meetups' table or creates.
#[model]
pub struct Talk {
    pub id: i64,
    pub title: String,
    pub meetup_id: i64,
    #[belongs_to]
    pub meetup: BelongsTo<Meetup>,
}

pub struct TalkPolicy;

impl TalkPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _talk: &Talk) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _talk: &Talk) -> bool {
        true
    }

    pub fn delete(_user: &User, _talk: &Talk) -> bool {
        false
    }
}

#[halogen::resource(model = Talk, policy = TalkPolicy, user = User, record_title_attribute = Talk::title)]
impl halogen::ResourceHooks for TalkResource {
    fn form(form: Form<Talk>) -> Form<Talk> {
        form.components((
            TextInput::new(Talk::title).required(),
            Select::relationship(Talk::meetup_id, Meetup::title)
                .required()
                .table_select::<MeetupResource>()
                .create_option_form(),
        ))
    }

    fn table(table: Table<Talk>) -> Table<Talk> {
        table.columns([TextColumn::new(Talk::title)])
    }
}

fn create() -> Application {
    configure(panel(MediaLibraryPlugin::default()).resource::<TalkResource>()).create()
}

#[laravel::test(app = create)]
async fn the_selects_table_shows_the_thumbnails(app: Application) -> laravel::Result<()> {
    let harbour = meetup("Harbour night").await?;
    let (session, token) = upload(&app, "photos", Some(harbour.id), "boat.png", None).await;
    app.halogen::<User>()
        .update_raw::<MeetupResource>(
            harbour.id,
            json!({ "title": harbour.title, "photos": [{ "upload": token, "name": "Boat" }] }),
        )
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    let response = app
        .halogen::<User>()
        .select_table::<TalkResource>(Talk::meetup_id)
        .acting_as(&ada())
        .await;
    assert_eq!(response.assert_select_table().options[0].label, "Harbour night");
    let answer = response.json();
    let shown = &answer["records"]["data"][0]["thumbnails"][0];
    assert_eq!(shown["name"], "Boat");
    assert!(shown["url"].is_string(), "{shown}");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_selects_create_form_uploads_the_files(app: Application) -> laravel::Result<()> {
    let form = app
        .halogen::<User>()
        .option_form::<TalkResource>(Talk::meetup_id)
        .acting_as(&ada())
        .await;
    assert_eq!(form.assert_option_form().resource, "meetups");
    assert_eq!(form.json()["form"]["components"][1]["component"], "MediaUpload");

    let (session, token) = upload(&app, "photos", None, "boat.png", None).await;
    app.post("/admin/talks/fields/meetup_id/option-form")
        .json(json!({ "title": "Harbour night", "photos": [{ "upload": token, "name": "Boat" }], "scans": [] }))
        .acting_as(&ada())
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    let harbour = Meetup::first_where(Meetup::title.eq("Harbour night"))
        .await?
        .expect("the meetup");
    assert_eq!(media(&harbour, "photos").await?[0].name, "Boat");
    Ok(())
}
