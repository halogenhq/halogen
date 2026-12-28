//! What a delete does with the files of its record: they go once it commits, wherever it starts, unless something else
//! still holds them or the field didn't store them, and one that the disk keeps is named in the activity log.

use app::admin::relation_managers::MeetupsRelationManager;
use app::admin::resources::VenueResource;
use app::models::{DatabaseNotification, Meetup, Role, Speaker, User, Venue, VenuePolicy};
use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::api::ApiAccess;
use halogen::form::{FileUpload, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::ActivityEvent;
use halogen::testing::prelude::*;
use halogen::{ActionDefinition, BulkAction, ModelResource, RecordAbility};
use laravel::auth::Access;
use laravel::db::Json;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::queue;
use laravel::storage::{self, FakeDisk};
use laravel::testing::prelude::*;
use serde_json::json;

use crate::photos::with_request_transactions;
use crate::support::{forge, staff};

/// The venues as AI clients, scripts and queued runs delete them.
#[halogen::resource(model = Venue, policy = VenuePolicy, without_tenant_scope, user = User, slug = "halls")]
impl halogen::ResourceHooks for HallResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            FileUpload::new(Venue::photos).disk("public").directory("venues"),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<Demolish>()
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().delete()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().delete()
    }
}

/// Deletes the halls through their resource, in the queue.
#[derive(halogen::Action)]
pub struct Demolish;

impl BulkAction for Demolish {
    type Model = Venue;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Venue>) -> ActionDefinition<Venue> {
        definition.label("Demolish").queued()
    }

    async fn authorize(user: &User, hall: &Venue) -> laravel::Result<Access> {
        HallResource::check(user, hall, RecordAbility::Delete).await
    }

    async fn handle(hall: &mut Venue, user: &User, _input: &()) -> laravel::Result<()> {
        HallResource::delete(user, hall).await
    }
}

fn with_halls() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<HallResource>());
            providers.add(app::write::panel());
        })
        .create()
}

/// The path of a file that a field of `directory` stored, which `disk` holds.
async fn stored(disk: &FakeDisk, directory: &str) -> laravel::Result<String> {
    let path = format!("{directory}/{}.png", laravel::str::random(40));
    disk.put(&path, "image").await?;
    Ok(path)
}

async fn venue(photos: &[&String]) -> laravel::Result<Venue> {
    let photos: Vec<String> = photos.iter().map(|path| (*path).clone()).collect();
    create!(Venue::factory() { photos: Json(photos) }).await
}

#[laravel::test]
async fn a_deleted_venue_takes_the_photos_that_no_one_else_holds(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let (own, shared) = (stored(&public, "venues").await?, stored(&public, "venues").await?);
    // Neither name is one that the field gives a file: the first is the host's, and the second another directory's.
    let placed = "venues/placeholder.png".to_owned();
    public.put(&placed, "image").await?;
    let elsewhere = stored(&public, "speakers").await?;
    let loft = venue(&[&own, &shared, &placed, &elsewhere]).await?;
    let hall = venue(&[&shared]).await?;
    let delete = async |id| {
        app.halogen()
            .tenant(&forge)
            .call_action::<VenueResource, DeleteAction>(id, ())
            .acting_as_past_challenge(&admin)
            .await
            .assert_redirect();
    };

    delete(loft.id).await;
    public.assert_missing(&own).await;
    for kept in [&shared, &placed, &elsewhere] {
        public.assert_exists(kept).await;
    }

    delete(hall.id).await;
    public.assert_missing(&shared).await;
    Ok(())
}

#[laravel::test]
async fn a_replaced_photo_stays_while_another_venue_holds_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let (own, shared) = (stored(&public, "venues").await?, stored(&public, "venues").await?);
    let (loft, hall) = (venue(&[&own, &shared]).await?, venue(&[&shared]).await?);
    let empty = async |id: i64| -> laravel::Result<()> {
        app.halogen()
            .tenant(&forge)
            .update_raw::<VenueResource>(
                id,
                json!({
                    "name": "Hue Loft",
                    "capacity": 80,
                    "address": "12 Lý Thái Tổ",
                    "city": "Huế",
                    "country_code": "VN",
                    "photos": [],
                }),
            )
            .acting_as_past_challenge(&admin)
            .await
            .assert_redirect();
        assert_eq!(Venue::find_or_fail(id).await?.photos.0, [""; 0]);
        Ok(())
    };

    empty(loft.id).await?;
    public.assert_missing(&own).await;
    public.assert_exists(&shared).await;

    empty(hall.id).await?;
    public.assert_missing(&shared).await;
    Ok(())
}

#[laravel::test(app = with_request_transactions)]
async fn a_delete_that_rolls_back_leaves_the_photos(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let photo = stored(&public, "venues").await?;
    let loft = venue(&[&photo]).await?;
    let delete = || {
        app.halogen()
            .tenant(&forge)
            .call_action::<VenueResource, DeleteAction>(loft.id, ())
            .acting_as_past_challenge(&admin)
    };

    delete().header("x-take-back", "1").await.assert_redirect();
    assert!(Venue::find(loft.id).await?.is_some());
    public.assert_exists(&photo).await;

    delete().await.assert_redirect();
    assert!(Venue::find(loft.id).await?.is_none());
    public.assert_missing(&photo).await;
    Ok(())
}

