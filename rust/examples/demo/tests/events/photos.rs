//! How a save and its files end together: a venue whose listener fails after the save is saved with its photos, and a
//! transaction around a save that rolls back takes the copies with it and leaves the uploads for another try. The
//! gallery is a panel of these tests that takes no transaction for its writes, as the magazine's two do.

use std::collections::BTreeMap;
use std::io;

use app::admin::actions::{UploadSlides, UploadSlidesInput};
use app::admin::resources::{MeetupResource, VenueResource};
use app::models::{Meetup, Role, User, Venue, VenuePolicy};
use app::policies::AdminPolicy;
use halogen::action::{Actions, EditAction};
use halogen::events::{ActionRan, RecordCreated, RecordUpdated};
use halogen::form::{FileUpload, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status};
use halogen_react::React;
use laravel::db::Json;
use laravel::event::Event;
use laravel::foundation::ApplicationBuilder;
use laravel::http::client::Attachment;
use laravel::http::{Next, Request, Response, middleware};
use laravel::model::create;
use laravel::storage::{self, FakeDisk};
use laravel::stream::TryStreamExt;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::{Application, db};
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

struct Gallery;

impl PanelId for Gallery {
    const ID: &'static str = "gallery";
}

#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "halls")]
impl halogen::ResourceHooks for HallResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            TextInput::new(Venue::capacity).required(),
            TextInput::new(Venue::address).required(),
            TextInput::new(Venue::city).required(),
            TextInput::new(Venue::country_code).required(),
            FileUpload::new(Venue::photos)
                .image()
                .disk("public")
                .directory("venues"),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>()
    }

    async fn after_save(venue: &Venue, _input: &(), _user: &User) -> laravel::Result<()> {
        if venue.name == "Refused" {
            laravel::abort!(409, "Refused.");
        }
        Ok(())
    }
}

fn with_gallery() -> ApplicationBuilder {
    app::testing::configure().with_providers(|providers| {
        providers.add(
            Panel::new(AdminPolicy::view_panel)
                .id::<Gallery>()
                .path("/gallery")
                .renderer::<React>()
                .resource::<HallResource>(),
        );
    })
}

fn gallery() -> Application {
    with_gallery().create()
}

fn index_down() -> laravel::Result<()> {
    Err(io::Error::other("the search index is down").into())
}

fn with_listeners_that_fail() -> Application {
    with_gallery()
        .with_events(|events, _| {
            events.listen(async |_: Event<RecordCreated>| index_down());
            events.listen(async |_: Event<RecordUpdated>| index_down());
            events.listen(async |_: Event<ActionRan>| index_down());
        })
        .create()
}

/// Runs each request in a transaction, as a host's own might, which rolls back when the request asks it to.
#[middleware]
async fn in_transaction(request: Request, next: Next) -> laravel::Result<Response> {
    let takes_back = request.header("x-take-back").is_some();
    let mut response = None;
    let answer = &mut response;
    let ended = db::transaction(async move |_| {
        *answer = Some(next.run(request).await);
        if takes_back {
            return Err(io::Error::other("the request takes back what it wrote").into());
        }
        Ok(())
    })
    .await;
    match response {
        Some(response) if takes_back || ended.is_ok() => Ok(response),
        _ => Err(ended.expect_err("a request without an answer failed")),
    }
}

pub fn with_request_transactions() -> Application {
    with_gallery()
        .with_middleware(|middleware, _| {
            middleware.append(in_transaction);
        })
        .create()
}

fn photo() -> Attachment {
    Attachment::fake_image("hall.png", 64, 48)
}

/// A save's input of a venue in Huế called `name`, with the photo of `token`.
fn hall(name: &str, token: &str) -> Value {
    json!({
        "name": name,
        "address": "12 Lê Lợi",
        "city": "Huế",
        "country_code": "VN",
        "capacity": 80,
        "photos": [token],
    })
}

