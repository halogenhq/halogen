//! Samples for docs/production/personal-data.md.

use app::models::{DatabaseNotification, User};
use laravel::testing::prelude::*;
use test_and_deploy::personal_data::erase::erase;

#[laravel::test]
async fn a_user_goes_with_what_the_panel_keeps_about_them(
    _app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let id = user.id;
    erase(user).await?;

    assert!(User::find(id).await?.is_none());
    assert!(
        !DatabaseNotification::query()
            .filter(DatabaseNotification::user_id.eq(id))
            .exists()
            .await?
    );
    Ok(())
}
