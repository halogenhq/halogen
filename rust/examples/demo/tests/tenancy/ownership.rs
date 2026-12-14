//! What a title owns, as the staff's writes under it see: the reindex that a save queues knows the title
//! it ran under. The tenant that a write takes from its URL is the HTTP case
//! `tenancy/forged-tenant-key.json`.

use app::admin::resources::PostResource;
use app::jobs::ReindexPost;
use app::models::{ActivityEntry, Post, Role};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

use crate::support::{ActingAsStaff, forge, staff};

#[laravel::test]
async fn the_reindex_that_a_save_queues_knows_its_title(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { publication: &forge, title: "Async closures in practice" }).await?;
    let save = |title: &str| {
        app.halogen()
            .tenant(&forge)
            .update::<PostResource>(post.id, FormData::new().set(Post::title, title))
            .acting_as_staff(&editor)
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