async fn named(name: &str) -> laravel::Result<Venue> {
    Ok(Venue::first_where(Venue::name.eq(name))
        .await?
        .expect("the venue is saved"))
}

async fn files(disk: &FakeDisk, directory: &str) -> laravel::Result<Vec<String>> {
    let mut files: Vec<String> = disk.all_files(directory).try_collect().await?;
    files.sort_unstable();
    Ok(files)
}

/// Checks that the page after a save says `toast`, though a listener failed, and that the venue has one photo, whose
/// copy is on the disk and whose upload is gone, and returns the photo's path.
async fn assert_saved(
    page: &TestResponse,
    toast: &str,
    public: &FakeDisk,
    local: &FakeDisk,
) -> laravel::Result<String> {
    page.assert_reported::<db::AfterCommitError>()
        .assert_halogen()
        .assert_notified(Status::Success, toast);
    let venue = named("Hue Hall").await?;
    let [path] = venue.photos.0.as_slice() else {
        panic!("one photo: {:?}", venue.photos.0);
    };
    assert!(path.starts_with("venues/"), "{path}");
    public.assert_exists(path).await;
    assert_eq!(files(local, "halogen-tmp").await?, [""; 0], "the save took the upload");
    Ok(path.clone())
}

#[laravel::test(app = with_listeners_that_fail)]
async fn a_venue_whose_listener_fails_is_saved_with_its_photos(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
    let admin = staff(Role::Admin).await?;
    let panel = || app.halogen().tenant(&forge);

    let uploaded = panel()
        .upload::<VenueResource>(Venue::photos, photo())
        .acting_as_past_challenge(&admin)
        .await;
    let created = panel()
        .store_raw::<VenueResource>(hall("Hue Hall", &uploaded.assert_upload_token()))
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await;
    let first = assert_saved(&created, "Venue created", &public, &local).await?;

    let uploaded = panel()
        .upload::<VenueResource>(Venue::photos, photo())
        .acting_as_past_challenge(&admin)
        .await;
    let updated = panel()
        .update_raw::<VenueResource>(
            named("Hue Hall").await?.id,
            hall("Hue Hall", &uploaded.assert_upload_token()),
        )
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await;
    assert_ne!(assert_saved(&updated, "Venue saved", &public, &local).await?, first);
    public.assert_missing(&first).await;
    Ok(())
}

#[laravel::test(app = with_listeners_that_fail)]
async fn a_venue_of_a_panel_without_transactions_is_saved_the_same(app: Application) -> laravel::Result<()> {
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
    let admin = staff(Role::Admin).await?;
    let panel = || app.halogen().panel::<Gallery>();

    let uploaded = panel()
        .upload::<HallResource>(Venue::photos, photo())
        .acting_as(&admin)
        .await;
    let created = panel()
        .store_raw::<HallResource>(hall("Hue Hall", &uploaded.assert_upload_token()))
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await;
    let first = assert_saved(&created, "Venue created", &public, &local).await?;

    let uploaded = panel()
        .upload::<HallResource>(Venue::photos, photo())
        .acting_as(&admin)
        .await;
    let updated = panel()
        .update_raw::<HallResource>(
            named("Hue Hall").await?.id,
            hall("Hue Hall", &uploaded.assert_upload_token()),
        )
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await;
    assert_ne!(assert_saved(&updated, "Venue saved", &public, &local).await?, first);
    public.assert_missing(&first).await;
    Ok(())
}

