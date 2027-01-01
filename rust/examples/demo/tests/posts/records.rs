//! The posts as code outside the panel's pages reaches them for a staff member, through
//! `AnyPanel::records`: the same scope, policy, form and hooks, with a refusal of its own for each
//! reason.

use app::models::{ActivityEntry, Post, Role, User};
use halogen::json::{Map, Value};
use halogen::records::{ListQuery, RecordSelection, ResourceError, RunResult, RunTarget, UserRecords};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{draft, forge, staff};

/// Runs `call` on The Forge's posts as `user` reaches them.
async fn reached<R>(
    app: &Application,
    user: &User,
    call: impl AsyncFnOnce(UserRecords<'_, User>) -> laravel::Result<R>,
) -> laravel::Result<R> {
    app.halogen::<User>()
        .tenant(&forge().await?)
        .scope(async || {
            let panel = halogen::panel::<User>().await?;
            call(panel.records(user, "posts").await?).await
        })
        .await
}

fn values(values: Value) -> Map<String, Value> {
    match values {
        Value::Object(values) => values,
        other => unreachable!("{other} isn't an object"),
    }
}

#[laravel::test]
async fn a_writer_s_script_files_a_post_and_never_saves_over_another_save(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    reached(&app, &author, async |posts| {
        let filed = posts.create(values(json!({ "title": "Pinning in practice" }))).await?;
        assert_eq!(filed.title.as_deref(), Some("Pinning in practice"));

        let read = posts.read(&filed.key).await?;
        assert_eq!(read.title.as_deref(), Some("Pinning in practice"));
        let saved = values(json!({ "title": "Pinning, in practice" }));
        posts.update(&filed.key, read.version.clone(), saved).await?;

        let overtaken = posts
            .update(&filed.key, read.version.clone(), values(json!({ "title": "Pin" })))
            .await;
        let Err(ResourceError::Stale(stale)) = overtaken else {
            panic!("the post moved on: {overtaken:?}");
        };
        assert_eq!(stale.to_string(), "The post has changed. Reload and try again.");
        assert_eq!(
            stale.values.expect("the post's values")["title"],
            "Pinning, in practice"
        );
        assert_ne!(stale.version, read.version);

        // Without a version, the save goes through whatever came before it.
        posts
            .update(&filed.key, None, values(json!({ "title": "Pin" })))
            .await?;
        assert_eq!(posts.read(&filed.key).await?.title.as_deref(), Some("Pin"));
        Ok(())
    })
    .await
}

#[laravel::test]
async fn a_writer_lists_and_reads_their_own_posts_alone(app: Application) -> laravel::Result<()> {
    let (author, editor) = (staff(Role::Author).await?, staff(Role::Editor).await?);
    let own = draft(&author, "Arenas without tears").await?;
    let other = draft(&editor, "Arenas, the editor's cut").await?;
    reached(&app, &author, async |posts| {
        let found = posts.list(ListQuery::default()).await?;
        let keys: Vec<&str> = found.records.iter().map(|post| post.key.as_str()).collect();
        assert_eq!((keys, found.count), (vec![own.id.to_string().as_str()], Some(1)));

        let hidden = posts.read(&other.id.to_string()).await;
        assert!(matches!(hidden, Err(ResourceError::NotFound)), "{hidden:?}");
        let unknown = posts.list(ListQuery::new().sort("fee")).await;
        assert!(
            matches!(&unknown, Err(ResourceError::Invalid(invalid)) if invalid.errors().contains_key("sort")),
            "{unknown:?}"
        );
        Ok(())
    })
    .await
}

#[laravel::test]
async fn each_refusal_says_why_and_writes_nothing(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let published = create!(Post::factory().published() { user: &author, title: "Live" })
        .recycle(&forge().await?)
        .await?;
    let key = published.id.to_string();
    reached(&app, &author, async |posts| {
        let locked = posts.update(&key, None, values(json!({ "title": "Changed" }))).await;
        assert!(
            matches!(&locked, Err(ResourceError::Refused(reason)) if reason == "An editor changes a post once it's published"),
            "{locked:?}"
        );
        for denied in [posts.check_delete(&key, None).await, posts.delete(&key, None).await] {
            assert!(
                matches!(&denied, Err(ResourceError::Forbidden(Some(reason))) if reason == "Unpublish the post before deleting it"),
                "{denied:?}"
            );
        }
        let untitled = posts.create(values(json!({ "title": "" }))).await;
        assert!(
            matches!(&untitled, Err(ResourceError::Invalid(invalid)) if invalid.errors().contains_key("title")),
            "{untitled:?}"
        );
        let target = RunTarget::Record {
            key: key.clone(),
            version: None,
        };
        let unknown = posts.run("archive", target, Map::new()).await;
        assert!(matches!(unknown, Err(ResourceError::NotFound)), "{unknown:?}");
        Ok(())
    })
    .await?;
    assert_eq!(Post::find_or_fail(published.id).await?.title, "Live");
    Ok(())
}

#[laravel::test]
async fn an_action_is_checked_without_running_and_then_runs(app: Application) -> laravel::Result<()> {
    let (author, editor) = (staff(Role::Author).await?, staff(Role::Editor).await?);
    let (ready, dropped) = (
        draft(&author, "Error handling, revisited").await?,
        draft(&author, "Abandoned").await?,
    );
    let keys = [ready.id.to_string(), dropped.id.to_string()];
    reached(&app, &editor, async |posts| {
        let target = RunTarget::Record {
            key: keys[0].clone(),
            version: posts.read(&keys[0]).await?.version,
        };
        let publish = posts.check_run("publish", &target, Map::new()).await?;
        assert!(publish.requires_version && publish.requires_confirmation);
        assert!(!Post::find_or_fail(ready.id).await?.published);

        let ran = posts.run("publish", target.clone(), Map::new()).await?;
        assert!(matches!(ran, RunResult::Ran(_)), "{ran:?}");
        assert!(Post::find_or_fail(ready.id).await?.published);
        let again = posts.run("publish", target, Map::new()).await;
        assert!(again.is_err(), "the post moved on: {again:?}");

        // The published post stays, as the policy has it.
        let selection = RunTarget::Records {
            selection: RecordSelection::Keys(keys.to_vec()),
            versions: Default::default(),
        };
        let RunResult::Outcome(outcome) = posts.run("delete", selection, Map::new()).await? else {
            panic!("a bulk action answers for each record");
        };
        assert_eq!((outcome.total(), outcome.succeeded(), outcome.failed()), (2, 1, 0));
        Ok(())
    })
    .await?;
    assert!(Post::find(ready.id).await?.is_some());
    assert!(Post::find(dropped.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn an_action_that_reveals_a_value_runs_on_the_pages_alone(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Quotes to check").await?;
    reached(&app, &editor, async |posts| {
        let target = || RunTarget::Record {
            key: post.id.to_string(),
            version: None,
        };
        let refused = [
            posts.check_run("share-preview", &target(), Map::new()).await.map(drop),
            posts.run("share-preview", target(), Map::new()).await.map(drop),
        ];
        for refused in refused {
            assert!(
                matches!(&refused, Err(ResourceError::Failed(error)) if error.status().as_u16() == 406),
                "{refused:?}"
            );
        }
        Ok(())
    })
    .await?;
    let ran = ActivityEntry::query().filter(ActivityEntry::event.eq("share-preview"));
    assert_eq!(ran.count().await?, 0, "a refused run makes no value");
    Ok(())
}
