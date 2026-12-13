//! The titles through the newsroom's HTTP API: a token of a staff member who works for both titles
//! reads The Forge's posts under The Forge's API, and a post of The Anvil's is no post there.

use app::admin::resources::PostResource;
use app::models::{Post, Role};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

#[laravel::test]
async fn a_post_of_the_anvil_is_a_404_under_the_forge_s_api(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    anvil.users().attach(&editor).await?;
    let theirs = create!(Post::factory() { publication: &anvil, title: "The Anvil's scoop" }).await?;

    app.halogen()
        .tenant(&forge)
        .api(&editor)
        .get::<PostResource>(theirs.id)
        .await
        .assert_problem_status(404);
    app.halogen()
        .tenant(&anvil)
        .api(&editor)
        .get::<PostResource>(theirs.id)
        .await
        .assert_ok();
    Ok(())
}
