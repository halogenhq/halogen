//! `Panel::authorize_with`, which no page of the reference app uses until a roles plugin does: its
//! hooks answer before the panel's policy checks and a custom page's `authorize`, a denial wins over
//! a policy that allows, and a hook that lets the policy decide changes nothing.

use halogen::custom::CustomPage;
use halogen::form::Form;
use halogen::i18n::Label;
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, AssetModule, Page, Panel, PanelPage, PolicyAbility, any_user};
use laravel::auth::{Access, policy};
use laravel::testing::prelude::*;

pub mod support;

use support::User;
use support::renderer::Fixture;

/// A user whom the hook denies the report.
const DENIED: User = User::new(7, "Ada");
/// A user whom the hook leaves to the policy.
const DECIDED_BY_POLICY: User = User::new(8, "Bob");

struct ReportPolicy;

#[policy]
impl ReportPolicy {
    /// Everyone opens the report.
    pub fn view(_user: &User) -> bool {
        true
    }
}

#[halogen::page(policy = ReportPolicy::view, user = User, title = "Report")]
impl halogen::Page for ReportPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }
}

/// A custom page that lets everyone in, drawn by the fixture's `Reports` component.
struct DeskPage;

impl PanelPage for DeskPage {
    type User = User;
    const SLUG: &'static str = "desk";

    fn title() -> Label {
        "Desk".into()
    }
}

impl CustomPage for DeskPage {
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const OWNER: &'static str = "DeskPage";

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
            AssetModule::embedded(
                Fixture,
                "extensions",
                laravel::embed!("tests/support/renderer/extensions"),
                "extensions.js",
            )
            .pages(["Reports"]),
        )
        .authorize_with(passes)
        .authorize_with(denies_the_report)
}

fn create() -> Application {
    support::create(panel())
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
    assert_eq!(ReportPage::ability(), Some(PolicyAbility::new("ReportPolicy", "view")));

    // A custom page lists its own `authorize`, by the type that it names.
    assert_eq!(abilities[1].subject(), &AbilitySubject::Page("desk".to_owned()));
    assert_eq!(abilities[1].ability(), PolicyAbility::new("DeskPage", "authorize"));
    assert_eq!(panel.allows(&DENIED, &abilities[1]).await.unwrap(), Some(false));
    assert_eq!(
        panel.allows(&DECIDED_BY_POLICY, &abilities[1]).await.unwrap(),
        Some(true)
    );
}
