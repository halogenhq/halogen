//! What a title owns, as the staff's writes under it see: the reindex that a save queues knows the title
//! it ran under, and waits for the transaction that dispatched it, and code that knows no title model, as a
//! plugin's, names the title by its identity. The tenant that a write takes from its URL is the HTTP case
//! `tenancy/forged-tenant-key.json`.

use app::admin::resources::PostResource;
use app::jobs::ReindexPost;
use app::models::{ActivityEntry, Post, Role, User};
use halogen::macro_support::enqueue;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{db, queue};

use crate::support::{forge, staff};

#[laravel::test]
async fn the_reindex_that_a_save_queues_knows_its_title(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { publication: &forge, title: "Async closures in practice" }).await?;
    let save = |title: &str| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, FormData::new().set(Post::title, title))
            .acting_as_past_challenge(&editor)
    };

    // The save queues the reindex, which carries the post alone: the title comes with the request's context.
    let queue = queue::fake();
    save("Async closures, in practice").await.assert_redirect();
    queue
        .assert_pushed_times::<ReindexPost>(1)
        .assert_pushed_where::<ReindexPost>(|reindex| reindex.post_id == post.id);
    drop(queue);

    // As the queue runs it, the reindex reads the title with `halogen::tenancy::key` and notes it in the log.
    save("Async closures in practice").await.assert_redirect();
    let noted = ActivityEntry::query()
        .filter(ActivityEntry::event.eq("reindexed"))
        .filter(ActivityEntry::record_key.eq(post.id.to_string()))
        .first()
        .await?
        .expect("the reindex is noted");
    assert_eq!(noted.tenant, Some(forge.id.to_string()));
    Ok(())
}

#[laravel::test]
async fn a_dispatch_in_a_transaction_runs_after_its_commit_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let dispatch = || enqueue(queue::dispatch(ReindexPost { post_id: 1 }));
    let noted = async || {
        ActivityEntry::query()
            .filter(ActivityEntry::event.eq("reindexed"))
            .count()
            .await
    };

    app.halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            let rolled_back = db::transaction(async |_| {
                dispatch().await?;
                Err::<(), _>(laravel::abort_with(409, "The save was refused."))
            })
            .await;
            assert_eq!(rolled_back.expect_err("the transaction's error").status(), 409);
            assert_eq!(noted().await?, 0, "a rollback discards the dispatch");

            db::transaction(async |_| {
                dispatch().await?;
                assert_eq!(noted().await?, 0, "the dispatch waits for the commit");
                Ok(())
            })
            .await?;
            assert_eq!(noted().await?, 1);
            Ok(())
        })
        .await
}

#[laravel::test]
async fn code_that_knows_no_title_model_names_the_title_by_its_identity(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    assert_eq!(halogen::tenancy::id(), None, "no title outside a request of one");
    app.halogen::<User>()
        .tenant(&forge)
        .scope(async || {
            assert_eq!(halogen::tenancy::id(), Some(format!("Publication:{}", forge.id)));
            Ok(())
        })
        .await
}
