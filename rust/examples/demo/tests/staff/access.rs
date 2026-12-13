//! A staff member's Access page, beside their profile: every ability that the panel checks, from
//! `Panel::abilities()`, and what the member's role gets of each, so that an admin sees what a role
//! grants before changing it.

use app::admin::pages::AccessPage;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, Panel, PanelAbility, PolicyAbility};
use laravel::testing::prelude::*;

use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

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
    assert!(
        abilities
            .iter()
            .any(resource("staff", PolicyAbility::of_record("UserPolicy", "view")))
    );
    // A resource that exports lists its policy's `export`: the mailing list's and the posts'.
    for (slug, policy) in [("subscribers", "SubscriberPolicy"), ("posts", "PostPolicy")] {
        assert!(
            abilities
                .iter()
                .any(resource(slug, PolicyAbility::new(policy, "export"))),
            "{slug} lacks its export"
        );
    }
    // A schema page lists the policy method that lets a user open it.
    assert!(
        abilities
            .iter()
            .any(|listed| matches!(listed.subject(), AbilitySubject::Page(_))
                && listed.ability() == PolicyAbility::new("AdminPolicy", "view_settings"))
    );
    // A custom page lists its own `authorize`, by its type.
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

#[laravel::test]
async fn an_admin_sees_what_a_colleagues_role_may_do(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let moderator = staff(Role::Moderator).await?;
    let author = staff(Role::Author).await?;

    let shown = app
        .halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(author.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen();
    shown
        .component("Halogen/Pages/Show")
        .missing("page.hasSubmit")
        .equals("record.abilities.posts · PostPolicy::create", "Allowed")
        .equals("record.abilities.staff · UserPolicy::create", "Denied")
        .equals("record.abilities.posts · PostPolicy::update", "Depends on the record")
        .equals("record.abilities.calendar · CalendarPage::authorize", "Allowed");

    // A moderator runs the community, and has no staff list.
    app.halogen()
        .tenant(&forge)
        .record_page::<AccessPage>(moderator.id)
        .acting_as_staff(&admin)
        .await
        .assert_halogen()
        .equals("record.abilities.staff · UserPolicy::view_any", "Denied")
        .equals("record.abilities.subscribers · SubscriberPolicy::export", "Allowed");
    Ok(())
}