/// The manager's form has no file field, so its delete reads the files of the meetups' own form: the slides, the
/// headshots in the speakers' items and the images of the description.
#[laravel::test]
async fn a_meetup_deleted_at_its_venue_takes_all_of_its_files(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let slides = stored(&public, "slides").await?;
    let headshot = stored(&public, "speakers").await?;
    let image = stored(&public, "meetups").await?;
    let loft = venue(&[]).await?;
    let speaker = Speaker {
        name: "Linh".into(),
        topic: "Async Rust".into(),
        minutes: 30,
        email: None,
        keynote: false,
        github: None,
        headshot: Some(headshot.clone()),
    };
    let meetup = create!(Meetup::factory() {
        venue: &loft,
        slides: Json(vec![slides.clone()]),
        speakers: Json(vec![speaker]),
        description: Some(json!({
            "type": "doc",
            "content": [{ "type": "image", "attrs": { "id": image, "src": public.url(&image).await? } }],
        })),
    })
    .await?;

    app.halogen()
        .tenant(&forge)
        .relation_manager::<VenueResource, MeetupsRelationManager>(loft.id)
        .call_action::<DeleteAction>(meetup.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    assert!(Meetup::find(meetup.id).await?.is_none());
    for path in [&slides, &headshot, &image] {
        public.assert_missing(path).await;
    }
    Ok(())
}

#[laravel::test(app = with_halls)]
async fn the_api_an_ai_client_and_a_queued_run_take_the_photos_too(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let mut halls = Vec::new();
    for _ in 0..4 {
        let photo = stored(&public, "venues").await?;
        halls.push((venue(&[&photo]).await?, photo));
    }

    app.halogen()
        .tenant(&forge)
        .api(&admin)
        .scopes(Scope::ALL)
        .delete::<HallResource>(halls[0].0.id)
        .header("if-match", "*")
        .await
        .assert_no_content();
    public.assert_missing(&halls[0].1).await;

    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&admin)
        .scopes([Scope::Read, Scope::Delete]);
    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "halls", "key": halls[1].0.id }))
        .await;
    asked.assert_input_required();
    public.assert_exists(&halls[1].1).await;
    mcp.accept(&asked).await.assert_ok();
    public.assert_missing(&halls[1].1).await;

    let queue = queue::fake();
    app.halogen()
        .tenant(&forge)
        .call_bulk_action::<HallResource, Demolish>([halls[2].0.id, halls[3].0.id], ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    public.assert_exists(&halls[2].1).await;
    let (jobs, finished) = queue.queued_run::<HallResource, DatabaseNotification, _>();
    for job in jobs {
        app.job(job).await.assert_succeeded();
    }
    app.callback(finished).finally().await?;
    app.job(queue.queued_run_finish::<DatabaseNotification>())
        .await
        .assert_succeeded();
    for (_, photo) in &halls[2..] {
        public.assert_missing(photo).await;
    }
    Ok(())
}

#[laravel::test]
async fn a_photo_that_the_disk_keeps_is_named_in_the_activity_log(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let public = storage::fake("public")?;
    let admin = staff(Role::Admin).await?;
    let gone = stored(&public, "venues").await?;
    // The disk deletes no directory as a file.
    let stuck = format!("venues/{}.png", laravel::str::random(40));
    public.put(&format!("{stuck}/in-the-way"), "").await?;
    let loft = venue(&[&stuck, &gone]).await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<VenueResource, DeleteAction>(loft.id, ())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    public.assert_missing(&gone).await;
    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<VenueResource>(loft.id, |entry| {
            entry.event == ActivityEvent::FilesNotDeleted
                && entry.changes[0].field == "photos"
                && entry.changes[0].old == json!([stuck])
        })
        .await;
    app.get("/admin/forge/activity?filter%5Bevent%5D%5B%5D=files_not_deleted")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("records.data.0.entry.kind", "deleted")
        .equals("records.data.0.entry.label", "Files weren't deleted")
        .equals("records.data.0.entry.changes.0.old", json!([stuck]));
    Ok(())
}

#[laravel::test(app = with_halls)]
async fn the_api_and_an_ai_client_are_told_that_meetups_use_the_hall(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let hall = venue(&[]).await?;
    create!(Meetup::factory() { venue_id: Some(hall.id) }).await?;

    app.halogen()
        .tenant(&forge)
        .api(&admin)
        .scopes(Scope::ALL)
        .delete::<HallResource>(hall.id)
        .header("if-match", "*")
        .await
        .assert_status(409)
        .assert_json_path("detail", "Other records use it. Change those first.");

    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&admin)
        .scopes([Scope::Read, Scope::Delete]);
    let asked = mcp
        .tool(Tool::DeleteRecord, json!({ "resource": "halls", "key": hall.id }))
        .await;
    mcp.accept(&asked).await.assert_tool_error("refused");
    assert!(Venue::find(hall.id).await?.is_some());
    Ok(())
}
