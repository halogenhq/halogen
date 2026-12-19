//! A roles plugin's grants over the posts, through `Panel::authorize_with`: the Feature action's own
//! `authorize`, the fee field's `visible_for` and the policy's optional `share_views`, which the hook
//! answers ahead of what the code says, and which the panel lists under the posts.

use app::admin::actions::Feature;
use app::admin::resources::PostResource;
use app::models::{Post, Role, User};
use halogen::testing::SavedViewChoice;
use halogen::testing::prelude::*;
use halogen::{AbilitySubject, Panel, PolicyAbility};
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{forge, staff};

/// Lets the authors feature posts, see the writers' fees and share their views of the list, which the
/// policy keeps for the editors and the admins, and takes the same from the editors and the admins.
async fn grants(user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    let granted = ["Feature::authorize", "PostPolicy::view_fee", "PostPolicy::share_views"];
    Ok(granted
        .contains(&ability.name().as_str())
        .then_some(user.role == Role::Author))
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
async fn a_hook_answers_an_actions_own_authorize(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (author, editor) = (staff(Role::Author).await?, staff(Role::Editor).await?);
    let post = create!(Post::factory().published() { user: &author })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Feature>(post.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .call_action::<PostResource, Feature>(post.id, ())
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect();
    assert!(Post::find_or_fail(post.id).await?.featured);
    Ok(())
}

#[laravel::test(app = granting)]
async fn a_hook_answers_a_fields_visible_for(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (author, admin) = (staff(Role::Author).await?, staff(Role::Admin).await?);
    let post = create!(Post::factory() { user: &author, fee: 1_500_000 })
        .recycle(&forge)
        .await?;

    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .has("record.fee");
    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .missing("record.fee");
    Ok(())
}

#[laravel::test(app = granting)]
async fn a_hook_answers_the_policys_optional_share_views(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let (author, editor) = (staff(Role::Author).await?, staff(Role::Editor).await?);

    app.halogen()
        .tenant(&forge)
        .save_view::<PostResource>(SavedViewChoice::new("Mine").shared())
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_back();
    app.halogen()
        .tenant(&forge)
        .save_view::<PostResource>(SavedViewChoice::new("The desk's").shared())
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn the_panel_lists_the_posts_actions_fields_and_optional_methods(_app: Application) -> laravel::Result<()> {
    let panel = laravel::resolve::<Panel<User>>().await?;
    let posts: Vec<_> = panel
        .abilities()
        .into_iter()
        .filter(|ability| ability.subject() == &AbilitySubject::Resource("posts".to_owned()))
        .collect();
    for (name, takes_record) in [
        ("Feature::authorize", true),
        ("PostPolicy::view_fee", false),
        ("PostPolicy::share_views", false),
        ("PostPolicy::discuss", true),
    ] {
        let listed = posts
            .iter()
            .find(|ability| ability.ability().name() == name)
            .unwrap_or_else(|| panic!("the posts lack {name}"));
        assert_eq!(listed.ability().takes_record(), takes_record, "{name}");
        assert_eq!(listed.label(), "posts");
    }
    Ok(())
}
