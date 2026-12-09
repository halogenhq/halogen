//! What each role may see of the posts' form and list, kept in `tests/snapshots/posts.<role>.json`:
//! a change to what one role sees, such as the writer's fee that only admins see, shows in that
//! role's file alone.

use app::admin::resources::PostResource;
use app::models::{Role, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

use crate::support::forge;

/// Asserts the snapshot of the posts' schema as a staff member with `role` sees it.
async fn assert_snapshot(role: Role) -> laravel::Result<()> {
    let forge = forge().await?;
    let user = User::factory()
        .has(User::publications, &forge)
        .role(role)
        .create()
        .await?;
    assert_schema_snapshot::<PostResource>(&user, role).await
}

#[laravel::test]
async fn an_admin_sees_the_whole_post(_app: Application) -> laravel::Result<()> {
    assert_snapshot(Role::Admin).await
}

#[laravel::test]
async fn an_editor_sees_the_post_without_its_fee(_app: Application) -> laravel::Result<()> {
    assert_snapshot(Role::Editor).await
}

#[laravel::test]
async fn an_author_sees_their_own_posts(_app: Application) -> laravel::Result<()> {
    assert_snapshot(Role::Author).await
}

#[laravel::test]
async fn a_contributor_sees_their_own_posts(_app: Application) -> laravel::Result<()> {
    assert_snapshot(Role::Contributor).await
}

#[laravel::test]
async fn a_moderator_sees_the_posts(_app: Application) -> laravel::Result<()> {
    assert_snapshot(Role::Moderator).await
}
