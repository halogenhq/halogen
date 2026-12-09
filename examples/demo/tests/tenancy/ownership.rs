//! What a title owns, as the staff's writes under it see: a post or a reader is the title's whatever the request
//! names, a reader may subscribe to each title once, a post files under its own title's sections alone, and the reindex that a save
//! queues knows the title it ran under.

use app::admin::resources::{PostResource, SubscriberResource};
use app::jobs::ReindexPost;
use app::models::{ActivityEntry, Category, Post, Role, Subscriber, SubscriberStatus};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{ActingAsStaff, anvil, forge, staff};

#[laravel::test]
async fn a_post_written_under_the_forge_is_the_forges_whatever_the_request_names(
    app: Application,
) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;

    app.halogen()
        .tenant(&forge)
        .store::<PostResource>(
            FormData::new()
                .set(Post::title, "Async closures in practice")
                .set(Post::publication_id, anvil.id),
        )
        .acting_as_staff(&editor)
        .await
        .assert_redirect();
    let post = Post::first_where(Post::title.eq("Async closures in practice"))
        .await?
        .expect("created");
    assert_eq!(post.publication_id, forge.id);
    Ok(())
}

#[laravel::test]
async fn a_reader_subscribes_to_each_title_once(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let moderator = staff(Role::Moderator).await?;
    anvil.users().attach(&moderator).await?;
    create!(Subscriber::factory() { publication: &anvil, email: "a@example.com" }).await?;
    // A request that names The Anvil still adds the reader to The Forge.
    let store = || {
        app.halogen().tenant(&forge).store::<SubscriberResource>(
            FormData::new()
                .set(Subscriber::email, "a@example.com")
                .set(Subscriber::first_name, "An")
                .set(Subscriber::status, SubscriberStatus::Subscribed)
                .set(Subscriber::publication_id, anvil.id),
        )
    };

    // The Anvil's reader may read The Forge too, once.
    store().acting_as_staff(&moderator).await.assert_redirect();
    store()
        .submitted_from(&app.halogen().tenant(&forge).create_url::<SubscriberResource>())
        .acting_as_staff(&moderator)
        .await
        .assert_redirect_back_with_errors(&["email"]);
    let subscribed: Vec<i64> = Subscriber::query()
        .filter(Subscriber::email.eq("a@example.com"))
        .order_by(Subscriber::publication_id.asc())
        .get()
        .await?
        .into_iter()
        .map(|reader| reader.publication_id)
        .collect();
    let mut expected = vec![forge.id, anvil.id];
    expected.sort_unstable();
    assert_eq!(subscribed, expected);
    Ok(())
}

#[laravel::test]
async fn a_post_files_under_its_own_titles_sections_alone(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let ours = create!(Category::factory() { publication: &forge, name: "Compilers" }).await?;
    let theirs = create!(Category::factory() { publication: &anvil, name: "Microcontrollers" }).await?;

    let options = app
        .halogen()
        .tenant(&forge)
        .options::<PostResource>("category_id")
        .acting_as_staff(&editor)
        .await
        .assert_ok()
        .json();
    let offered: Vec<Value> = options
        .as_array()
        .map(|options| options.iter().map(|option| option["value"].clone()).collect())
        .unwrap_or_default();
    assert_eq!(offered, [json!(ours.id.to_string())]);

    let forge = &forge;
    let store = |category: i64| {
        app.halogen()
            .tenant(forge)
            .store::<PostResource>(
                FormData::new()
                    .set(Post::title, "Embassy on the RP2350")
                    .set(Post::category_id, Some(category)),
            )
            .submitted_from(&app.halogen().tenant(forge).create_url::<PostResource>())
            .acting_as_staff(&editor)
    };
    store(theirs.id)
        .await
        .assert_redirect_back_with_errors(&["category_id"]);
    assert_eq!(Post::query().count().await?, 0);
    store(ours.id).await.assert_redirect();
    assert_eq!(Post::query().count().await?, 1);
    Ok(())
}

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
