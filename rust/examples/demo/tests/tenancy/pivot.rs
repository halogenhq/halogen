//! Records owned through a join table, with a panel of these tests, the press desk at `/press`, and its roster of the
//! staff, whom the join table of their titles links to each title they work for. The publisher shares every venue
//! between its titles, so the reference app places no record owned through a join table.

use app::models::{Publication, Role, User, UserPolicy};
use app::policies::AdminPolicy;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status, tenancy};
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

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
    async fn create_record(data: halogen::form::FormData<User>, _user: &User) -> laravel::Result<User> {
        let name = data.get(User::name).unwrap_or_default();
        let writer = create!(User::factory() { name: name }).await?;
        writer.publications().attach([tenancy::key::<Publication>()?]).await?;
        Ok(writer)
    }

    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }
}

fn with_press() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Press>()
                    .path("/press")
                    .renderer::<React>()
                    .tenant::<Publication>()
                    .resource::<RosterResource>(),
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
