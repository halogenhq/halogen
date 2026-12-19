//! How often a page asks a policy: what a user may do to a post, its actions' states, the bulk actions that
//! take it, its pages' sub-navigation and its discussion all read one answer about each ability, and the
//! sidebar's New post item, the archive, the header's actions and the comments' form that picks a post read
//! one about whether the user lists and creates posts. The panel's `authorize_with` runs before each of its
//! checks, so it counts them.

use std::collections::BTreeMap;
use std::sync::Mutex;

use app::admin::relation_managers::CommentsRelationManager;
use app::admin::resources::{CommentResource, PostResource};
use app::models::{Post, Role, User};
use halogen::PolicyAbility;
use halogen::testing::SavedViewChoice;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

use crate::support::{draft, forge, staff};

static ASKED: Mutex<BTreeMap<&str, usize>> = Mutex::new(BTreeMap::new());

/// What was asked of the user alone.
static ASKED_OF_USER: Mutex<BTreeMap<String, usize>> = Mutex::new(BTreeMap::new());

async fn count(_user: &User, ability: PolicyAbility) -> laravel::Result<Option<bool>> {
    if ability.owner() == "PostPolicy" && ability.takes_record() {
        *ASKED.lock().unwrap().entry(ability.method()).or_default() += 1;
    }
    if ["PostPolicy", "CommentPolicy"].contains(&ability.owner()) && ["view_any", "create"].contains(&ability.method())
    {
        *ASKED_OF_USER.lock().unwrap().entry(ability.name()).or_default() += 1;
    }
    Ok(None)
}

fn asked() -> BTreeMap<&'static str, usize> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

fn asked_of_user() -> BTreeMap<String, usize> {
    std::mem::take(&mut *ASKED_OF_USER.lock().unwrap())
}

#[track_caller]
fn assert_asked_once_of_user() {
    let once = [
        "CommentPolicy::create",
        "CommentPolicy::view_any",
        "PostPolicy::create",
        "PostPolicy::view_any",
    ];
    assert_eq!(asked_of_user(), once.map(|ability| (ability.to_owned(), 1)).into());
}

fn counting() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().authorize_with(count));
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = counting)]
async fn a_page_asks_the_policy_once_about_each_post_and_ability(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    Post::factory()
        .published()
        .for_(Post::user, &editor)
        .count(3)
        .recycle(&forge)
        .create()
        .await?;

    app.halogen()
        .tenant(&forge)
        .index::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .has_count("records.data", 3);
    assert_eq!(asked(), BTreeMap::from([("delete", 3), ("update", 3), ("view", 3)]));
    assert_asked_once_of_user();

    let post = draft(&editor, "Ownership in practice").await?;
    asked();
    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(asked(), BTreeMap::from([("discuss", 1), ("update", 1), ("view", 1)]));
    assert_asked_once_of_user();

    app.halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(
        asked(),
        BTreeMap::from([("delete", 1), ("discuss", 1), ("update", 1), ("view", 1)])
    );
    assert_asked_once_of_user();

    app.halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, CommentsRelationManager>(post.id)
        .page()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_eq!(asked(), BTreeMap::from([("update", 1), ("view", 1)]));
    assert_asked_once_of_user();

    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    assert_asked_once_of_user();

    app.halogen()
        .tenant(&forge)
        .query([("tab", "spam"), ("group", "")])
        .save_view::<CommentResource>(SavedViewChoice::new("Spam").as_default())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_back();
    asked_of_user();
    app.halogen()
        .tenant(&forge)
        .index::<CommentResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to("/admin/forge/comments?group=&tab=spam");
    assert!(
        asked_of_user().is_empty(),
        "the list that the default view leaves asks nothing"
    );
    Ok(())
}
