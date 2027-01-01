//! A roles plugin's grants over the panel's own abilities, through `Panel::authorize_with`: its access rule,
//! the sidebar's New post item and the Activity page, each of which the hook answers ahead of its policy method.

use app::models::{Role, User};
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, Panel, PolicyAbility};
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

/// Keeps the board's viewers out of the panel, and gives the authors the Activity page and keeps the
/// sidebar's New post from them, against what the policies say.
async fn grants(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok(match (ability.name().as_str(), user.role) {
        ("AdminPolicy::view_panel", Role::Viewer) => Some(false),
        ("AdminPolicy::view_activity", Role::Author) => Some(true),
        ("PostPolicy::create", Role::Author) => Some(false),
        _ => None,
    })
}

fn granting() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().authorize_with(grants));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = granting)]
async fn a_hook_answers_the_access_rule_the_navigation_and_the_activity_page(app: Application) -> laravel::Result<()> {
    forge().await?;
    let (viewer, author, editor) = (
        staff(Role::Viewer).await?,
        staff(Role::Author).await?,
        staff(Role::Editor).await?,
    );

    app.get("/admin/forge/activity")
        .acting_as_past_challenge(&viewer)
        .await
        .assert_forbidden();
    app.get("/admin/forge/activity")
        .acting_as_past_challenge(&author)
        .await
        .assert_ok();
    app.get("/admin/forge/activity")
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();

    for (member, offered) in [(&author, false), (&editor, true)] {
        let page = app
            .get("/admin/forge")
            .acting_as_past_challenge(member)
            .await
            .assert_halogen();
        let sidebar = page.prop("panel.navigation").expect("the panel shares its navigation");
        assert_eq!(sidebar.to_string().contains("\"New post\""), offered, "{sidebar}");
    }
    Ok(())
}

#[laravel::test]
async fn the_panel_lists_its_own_abilities_first(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let abilities = panel.abilities();
    let own: Vec<String> = abilities
        .iter()
        .take_while(|ability| ability.subject() == &AbilitySubject::Panel)
        .map(|ability| ability.ability().name())
        .collect();
    for name in [
        "AdminPolicy::view_panel",
        "AdminPolicy::view_activity",
        "AdminPolicy::export_activity",
        "PostPolicy::create",
        "AdminPolicy::view_analytics",
        "AdminPolicy::view_style_guide",
        "PortalPolicy::view_portal",
        "ClearMyDrafts::authorize",
        "AdminPolicy::share_screens",
    ] {
        assert!(
            own.iter().any(|own| own == name),
            "the panel's own lack {name}: {own:?}"
        );
    }
    assert_eq!(abilities[0].label(), "The Forge");
    assert!(
        abilities
            .iter()
            .skip(own.len())
            .all(|ability| ability.subject() != &AbilitySubject::Panel),
        "the panel's own come first"
    );
    Ok(())
}
