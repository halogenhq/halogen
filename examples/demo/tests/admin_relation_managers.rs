//! Relation managers (P9): the user edit page manages the user's posts and reviews, and the post
//! edit page its tags. Each manager keeps to the post and tag resources' scopes and policies, and
//! authorizes the owner as its page does.

use app::admin::relation_managers::{PostsRelationManager, ReviewedPostsRelationManager, TagsRelationManager};
use app::admin::resources::{PostResource, UserResource};
use app::models::{Category, Post, Tag, User};
use halogen::Status;
use halogen::action::{AssociateAction, AttachAction, DeleteAction, DetachAction, DissociateAction};
use halogen::events::ActionRan;
use halogen::testing::prelude::*;
use laravel::event;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn user(email: &str) -> laravel::Result<User> {
    let email = email.to_owned();
    User::factory()
        .state(move |user, _| user.email(email.clone()))
        .create()
        .await
}

async fn post(author: &User, title: &str) -> laravel::Result<Post> {
    let title = title.to_owned();
    Post::factory()
        .for_(Post::user, author)
        .state(move |post, _| post.title(title.clone()))
        .create()
        .await
}

/// The panel's asset version, which a partial reload sends.
async fn version(app: &Application, user: &User) -> String {
    let page = app.get("/admin").acting_as(user).await;
    page.assert_inertia().page().version.clone()
}

/// The titles of the records of a manager's table, in its order.
fn titles(page: &AssertableHalogenPage, prop: &str, title: &str) -> Vec<String> {
    page.prop(&format!("{prop}.records.data"))
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the page has the table of `{prop}`"))
        .iter()
        .map(|record| record[title].as_str().unwrap_or_default().to_owned())
        .collect()
}

#[laravel::test]
async fn a_managers_table_loads_when_its_tab_asks_for_it(app: Application) -> laravel::Result<()> {
    let owner = user("owner@example.test").await?;
    let other = user("other@example.test").await?;
    post(&owner, "First").await?;
    post(&owner, "Second").await?;
    post(&other, "Someone else's").await?;
    let posts = app
        .halogen::<User>()
        .relation_manager::<UserResource, PostsRelationManager>(owner.id);

    // The first response lists the tabs, without their tables.
    let page = app.halogen().edit::<UserResource>(owner.id).acting_as(&owner).await;
    page.assert_halogen()
        .equals(
            "relationManagers",
            json!([
                { "name": "posts", "label": "Posts", "icon": "newspaper" },
                { "name": "reviewed_posts", "label": "Reviews", "icon": "clipboard-check" },
            ]),
        )
        .missing(&posts.prop())
        .missing("relationManager:reviewed_posts");

    // The tab's `<WhenVisible>` asks for its table alone.
    let version = version(&app, &owner).await;
    let reload = posts.reload(&version).acting_as(&owner).await;
    reload.assert_ok();
    let reload = reload.assert_halogen();
    reload
        .missing("record")
        .missing("relationManager:reviewed_posts")
        .equals(&format!("{}.resource.slug", posts.prop()), "posts")
        .equals(&format!("{}.query.search", posts.prop()), Value::Null);
    let mut shown = titles(&reload, &posts.prop(), "title");
    shown.sort();
    assert_eq!(shown, ["First", "Second"], "only the owner's posts");
    let header: Vec<&Value> = reload
        .prop(&format!("{}.resource.table.headerActions", posts.prop()))
        .and_then(Value::as_array)
        .expect("header actions")
        .iter()
        .map(|action| &action["name"])
        .collect();
    assert_eq!(header, ["create"]);

    // A link to the open tab sends its table with the page, with its own query string.
    let deep = posts
        .clone()
        .search("sec")
        .page()
        .acting_as(&owner)
        .await
        .assert_halogen();
    assert_eq!(titles(&deep, &posts.prop(), "title"), ["Second"]);
    deep.equals(&format!("{}.query.search", posts.prop()), "sec");
    Ok(())
}

