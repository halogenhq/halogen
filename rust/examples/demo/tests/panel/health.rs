//! The Health plugin, the crate `halogen-health`: the admins see what the magazine runs on and how it
//! held on the last mornings, run the checks again, and find the page in the Administration desk. The
//! rest of the staff see none of it. The crate's own tests cover the checks' cards and its summary.

use app::admin::health::health;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_health::{HealthChecks, HealthPage, HealthSummary, RunHealthChecks};
use halogen_react::React;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

use crate::support::{Masthead, forge};

#[test]
fn the_health_plugin_conforms() {
    assert_plugin_conforms::<User, React>(health());
}

#[laravel::test]
async fn the_admins_see_the_last_mornings_and_run_the_checks(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = Masthead::hire().await?.admin;
    app.seed(app::seeders::health).await;
    let page = app
        .get("/admin/forge/health")
        .acting_as_past_challenge(&admin)
        .await
        .assert_ok()
        .assert_halogen();
    let checks = page.widget_data::<HealthChecks<User>>().await;
    let labels: Vec<_> = checks.stats.iter().map(|stat| stat.label.as_str()).collect();
    assert_eq!(labels, ["Database", "Cache", "Disk space used"]);
    page.equals("table.records.total", 3)
        .equals("table.records.data.0.status", "passed")
        .equals("table.records.data.1.status", "warning")
        .equals("table.records.data.1.problems", "Disk space used");
    let last: Timestamp = page
        .prop("table.records.data.0.finished_at")
        .and_then(|at| at.as_str()?.parse().ok())
        .expect("the last run has an end");
    assert!(last < Timestamp::now(), "the last run is to come");

    app.halogen()
        .tenant(&forge)
        .call_page_action::<HealthPage<User>, RunHealthChecks>(())
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();
    app.get("/admin/forge/health")
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals("table.records.total", 4);
    Ok(())
}

#[laravel::test]
async fn the_rest_of_the_staff_see_no_health(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    for member in [&masthead.editor, &masthead.author, &masthead.viewer] {
        app.get("/admin/forge/health")
            .acting_as_past_challenge(member)
            .await
            .assert_forbidden();
    }
    // The home page is the editor-in-chief's morning, which leaves the summary out for everyone.
    app.get("/admin/forge")
        .acting_as_past_challenge(&masthead.admin)
        .await
        .assert_halogen()
        .assert_widget_hidden::<HealthSummary<User>>();
    Ok(())
}
