//! A private file of a related record shows to a user whom that record's own policy lets view it. The Forge shows no
//! such file, so the panel, its resources and their policies are this test's.

use app::models::{AccessToken, Meetup, Role, User, Venue};
use halogen::api::{Api, ApiAccess};
use halogen::entries::{ImageEntry, Infolist, RepeatableEntry, TextEntry};
use halogen::form::{FileUpload, Form, Group, Repeater, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, any_user};
use halogen_react::React;
use laravel::http::Method;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::staff;

struct KitPolicy;

/// The viewers edit every meetup and hall, and view those that aren't closed.
impl KitPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, meetup: &Meetup) -> bool {
        user.role != Role::Viewer || !meetup.title.starts_with("Closed")
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _meetup: &Meetup) -> bool {
        true
    }

    pub fn delete(_user: &User, _meetup: &Meetup) -> bool {
        false
    }
}

struct HallPolicy;

impl HallPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, hall: &Venue) -> bool {
        user.role != Role::Viewer || !hall.name.starts_with("Closed")
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _hall: &Venue) -> bool {
        true
    }

    pub fn delete(_user: &User, _hall: &Venue) -> bool {
        false
    }
}

#[halogen::resource(model = Meetup, policy = KitPolicy, without_tenant_scope, user = User, slug = "kits")]
impl halogen::ResourceHooks for KitResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((
            TextInput::new(Meetup::title).required(),
            Group::belongs_to(Meetup::venue).schema(|hall: Form<Venue>| {
                hall.components((
                    TextInput::new(Venue::name).required(),
                    FileUpload::new(Venue::photos).disk("local"),
                ))
            }),
        ))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

#[halogen::resource(model = Venue, policy = HallPolicy, without_tenant_scope, user = User, slug = "halls")]
impl halogen::ResourceHooks for HallResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((TextInput::new(Venue::name).required(),))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }

    fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
        infolist.components((RepeatableEntry::relationship(Venue::meetups).schema((
            TextEntry::new(Meetup::title),
            ImageEntry::new(Meetup::cancellation_reason)
                .alt("Contract")
                .disk("local"),
        )),))
    }
}

#[halogen::resource(model = Venue, policy = HallPolicy, without_tenant_scope, user = User, slug = "hall-forms")]
impl halogen::ResourceHooks for HallFormResource {
    fn form(form: Form<Venue>) -> Form<Venue> {
        form.components((
            TextInput::new(Venue::name).required(),
            Repeater::has_many(Venue::meetups).schema(|meetup: Form<Meetup>| {
                meetup.components((
                    TextInput::new(Meetup::title).required(),
                    FileUpload::new(Meetup::cancellation_reason).disk("local"),
                ))
            }),
        ))
    }

    fn table(table: Table<Venue>) -> Table<Venue> {
        table.columns((TextColumn::new(Venue::name),))
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

struct Halls;

impl PanelId for Halls {
    const ID: &'static str = "halls";
}

fn with_halls() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Halls>()
                    .path("/halls")
                    .renderer::<React>()
                    .resource::<KitResource>()
                    .resource::<HallResource>()
                    .resource::<HallFormResource>()
                    .access_tokens::<AccessToken>()
                    .api(Api::new()),
            );
        })
        .create()
}

#[laravel::test(app = with_halls)]
async fn a_related_records_private_file_shows_to_whom_its_own_policy_lets_view_it(
    app: Application,
) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    for path in [
        "halls/open.png",
        "halls/closed.png",
        "press/open.png",
        "press/closed.png",
    ] {
        local.put(path, path).await?;
    }
    let open = create!(Venue::factory() { name: "Town Hall", photos: vec!["halls/open.png".to_owned()] }).await?;
    let closed = create!(Venue::factory() { name: "Closed Hall", photos: vec!["halls/closed.png".to_owned()] }).await?;
    let first =
        create!(Meetup::factory() { title: "Open stage", venue_id: open.id, cancellation_reason: "press/open.png" })
            .await?;
    create!(Meetup::factory() {
        title: "Closed rehearsal",
        venue_id: open.id,
        cancellation_reason: "press/closed.png",
    })
    .await?;
    let away = create!(Meetup::factory() { title: "Away", venue_id: closed.id }).await?;

    for role in [Role::Editor, Role::Viewer] {
        let user = staff(role).await?;
        let sees_all = role == Role::Editor;
        let read = async |path: String| -> String {
            let answer = app
                .get(format!("/halls/{path}"))
                .header("Accept", "application/json")
                .acting_as(&user)
                .await;
            answer.assert_ok();
            answer.json().to_string()
        };

        let infolist = read(format!("halls/{}/record-view", open.id)).await;
        assert!(
            infolist.contains("Open stage") && infolist.contains("Closed rehearsal"),
            "{infolist}"
        );
        assert!(infolist.contains("press/open.png"), "{role:?}: {infolist}");
        assert_eq!(infolist.contains("press/closed.png"), sees_all, "{role:?}: {infolist}");

        // The value of a file field is its path, and only its URL opens the file.
        let urls = |page: &str| page.matches("signature=").count();
        let repeater = read(format!("hall-forms/{}/record-view", open.id)).await;
        assert_eq!(urls(&repeater), if sees_all { 2 } else { 1 }, "{role:?}: {repeater}");
        let layout = read(format!("kits/{}/record-view", first.id)).await;
        assert_eq!(urls(&layout), 1, "{role:?}: {layout}");
        let layout = read(format!("kits/{}/record-view", away.id)).await;
        assert_eq!(urls(&layout), usize::from(sees_all), "{role:?}: {layout}");

        // A script has the address of the files that the API then serves it, and of no other.
        let script = app.halogen::<User>().panel::<Halls>().api(&user);
        let served = async |record: String, places: &[&str]| -> Vec<String> {
            let answer = script.request(Method::GET, &record).await;
            answer.assert_ok();
            let (read, mut files) = (answer.text(), Vec::new());
            for place in places {
                let path = format!("{record}/files/{place}");
                let file = script.request(Method::GET, &path).await;
                let is_served = file.status().as_u16() == 200;
                if is_served {
                    files.push(file.text());
                } else {
                    file.assert_not_found();
                }
                let is_linked = read.contains(&format!("/halls/api{path}\""));
                assert_eq!(is_linked, is_served, "{role:?}: {path} in {read}");
            }
            files.sort_unstable();
            files
        };
        let press: &[&str] = if sees_all {
            &["press/closed.png", "press/open.png"]
        } else {
            &["press/open.png"]
        };
        for resource in ["halls", "hall-forms"] {
            let places = ["meetups.0.cancellation_reason", "meetups.1.cancellation_reason"];
            assert_eq!(
                served(format!("/{resource}/{}", open.id), &places).await,
                press,
                "{role:?}: {resource}"
            );
        }
        assert_eq!(
            served(format!("/kits/{}", first.id), &["venue.photos.0"]).await,
            ["halls/open.png"]
        );
        let hall: &[&str] = if sees_all { &["halls/closed.png"] } else { &[] };
        assert_eq!(
            served(format!("/kits/{}", away.id), &["venue.photos.0"]).await,
            hall,
            "{role:?}"
        );
    }
    Ok(())
}