#[laravel::test]
async fn a_manager_creates_edits_and_deletes_the_owners_posts_and_tags_them(app: Application) -> laravel::Result<()> {
    let owner = user("writer@example.test").await?;
    let rust = Tag::create().name("Rust").await?;
    let react = Tag::create().name("React").await?;
    let posts = app
        .halogen::<User>()
        .relation_manager::<UserResource, PostsRelationManager>(owner.id);
    let from = format!("/admin/users/{}/edit?relation=posts", owner.id);

    let tags = posts.options("tags", "r").acting_as(&owner).await.json();
    assert_eq!(tags.as_array().map(Vec::len), Some(2), "{tags}");

    posts
        .store(
            FormData::new()
                .set(Post::title, "From the manager")
                .set(Post::status, "review")
                .set_relationship(Post::tags, [rust.id]),
        )
        .acting_as(&owner)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(Status::Success, "Created.");
    let created = Post::first_where(Post::title.eq("From the manager"))
        .await?
        .expect("created");
    assert_eq!(created.user_id, owner.id, "the owner's key is filled in");
    assert_eq!(created.status, "review");
    let tagged: Vec<i64> = created.tags().query().get().await?.iter().map(|tag| tag.id).collect();
    assert_eq!(tagged, [rust.id]);

    let edit = posts.edit(created.id).acting_as(&owner).await.json();
    assert_eq!(edit["record"]["title"], "From the manager");
    assert_eq!(edit["record"]["tags"], json!([rust.id.to_string()]));
    assert_eq!(edit["optionLabels"]["tags"][0]["label"], "Rust");
    assert!(edit["record"]["version"].is_string(), "{edit}");

    // Detaching one tag and attaching another goes through the edit modal's tags.
    posts
        .update(
            created.id,
            FormData::new()
                .set(Post::title, "Renamed")
                .set_relationship(Post::tags, [react.id]),
        )
        .acting_as(&owner)
        .submitted_from(&from)
        .await
        .assert_redirect_contains("/edit?relation=posts");
    let renamed = Post::find(created.id).await?.expect("kept");
    assert_eq!(renamed.title, "Renamed");
    let tagged: Vec<i64> = renamed.tags().query().get().await?.iter().map(|tag| tag.id).collect();
    assert_eq!(tagged, [react.id]);

    posts
        .call_action::<DeleteAction>(created.id)
        .acting_as(&owner)
        .submitted_from(&from)
        .await
        .assert_redirect_contains("/edit?relation=posts");
    assert!(Post::find(created.id).await?.is_none());
    assert!(Tag::find(react.id).await?.is_some(), "the tag stays");
    Ok(())
}

