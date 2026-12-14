//! The abilities that a staff member's Access page lists, from `Panel::abilities()`: every ability that
//! The Forge checks. What a role gets of each is the HTTP case `resources/access.json`.

use app::models::User;
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, Panel, PanelAbility, PolicyAbility};
use laravel::testing::prelude::*;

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