#[laravel::test(app = with_request_transactions)]
async fn a_venues_photos_end_as_the_transaction_around_its_save_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
    let admin = staff(Role::Admin).await?;
    let uploaded = app
        .halogen()
        .tenant(&forge)
        .upload::<VenueResource>(Venue::photos, photo())
        .acting_as_past_challenge(&admin)
        .await;
    let input = hall("Hue Hall", &uploaded.assert_upload_token());
    let store = || {
        app.halogen()
            .tenant(&forge)
            .store_raw::<VenueResource>(&input)
            .acting_as_past_challenge(&admin)
            .with_cookies_from(&uploaded)
    };

    store().header("x-take-back", "1").await.assert_redirect();
    app.assert_database_missing("venues", json!({ "name": "Hue Hall" }))
        .await;
    assert_eq!(
        files(&public, "venues").await?,
        [""; 0],
        "the copy went with the rollback"
    );
    assert_eq!(files(&local, "halogen-tmp").await?.len(), 1, "the upload waits");

    // The upload waited for another try.
    store().await.assert_redirect();
    public.assert_exists(&named("Hue Hall").await?.photos.0[0]).await;
    assert_eq!(files(&local, "halogen-tmp").await?, [""; 0], "the save took the upload");
    Ok(())
}

/// The files' paths and the record commit together, so the form takes a transaction where the panel takes none.
async fn assert_refused_whole(app: &Application) -> laravel::Result<()> {
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
    let admin = staff(Role::Admin).await?;
    let venue = create!(Venue::factory() { name: "The Forge Loft" }).await?;
    let panel = || app.halogen().panel::<Gallery>();
    let uploaded = panel()
        .edit_upload::<HallResource>(venue.id, Venue::photos, photo())
        .acting_as(&admin)
        .await;

    panel()
        .update_raw::<HallResource>(venue.id, hall("Refused", &uploaded.assert_upload_token()))
        .acting_as(&admin)
        .with_cookies_from(&uploaded)
        .from(&format!("/gallery/halls/{}/edit", venue.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Refused.");

    let kept = Venue::find_or_fail(venue.id).await?;
    assert_eq!((kept.name, kept.photos.0), (venue.name, venue.photos.0));
    assert_eq!(
        files(&public, "venues").await?,
        [""; 0],
        "the copy went with the rollback"
    );
    assert_eq!(files(&local, "halogen-tmp").await?.len(), 1, "the upload waits");
    Ok(())
}

#[laravel::test(app = gallery)]
async fn a_save_with_photos_that_a_hook_refuses_writes_nothing(app: Application) -> laravel::Result<()> {
    assert_refused_whole(&app).await
}

#[laravel::test(app = with_request_transactions)]
async fn a_save_that_rolls_back_alone_in_a_hosts_transaction_takes_its_photos(app: Application) -> laravel::Result<()> {
    assert_refused_whole(&app).await
}

#[laravel::test(app = with_listeners_that_fail)]
async fn slides_whose_actions_listener_fails_stay_with_their_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (public, local) = (storage::fake("public")?, storage::fake("local")?);
    let admin = staff(Role::Admin).await?;
    let rust = meetup("Rust night").await?;
    let deck = include_bytes!("../../../../../examples/forge/media/slides/shipping-rust.pdf").as_slice();
    let uploaded = app
        .halogen()
        .tenant(&forge)
        .action_upload::<MeetupResource, UploadSlides>(
            rust.id,
            UploadSlidesInput::slides,
            Attachment::from_data(deck, "Async Rust.pdf"),
        )
        .acting_as_past_challenge(&admin)
        .await;

    app.halogen()
        .tenant(&forge)
        .call_action::<MeetupResource, UploadSlides>(
            rust.id,
            UploadSlidesInput {
                slides: Json(vec![uploaded.assert_upload_token()]),
                slide_names: Json(BTreeMap::new()),
            },
        )
        .acting_as_past_challenge(&admin)
        .with_cookies_from(&uploaded)
        .follow_redirects()
        .await
        .assert_reported::<db::AfterCommitError>()
        .assert_halogen()
        .assert_notified(Status::Success, "Slides uploaded");

    let slides = Meetup::find_or_fail(rust.id).await?.slides.0;
    assert_eq!(slides.len(), 1, "{slides:?}");
    public.assert_exists(&slides[0]).await;
    assert_eq!(files(&local, "halogen-tmp").await?, [""; 0], "the run took the upload");
    Ok(())
}
