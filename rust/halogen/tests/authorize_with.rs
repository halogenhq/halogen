//! `Panel::authorize_with`, which no page of the reference app uses until a roles plugin does: its
//! hooks answer before the panel's policy checks and a custom page's `authorize`, a denial wins over
//! a policy that allows, and a hook that lets the policy decide changes nothing.

use halogen::custom::CustomPage;
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, AssetModule, Page, Panel, PolicyAbility, Renderer, any_user, schema};
use laravel::auth::{Access, Authenticatable, UserProvider, policy};
use laravel::embed::Embedded;
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::testing::prelude::*;
use serde::Serialize;

#[path = "support/renderer/mod.rs"]
mod renderer;

use renderer::Fixture;

#[derive(Clone, Serialize)]
pub struct User {
    id: i64,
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

/// The session guard's provider, which finds no user: each request is sent `acting_as` its user.
struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, _id: &i64) -> laravel::Result<Option<User>> {
        Ok(None)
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

/// A user whom the hook denies the report.
const DENIED: User = User { id: 7 };
/// A user whom the hook leaves to the policy.
const DECIDED_BY_POLICY: User = User { id: 8 };

struct ReportPolicy;

#[policy]
impl ReportPolicy {
    /// Everyone opens the report.
    pub fn view(_user: &User) -> bool {
        true
    }
}

#[halogen::page(policy = ReportPolicy::view, user = User, title = "Report")]
impl ReportPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A custom page that lets everyone in, drawn by the fixture's `Reports` component.
struct DeskPage;

impl CustomPage for DeskPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "desk";

    fn title() -> Label {
        "Desk".into()
    }

    async fn authorize(_user: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}

/// Denies the user 7 the report and the desk, and lets the policy decide the rest.
async fn denies_the_report(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    let is_denied =
        ability == PolicyAbility::new("ReportPolicy", "view") || ability == PolicyAbility::new("DeskPage", "authorize");
    Ok((is_denied && user.id == DENIED.id).then_some(false))
}

/// A hook that lets the policy decide every ability.
async fn passes(_user: &User, _ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok(None)
}

fn panel() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .page::<ReportPage>()
        .custom_page::<DeskPage>()
        .asset_module(
            AssetModule::embedded::<Fixture>(
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
        .authorize_with(passes)
        .authorize_with(denies_the_report)
}

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_services(|app| {
            app.instance(Users);
        })
        .with_auth(|auth, _| {
            auth.session::<Users>();
        })
        .with_providers(|providers| {
            providers.add(panel());
        })
}

fn create() -> Application {
    configure().create()
}

#[laravel::test(app = create)]
async fn a_hook_that_denies_wins_over_a_policy_that_allows(app: Application) {
    app.halogen()
        .page::<ReportPage>()
        .acting_as(&DENIED)
        .await
        .assert_status(403);
    app.halogen()
        .page::<ReportPage>()
        .acting_as(&DECIDED_BY_POLICY)
        .await
        .assert_ok();
    app.get("/admin/desk").acting_as(&DENIED).await.assert_status(403);
    app.get("/admin/desk").acting_as(&DECIDED_BY_POLICY).await.assert_ok();
}

#[laravel::test(app = create)]
async fn the_panel_lists_the_pages_ability(_app: Application) {
    let panel = laravel::resolve::<Panel<User>>().await.unwrap();
    let abilities = panel.abilities();
    assert_eq!(abilities.len(), 2);
    assert_eq!(abilities[0].subject(), &AbilitySubject::Page("report".to_owned()));
    assert_eq!(abilities[0].ability(), PolicyAbility::new("ReportPolicy", "view"));
    assert_eq!(panel.allows(&DENIED, &abilities[0]).await.unwrap(), Some(false));
    assert_eq!(
        panel.allows(&DECIDED_BY_POLICY, &abilities[0]).await.unwrap(),
        Some(true)
    );
    assert_eq!(ReportPage::ABILITY, Some(PolicyAbility::new("ReportPolicy", "view")));

    // A custom page lists its own `authorize`, by its type.
    assert_eq!(abilities[1].subject(), &AbilitySubject::Page("desk".to_owned()));
    assert_eq!(abilities[1].ability(), PolicyAbility::new("DeskPage", "authorize"));
    assert_eq!(panel.allows(&DENIED, &abilities[1]).await.unwrap(), Some(false));
    assert_eq!(
        panel.allows(&DECIDED_BY_POLICY, &abilities[1]).await.unwrap(),
        Some(true)
    );
}
