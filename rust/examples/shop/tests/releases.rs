//! The cases of a model with a column named `version`, `conformance/http/releases`, which every
//! language's Shop answers the same, on a panel and a table of its own beside Shop's.

use std::path::Path;
use std::process::ExitCode;

use app::models::User;
use app::policies::AdminPolicy;
use halogen::action::Actions;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::HttpCases;
use halogen::{Action, ActionDefinition, ActionResult, Input, Panel, PanelId};
use halogen_react::React;
use laravel::auth::{Access, policy};
use laravel::db::seeder;
use laravel::model::{create, model};
use serde::{Deserialize, Serialize};

laravel::db::migrations!(fn tables = "tests/releases");

struct Releases;

impl PanelId for Releases {
    const ID: &'static str = "releases";
}

#[model]
pub struct Release {
    pub id: i64,
    pub name: String,
    pub version: String,
    pub lock_version: i64,
}

pub struct ReleasePolicy;

#[policy]
impl ReleasePolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin()
    }

    pub fn view(user: &User, _release: &Release) -> bool {
        Self::view_any(user)
    }

    pub fn create(user: &User) -> bool {
        Self::view_any(user)
    }

    pub fn update(user: &User, _release: &Release) -> bool {
        Self::view_any(user)
    }

    pub fn delete(user: &User, _release: &Release) -> bool {
        Self::view_any(user)
    }
}

#[halogen::resource(
    model = Release,
    policy = ReleasePolicy,
    user = User,
    version = Release::lock_version,
    record_title_attribute = Release::name
)]
impl halogen::ResourceHooks for ReleaseResource {
    fn form(form: Form<Release>) -> Form<Release> {
        form.components((
            TextInput::new(Release::name).required(),
            TextInput::new(Release::version).required(),
        ))
    }

    fn infolist(infolist: Infolist<Release>) -> Infolist<Release> {
        infolist.components((
            TextEntry::new(Release::name),
            TextEntry::new(Release::version),
        ))
    }

    fn table(table: Table<Release>) -> Table<Release> {
        table.columns((
            TextColumn::new(Release::name),
            TextColumn::new(Release::version),
        ))
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Tag>()
    }
}

/// Saves the version that its modal asks for, which starts from the release's.
#[derive(Action)]
pub struct Tag;

#[derive(Input, Serialize, Deserialize)]
pub struct TagInput {
    pub version: String,
}

impl Action for Tag {
    type Model = Release;
    type User = User;
    type Input = TagInput;

    fn definition(
        definition: ActionDefinition<Release, TagInput>,
    ) -> ActionDefinition<Release, TagInput> {
        definition
            .schema([TextInput::new(TagInput::version).required()])
            .fill_with(|release, _: &User| TagInput {
                version: release.version.clone(),
            })
            .requires_version()
    }

    async fn authorize(user: &User, release: &Release) -> laravel::Result<Access> {
        Ok(ReleasePolicy::update(user, release).into())
    }

    async fn handle(
        release: &mut Release,
        _user: &User,
        input: TagInput,
    ) -> laravel::Result<ActionResult> {
        tag(release, input.version).await?;
        Ok(ActionResult::none())
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct LatestRelease {
    version: String,
}

#[halogen::page(user = User, policy = AdminPolicy::view_panel)]
impl halogen::Page for LatestPage {
    fn components(form: Form<LatestRelease>) -> Form<LatestRelease> {
        form.components((TextInput::new(LatestRelease::version).required(),))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<LatestRelease>> {
        let version = latest().await?.version;
        Ok(Some(LatestRelease { version }))
    }

    async fn version(_user: &User) -> laravel::Result<Option<String>> {
        Ok(Some(latest().await?.lock_version.to_string()))
    }

    async fn submit(_user: &User, input: LatestRelease) -> laravel::Result<ActionResult> {
        tag(&mut latest().await?, input.version).await?;
        Ok(ActionResult::none())
    }
}

async fn latest() -> laravel::Result<Release> {
    Release::query().lock_for_update().first_or_fail().await
}

async fn tag(release: &mut Release, version: String) -> laravel::Result<()> {
    let lock_version = release.lock_version + 1;
    release
        .update()
        .version(version)
        .lock_version(lock_version)
        .await?;
    Ok(())
}

#[seeder(without_events)]
async fn team_and_release() -> laravel::Result<()> {
    app::seeders::team().await?;
    create!(Release {
        name: "Halogen",
        version: "1.0",
        lock_version: 0
    })
    .await?;
    Ok(())
}

fn main() -> ExitCode {
    HttpCases::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../conformance/http"),
    )
    .only("releases")
    .acting_as_first(User::role)
    .run(|| {
        app::testing::configure(app::configure())
            .with_migrations(tables())
            .seed_once(team_and_release)
            .with_providers(|providers| {
                providers.add(
                    Panel::new(AdminPolicy::view_panel)
                        .id::<Releases>()
                        .path("/releases")
                        .renderer::<React>()
                        .resource::<ReleaseResource>()
                        .page::<LatestPage>(),
                );
            })
    })
}
