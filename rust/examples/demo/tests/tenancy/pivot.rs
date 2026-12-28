//! Records owned through a join table, with a panel of these tests, the press desk at `/press`, and its roster of the
//! staff, whom the join table of their titles links to each title they work for. The publisher shares every venue
//! between its titles, so the reference app places no record owned through a join table.

use std::sync::Mutex;

use app::models::{Post, PostPolicy, Publication, Role, User, UserPolicy};
use app::policies::AdminPolicy;
use halogen::action::DeleteAction;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_tenant_isolation;
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status, tenancy};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{anvil, forge, staff};

#[derive(Default)]
struct Writes {
    calls: Mutex<Vec<&'static str>>,
}

struct Press;

impl PanelId for Press {
    const ID: &'static str = "press";
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = User::publications,
    slug = "roster"
)]
impl halogen::ResourceHooks for RosterResource {
    // A host's own service hires the writer, and puts them on the title's staff itself.
    async fn create_record(data: FormData<User>, _input: &(), _user: &User) -> laravel::Result<User> {
        let name = data.get(User::name).unwrap_or_default();
        let writer = create!(User::factory() { name: name }).await?;
        writer.publications().attach([tenancy::key::<Publication>()?]).await?;
        Ok(writer)
    }

    async fn save_record(mut writer: User, data: FormData<User>, _input: &(), _user: &User) -> laravel::Result<User> {
        laravel::resolve::<Writes>().await?.calls.lock().unwrap().push("save");
        let name = data.get(User::name).expect("the required byline");
        writer.update().name(format!("By {name}")).await?;
        Ok(writer)
    }

    async fn delete_record(writer: User, _user: &User) -> laravel::Result<()> {
        laravel::resolve::<Writes>().await?.calls.lock().unwrap().push("delete");
        writer.publications().detach([tenancy::key::<Publication>()?]).await?;
        Ok(())
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((
            TextColumn::new(User::name),
            TextColumn::count(User::posts).sortable(),
            TextColumn::sum(User::posts, Post::reading_time).sortable(),
        ))
    }
}

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id
)]
impl halogen::ResourceHooks for CopyResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

fn with_press() -> Application {
    app::testing::configure()
        .with_services(|app| {
            app.instance(Writes::default());
        })
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Press>()
                    .path("/press")
                    .renderer::<React>()
                    .tenant::<Publication>()
                    .resource::<RosterResource>()
                    .resource::<CopyResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_press)]
async fn a_writer_whom_a_service_puts_on_the_title_is_on_it_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;

    app.halogen()
        .panel::<Press>()
        .tenant(&forge)
        .store_raw::<RosterResource>(json!({ "name": "Mai Tran" }))
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "User created");

    let writer = User::first_where(User::name.eq("Mai Tran"))
        .await?
        .expect("the writer is hired");
    let titles = writer.publications().query().pluck(Publication::id).await?;
    assert_eq!(titles, [forge.id]);
    Ok(())
}

#[laravel::test(app = with_press)]
async fn a_writer_on_the_anvil_alone_is_out_of_the_forges_reach(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let anvil = anvil().await?;
    let admin = staff(Role::Admin).await?;
    let writer = User::factory().author().create().await?;
    writer.publications().attach([anvil.id]).await?;
    app.halogen()
        .panel::<Press>()
        .tenant(&anvil)
        .index::<RosterResource>()
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_can_see_table_records([writer.id]);
    assert_tenant_isolation::<RosterResource, _>(&app, &admin, &forge, &writer).await
}

#[laravel::test(app = with_press)]
async fn a_writer_of_two_titles_counts_the_posts_of_the_open_one(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let admin = staff(Role::Admin).await?;
    let writer = User::factory().author().create().await?;
    writer.publications().attach([forge.id, anvil.id]).await?;
    for (title, reading_time) in [(&forge, 4), (&anvil, 5), (&anvil, 6)] {
        create!(Post::factory() { publication: title, user: &writer, reading_time: reading_time }).await?;
    }

    for (title, count, minutes) in [(&forge, 1, 4), (&anvil, 2, 11)] {
        app.halogen()
            .panel::<Press>()
            .tenant(title)
            .query([("sort", "-posts_count")])
            .index::<RosterResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("records.data.0.id", writer.id)
            .equals("records.data.0.posts_count", count)
            .equals("records.data.0.posts_sum_reading_time", minutes);
    }
    Ok(())
}

#[laravel::test(app = with_press)]
async fn a_writer_of_two_titles_sorts_by_what_they_wrote_for_the_open_one(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let admin = staff(Role::Admin).await?;
    let short = User::factory().author().create().await?;
    let long = User::factory().author().create().await?;
    for writer in [&short, &long] {
        writer.publications().attach([forge.id, anvil.id]).await?;
    }
    for (title, writer, reading_time) in [
        (&forge, &short, 1_000),
        (&forge, &long, 2_000),
        (&anvil, &short, 9_000),
        (&anvil, &long, 3_000),
    ] {
        create!(Post::factory() { publication: title, user: writer, reading_time: reading_time }).await?;
    }

    for (title, first, second) in [(&forge, &long, &short), (&anvil, &short, &long)] {
        app.halogen()
            .panel::<Press>()
            .tenant(title)
            .query([("sort", "-posts_sum_reading_time")])
            .index::<RosterResource>()
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("records.data.0.id", first.id)
            .equals("records.data.1.id", second.id);
    }
    Ok(())
}

#[laravel::test(app = with_press)]
async fn the_desk_writes_a_byline_and_removes_only_its_membership(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let anvil = anvil().await?;
    let admin = staff(Role::Admin).await?;
    let writer = User::factory().author().create().await?;
    writer.publications().attach([forge.id, anvil.id]).await?;
    let desk = app.halogen().panel::<Press>().tenant(&forge);
    let writes = app.resolve::<Writes>().await;
    let rename = || desk.update::<RosterResource>(writer.id, FormData::new().set(User::name, "Mai"));
    let remove = || desk.call_action::<RosterResource, DeleteAction>(writer.id, ());
    rename()
        .acting_as(&admin)
        .precognitive()
        .await
        .assert_successful_precognition();
    remove()
        .acting_as(&admin)
        .precognitive()
        .await
        .assert_successful_precognition();
    assert!(writes.calls.lock().unwrap().is_empty());
    assert_eq!(User::find_or_fail(writer.id).await?.name, writer.name);
    assert_eq!(writer.publications().query().count().await?, 2);

    rename().acting_as(&admin).await.assert_redirect();
    assert_eq!(User::find_or_fail(writer.id).await?.name, "By Mai");
    remove().acting_as(&admin).await.assert_redirect();
    assert_eq!(*writes.calls.lock().unwrap(), ["save", "delete"]);
    assert_eq!(User::find_or_fail(writer.id).await?.name, "By Mai");
    assert_eq!(writer.publications().query().pluck(Publication::id).await?, [anvil.id]);
    Ok(())
}
