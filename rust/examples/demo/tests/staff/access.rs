//! The abilities that a staff member's Access page lists, from `Panel::abilities()`: every ability that
//! The Forge checks, the panel's own, its resources' and its pages', which the HTTP case
//! `resources/access.json` lists whole with what a role gets of each. The page is the admins', by its own
//! policy method, which a roles plugin's hook answers ahead of the policy.

use app::admin::pages::AccessPage;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, Panel, PanelAbility, PolicyAbility};
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

fn resource(slug: &str, ability: PolicyAbility) -> impl Fn(&PanelAbility) -> bool + '_ {
    move |listed| listed.subject() == &AbilitySubject::Resource(slug.to_owned()) && listed.ability() == ability
}

#[laravel::test]
async fn the_panel_lists_every_ability_that_the_forge_checks(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let abilities = panel.abilities();

    for ability in [
        PolicyAbility::new("PostPolicy", "view_any"),
        PolicyAbility::new("PostPolicy", "create"),
        PolicyAbility::of_record("PostPolicy", "view"),
        PolicyAbility::of_record("PostPolicy", "update"),
        PolicyAbility::of_record("PostPolicy", "delete"),
    ] {
        assert!(
            abilities.iter().any(resource("posts", ability)),
            "posts lacks {ability:?}"
        );
    }
    // A resource that exports lists its policy's `export`: the mailing list's and the posts'.
    for (slug, policy) in [("subscribers", "SubscriberPolicy"), ("posts", "PostPolicy")] {
        assert!(
            abilities
                .iter()
                .any(resource(slug, PolicyAbility::new(policy, "export"))),
            "{slug} lacks its export"
        );
    }
    // The staff list their record page's own policy, the optional method that revokes a colleague's AI
    // access, and the ability of the role field's `editable_for`.
    for ability in [
        PolicyAbility::of_record("UserPolicy", "view"),
        PolicyAbility::of_record("UserPolicy", "view_access"),
        PolicyAbility::of_record("UserPolicy", "revoke_ai_access"),
        PolicyAbility::new("UserPolicy", "assign_role"),
    ] {
        assert!(
            abilities.iter().any(resource("staff", ability)),
            "staff lacks {ability:?}"
        );
    }
    // A schema page lists the policy method that lets a user open it, and a custom page its own
    // `authorize`, by its type.
    assert!(
        abilities
            .iter()
            .any(|listed| matches!(listed.subject(), AbilitySubject::Page(_))
                && listed.ability() == PolicyAbility::new("AdminPolicy", "view_settings"))
    );
    assert!(abilities.iter().any(
        |listed| listed.subject() == &AbilitySubject::Page("calendar".to_owned())
            && listed.ability() == PolicyAbility::new("CalendarPage", "authorize")
    ));
    // Each is listed once.
    let mut unique = abilities.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), abilities.len());
    Ok(())
}

/// Gives the editors the Access page and takes it from the admins, against the page's policy.
async fn grants(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    Ok((ability.name() == "UserPolicy::view_access").then_some(user.role == Role::Editor))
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

#[laravel::test]
async fn only_the_admins_open_the_access_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (admin, editor, author) = (
        staff(Role::Admin).await?,
        staff(Role::Editor).await?,
        staff(Role::Author).await?,
    );
    app.halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(author.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("record.abilities.posts · PostPolicy::create", "Allowed");
    app.halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(author.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = granting)]
async fn a_hook_answers_the_access_pages_own_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (admin, editor, author) = (
        staff(Role::Admin).await?,
        staff(Role::Editor).await?,
        staff(Role::Author).await?,
    );
    app.halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(author.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok();
    app.halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(author.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_forbidden();
    Ok(())
}
