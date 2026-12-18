//! The Backup plugin, the crate `halogen-backup`: the admins see the magazine's archives and the card of
//! their disk at the Administration desk, and the rest of the staff see none of it. The crate's own tests
//! cover the runs, the downloads and the cards.

use app::admin::backup::backup;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;

use crate::support::Masthead;

#[test]
fn the_backup_plugin_conforms() {
    assert_plugin_conforms::<User, React>(backup());
}

#[laravel::test]
async fn the_admins_see_the_backups_and_the_rest_of_the_staff_dont(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    app.get("/admin/forge/backups")
        .acting_as_past_challenge(&masthead.admin)
        .await
        .assert_ok()
        .assert_halogen();
    for member in [&masthead.editor, &masthead.viewer] {
        app.get("/admin/forge/backups")
            .acting_as_past_challenge(member)
            .await
            .assert_forbidden();
    }
    Ok(())
}
