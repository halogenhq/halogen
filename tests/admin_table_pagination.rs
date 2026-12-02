use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::admin::resources::UserResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

/// Counts the queries that count the users from now on.
fn user_counts() -> Arc<AtomicUsize> {
    let counts = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&counts);
    laravel::db::listen(move |query| {
        let sql = query.sql.to_lowercase();
        if sql.contains("count(") && sql.contains("\"users\"") {
            seen.fetch_add(1, Ordering::SeqCst);
        }
    });
    counts
}

#[laravel::test]
async fn a_page_past_the_last_shows_the_last_page_and_counts_once(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    User::factory().count(11).create().await?;
    let counts = user_counts();

    app.halogen()
        .query([("page", 999)])
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("records.current_page", 2)
        .equals("records.last_page", 2)
        .equals("records.total", 12)
        .equals("records.from", 11)
        .has_count("records.data", 2);
    assert_eq!(counts.load(Ordering::SeqCst), 1);
    Ok(())
}

#[laravel::test]
async fn the_schema_sends_the_page_sizes_and_the_selection_limit(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .index::<UserResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("resource.table.paginationPageOptions", json!([10, 25, 50, 100]))
        .equals("resource.table.defaultPaginationPageOption", 10)
        .equals("resource.table.maxSelectableRecords", 1000)
        .missing("resource.table.selectCurrentPageOnly")
        .has("records.links");
    Ok(())
}
