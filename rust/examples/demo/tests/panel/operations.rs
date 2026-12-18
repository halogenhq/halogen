//! The Operations plugin, the crate `halogen-operations`: the editors and the admins see the queue, the
//! failed jobs, the batches, the workflows' runs and the schedule's tasks in the Operations cluster, and
//! the rest of the staff see none of it. The crate's own tests cover the cards, the lists and the actions.

use app::admin::operations::operations;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::testing::prelude::*;

use crate::support::Masthead;

const PAGES: [&str; 5] = ["queues", "failed-jobs", "batches", "workflow-runs", "schedule"];

#[test]
fn the_operations_plugin_conforms() {
    assert_plugin_conforms::<User, React>(operations());
}

#[laravel::test]
async fn the_editors_and_the_admins_see_the_queued_work_and_the_viewers_dont(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    for page in PAGES {
        let url = format!("/admin/forge/operations/{page}");
        for member in [&masthead.admin, &masthead.editor] {
            app.get(&url)
                .acting_as_past_challenge(member)
                .await
                .assert_ok()
                .assert_halogen();
        }
        for member in [&masthead.author, &masthead.viewer] {
            app.get(&url).acting_as_past_challenge(member).await.assert_forbidden();
        }
    }
    Ok(())
}