#[laravel::test]
async fn an_owner_the_user_cant_update_is_forbidden(app: Application) -> laravel::Result<()> {
    let editor = user("editor@example.test").await?;
    let locked = user("someone@locked.test").await?;
    let theirs = post(&locked, "Locked").await?;
    let posts = app
        .halogen::<User>()
        .relation_manager::<UserResource, PostsRelationManager>(locked.id);

    posts.page().acting_as(&editor).await.assert_status(403);
    posts
        .store(FormData::new().set(Post::title, "Sneaky"))
        .acting_as(&editor)
        .await
        .assert_status(403);
    posts.edit(theirs.id).acting_as(&editor).await.assert_status(403);
    posts
        .call_action::<DeleteAction>(theirs.id)
        .acting_as(&editor)
        .await
        .assert_status(403);
    assert!(Post::first_where(Post::title.eq("Sneaky")).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_partial_reload_by_a_user_who_lost_access_to_the_owner_is_forbidden(app: Application) -> laravel::Result<()> {
    let editor = user("editor@example.test").await?;
    let mut owner = user("owner@example.test").await?;
    post(&owner, "Mine").await?;
    let posts = app
        .halogen::<User>()
        .relation_manager::<UserResource, PostsRelationManager>(owner.id);
    let version = version(&app, &editor).await;
    posts.reload(&version).acting_as(&editor).await.assert_ok();

    owner.update().email("owner@locked.test").await?;
    posts.reload(&version).acting_as(&editor).await.assert_status(403);
    Ok(())
}

#[laravel::test]
async fn a_related_record_outside_the_related_resources_scope_is_invisible(app: Application) -> laravel::Result<()> {
    // Authors reach only their own posts through the post resource, and only their own user.
    let author = user("ann@author.test").await?;
    let other = user("bob@author.test").await?;
    let mut own = post(&author, "Own draft").await?;
    let mut foreign = post(&other, "Bob's draft").await?;
    own.update().reviewer_id(Some(author.id)).await?;
    foreign.update().reviewer_id(Some(author.id)).await?;
    let unreviewed = post(&author, "Unreviewed").await?;
    let reviews = app
        .halogen::<User>()
        .relation_manager::<UserResource, ReviewedPostsRelationManager>(author.id);

    let page = reviews.page().acting_as(&author).await.assert_halogen();
    assert_eq!(titles(&page, &reviews.prop(), "title"), ["Own draft"]);
    // The Reviews tab lists no Edit, so it edits nothing; its Dissociate reaches only the posts in scope,
    // and finds no other.
    reviews.edit(own.id).acting_as(&author).await.assert_status(403);
    reviews
        .call_action::<DissociateAction>(foreign.id)
        .acting_as(&author)
        .from(&reviews.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The record no longer exists, so nothing was saved.");
    assert_eq!(Post::find_or_fail(foreign.id).await?.reviewer_id, Some(author.id));

    // Associating offers the posts of the scope that the user doesn't review yet.
    let options = reviews.linkable::<AssociateAction>("").acting_as(&author).await.json();
    let labels: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|option| &option["label"])
        .collect();
    assert_eq!(labels, ["Unreviewed"]);
    let unrelated = post(&other, "Bob's other draft").await?;
    reviews
        .link::<AssociateAction>([unrelated.id])
        .acting_as(&author)
        .await
        .assert_status(422);
    reviews
        .link::<AssociateAction>([unreviewed.id])
        .acting_as(&author)
        .submitted_from(&reviews.page_url())
        .await
        .assert_redirect();
    let associated = Post::find(unreviewed.id).await?.expect("kept");
    assert_eq!(associated.reviewer_id, Some(author.id));

    reviews
        .call_action::<DissociateAction>(own.id)
        .acting_as(&author)
        .submitted_from(&reviews.page_url())
        .await
        .assert_redirect();
    let dissociated = Post::find(own.id).await?.expect("the post stays");
    assert_eq!(dissociated.reviewer_id, None);
    assert_eq!(Post::find(unrelated.id).await?.and_then(|post| post.reviewer_id), None);
    Ok(())
}

#[laravel::test]
async fn a_posts_tags_are_attached_and_detached(app: Application) -> laravel::Result<()> {
    let author = user("tagger@example.test").await?;
    let post = post(&author, "Tagged").await?;
    let rust = Tag::create().name("Rust").await?;
    let laravel = Tag::create().name("Laravel").await?;
    let tags = app
        .halogen::<User>()
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();

    tags.link::<AttachAction>([rust.id, laravel.id])
        .acting_as(&author)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Attached.");
    let page = tags.page().acting_as(&author).await.assert_halogen();
    let mut shown = titles(&page, &tags.prop(), "name");
    shown.sort();
    assert_eq!(shown, ["Laravel", "Rust"]);
    let rows: Vec<&Value> = page
        .prop(&format!("{}.resource.table.recordActions", tags.prop()))
        .and_then(Value::as_array)
        .expect("row actions")
        .iter()
        .map(|action| &action["name"])
        .collect();
    assert_eq!(rows, ["edit", "detach"]);

    // Attaching opens a modal that searches the tags to attach by their name.
    let attach = &page
        .prop(&format!("{}.resource.table.headerActions", tags.prop()))
        .expect("header actions")[1];
    assert_eq!(attach["name"], "attach");
    assert_eq!(attach["schema"][0]["name"], "records");
    assert_eq!(attach["schema"][0]["multiple"], true);
    assert_eq!(attach["schema"][0]["relationship"], json!({ "titleAttribute": "name" }));
    tags.link::<AttachAction>(Vec::<i64>::new())
        .acting_as(&author)
        .await
        .assert_status(422);

    // An attached tag isn't offered again, nor attached twice.
    let options = tags.linkable::<AttachAction>("").acting_as(&author).await.json();
    assert_eq!(options, json!([]));
    tags.link::<AttachAction>([rust.id])
        .acting_as(&author)
        .await
        .assert_status(422);

    let events = event::fake();
    tags.call_action::<DetachAction>(rust.id)
        .acting_as(&author)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_write_event::<ActionRan>(&events, |event| {
        event.resource == "tags" && event.action == "detach" && event.key == json!(rust.id)
    });
    let linked: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(linked, ["Laravel"]);
    assert!(Tag::find(rust.id).await?.is_some(), "a detached tag stays");

    // A tag created through the manager is attached to the post.
    tags.store(FormData::new().set(Tag::name, "React"))
        .acting_as(&author)
        .submitted_from(&from)
        .await
        .assert_redirect();
    let mut linked: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    linked.sort();
    assert_eq!(linked, ["Laravel", "React"]);
    Ok(())
}

#[laravel::test]
async fn the_view_pages_managers_are_read_only(app: Application) -> laravel::Result<()> {
    let author = user("viewer@example.test").await?;
    let reader = user("reader@example.test").await?;
    let post = Post::factory().for_(Post::user, &author).published().create().await?;
    let rust = Tag::create().name("Rust").await?;
    post.tags().attach([&rust]).await?;

    let view = app
        .get(format!("/admin/posts/{}?relation=tags", post.id))
        .acting_as(&reader)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("relationManager:tags.resource.table.headerActions", json!([]))
        .equals("relationManager:tags.resource.table.recordActions", json!([]))
        .equals("relationManager:tags.recordActions", json!({}));
    assert_eq!(titles(&view, "relationManager:tags", "name"), ["Rust"]);

    // The reader may view the post but not update it, so the manager's writes are forbidden.
    app.halogen::<User>()
        .relation_manager::<PostResource, TagsRelationManager>(post.id)
        .call_action::<DetachAction>(rust.id)
        .acting_as(&reader)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn a_tag_the_user_may_not_update_is_neither_attached_nor_detached(app: Application) -> laravel::Result<()> {
    let author = user("tess@tag-readers.test").await?;
    let post = post(&author, "Tagged").await?;
    let rust = Tag::create().name("Rust").await?;
    let laravel = Tag::create().name("Laravel").await?;
    post.tags().attach([&rust]).await?;
    let tags = app
        .halogen::<User>()
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();

    // The row offers neither Edit nor Detach, which the tag policy's `update` denies.
    let page = tags.page().acting_as(&author).await.assert_halogen();
    let states = page
        .prop(&format!("{}.recordActions", tags.prop()))
        .expect("the rows' actions");
    assert_eq!(states[rust.id.to_string()], json!({}));

    let events = event::fake();
    tags.call_action::<DetachAction>(rust.id)
        .acting_as(&author)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");
    tags.link::<AttachAction>([laravel.id])
        .acting_as(&author)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "This action is unauthorized.");
    let linked: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    assert_eq!(linked, ["Rust"], "the join table is unchanged");
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn a_managers_select_loads_the_options_of_another_fields_value(app: Application) -> laravel::Result<()> {
    let owner = user("filer@example.test").await?;
    let news = Category::create().name("News").slug("news").await?;
    let releases = Category::create()
        .name("Releases")
        .slug("releases")
        .parent_id(news.id)
        .await?;
    let options = |field: &str, parent: i64| {
        app.get(format!(
            "/admin/users/{}/relations/posts/fields/{field}/options?parent={parent}",
            owner.id
        ))
        .acting_as(&owner)
    };

    let found = options("subcategory_id", news.id).await.json();
    assert_eq!(
        found,
        json!([{ "value": releases.id.to_string(), "label": "Releases" }])
    );
    assert_eq!(options("subcategory_id", releases.id).await.json(), json!([]));
    options("status", news.id).await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn a_cursor_paginated_manager_pages_by_its_own_cursor(app: Application) -> laravel::Result<()> {
    let reviewer = user("paging@example.test").await?;
    for n in 1..=11 {
        let mut reviewed = post(&reviewer, &format!("Review {n:02}")).await?;
        reviewed.update().reviewer_id(Some(reviewer.id)).await?;
    }
    let reviews = app
        .halogen::<User>()
        .relation_manager::<UserResource, ReviewedPostsRelationManager>(reviewer.id);
    let prop = reviews.prop();

    let first = reviews.page().acting_as(&reviewer).await.assert_halogen();
    assert_eq!(titles(&first, &prop, "title").len(), 10);
    let next = first
        .prop(&format!("{prop}.records.next_cursor"))
        .and_then(Value::as_str)
        .expect("a next page")
        .to_owned();

    // `reviewed_posts[cursor]` pages the Reviews table, and a `cursor` of the page's own pages nothing.
    let second = reviews
        .clone()
        .query([("cursor", next.as_str())])
        .page()
        .acting_as(&reviewer)
        .await
        .assert_halogen();
    assert_eq!(titles(&second, &prop, "title"), ["Review 11"]);
    let outer = app
        .get(format!("{}&cursor={next}", reviews.page_url()))
        .acting_as(&reviewer)
        .await
        .assert_halogen();
    assert_eq!(titles(&outer, &prop, "title").len(), 10);
    Ok(())
}
