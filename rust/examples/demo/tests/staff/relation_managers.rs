//! The managers under a staff record (P9): a writer's Posts, created as theirs, published from their
//! rows, paged without a count and exported for their fee review, their Reviews, assigned, read in a modal and released, paged by
//! cursor, and their Beats, whose rows show each beat's join row. Each keeps to its related resource's
//! scope and policy, and authorizes the staff record as its page does.

use app::admin::actions::{Publish, PublishInput};
use app::admin::relation_managers::{PostsRelationManager, ReviewsRelationManager};
use app::admin::resources::StaffResource;
use app::models::{Category, Post, Role, Stage, Tag, User, UserPolicy};
use halogen::action::{
    Actions, AssociateAction, BulkActions, DeleteAction, DissociateAction, DissociateBulkAction, EditAction, UrlAction,
};
use halogen::events::{RecordCreated, RecordUpdated};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{SortDirection, Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, FieldPath, TestRelationManager};
use halogen::{Action, ActionDefinition, ActionResult, Input, Status};
use laravel::auth::Access;
use laravel::event;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::support::{draft, forge, staff};

/// The titles of the records of a manager's table, in its order.
fn titles(page: &AssertableHalogenPage, prop: &str) -> Vec<String> {
    page.prop(&format!("{prop}.records.data"))
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the page has the table of `{prop}`"))
        .iter()
        .map(|record| record["title"].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// A draft of `writer`'s that `reviewer` reviews.
async fn review(writer: &User, reviewer: &User, title: &str) -> laravel::Result<Post> {
    let mut post = draft(writer, title).await?;
    post.update().reviewer_id(Some(reviewer.id)).await?;
    Ok(post)
}

#[laravel::test]
async fn a_writer_creates_edits_and_deletes_their_posts_and_tags_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let owner = staff(Role::Author).await?;
    let rust = Tag::create()
        .publication_id(forge.id)
        .name("Rust")
        .handle("rust")
        .await?;
    let react = Tag::create()
        .publication_id(forge.id)
        .name("React")
        .handle("react")
        .await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(owner.id);
    let from = format!("/admin/forge/staff/{}/edit?relation=posts", owner.id);

    let tags = posts
        .options(FieldPath::relationship(Post::tags), "r")
        .acting_as_past_challenge(&owner)
        .await
        .json();
    assert_eq!(tags.as_array().map(Vec::len), Some(2), "{tags}");

    posts
        .store(
            FormData::new()
                .set(Post::title, "From the manager")
                .set(Post::stage, Stage::InReview)
                .set_relationship(Post::tags, [rust.id]),
        )
        .acting_as_past_challenge(&owner)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .assert_notified(Status::Success, "Created");
    let created = Post::first_where(Post::title.eq("From the manager"))
        .await?
        .expect("created");
    assert_eq!(created.user_id, owner.id, "the owner's key is filled in");
    assert_eq!(created.stage, Stage::InReview);
    let tagged: Vec<i64> = created.tags().query().get().await?.iter().map(|tag| tag.id).collect();
    assert_eq!(tagged, [rust.id]);

    let edit = posts.edit(created.id).acting_as_past_challenge(&owner).await.json();
    assert_eq!(edit["record"]["title"], "From the manager");
    assert_eq!(edit["record"]["tags"], json!([rust.id.to_string()]));
    assert_eq!(edit["optionLabels"]["tags"][0]["label"], "Rust");
    assert!(edit["record"]["$version"].is_string(), "{edit}");

    posts
        .update(
            created.id,
            FormData::new()
                .set(Post::title, "Renamed")
                .set(Post::stage, Stage::Draft)
                .set_relationship(Post::tags, [react.id]),
        )
        .acting_as_past_challenge(&owner)
        .submitted_from(&from)
        .await
        .assert_redirect_contains("/edit?relation=posts");
    let renamed = Post::find(created.id).await?.expect("kept");
    assert_eq!(renamed.title, "Renamed");
    let tagged: Vec<i64> = renamed.tags().query().get().await?.iter().map(|tag| tag.id).collect();
    assert_eq!(tagged, [react.id]);

    posts
        .call_action::<DeleteAction>(created.id, ())
        .acting_as_past_challenge(&owner)
        .submitted_from(&from)
        .await
        .assert_redirect_contains("/edit?relation=posts");
    assert!(Post::find(created.id).await?.is_none());
    assert!(Tag::find(react.id).await?.is_some(), "the tag stays");
    Ok(())
}

#[laravel::test]
async fn a_post_written_under_a_staff_record_never_takes_another_posts_address(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let owner = staff(Role::Author).await?;
    draft(&owner, "Taken").await?;
    let kept = draft(&owner, "Kept").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(owner.id);
    let from = format!("/admin/forge/staff/{}/edit?relation=posts", owner.id);
    let taken = || FormData::new().set(Post::title, "Taken").set(Post::stage, Stage::Draft);
    let refused = r#"Another post already has the address "taken". Choose another title."#;

    posts
        .store(taken())
        .acting_as_past_challenge(&owner)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, refused);
    posts
        .update(kept.id, taken())
        .acting_as_past_challenge(&owner)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, refused);
    assert_eq!(Post::query().filter(Post::slug.eq("taken")).count().await?, 1);
    assert_eq!(Post::find_or_fail(kept.id).await?.slug, "kept");
    Ok(())
}

#[laravel::test]
async fn a_contributor_files_no_post_in_a_category_they_cant_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // Contributors list no categories, so a category that their Posts manager's select would never
    // offer them is refused, as one outside its scope is.
    let contributor = staff(Role::Contributor).await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(contributor.id);
    let from = format!("/admin/forge/staff/{}/edit?relation=posts", contributor.id);

    posts
        .options(Post::category_id, "")
        .acting_as_past_challenge(&contributor)
        .await
        .assert_forbidden();
    posts
        .store(
            FormData::new()
                .set(Post::title, "Filed")
                .set(Post::category_id, news.id),
        )
        .acting_as_past_challenge(&contributor)
        .submitted_from(&from)
        .await
        .assert_redirect_back_with_errors(&["category_id"]);
    posts
        .store(FormData::new().set(Post::title, "Unfiled"))
        .acting_as_past_challenge(&contributor)
        .submitted_from(&from)
        .await
        .assert_redirect_contains("/edit?relation=posts");
    assert!(Post::first_where(Post::title.eq("Filed")).await?.is_none());
    assert!(Post::first_where(Post::title.eq("Unfiled")).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn a_staff_record_the_user_cant_update_is_forbidden(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let admin = staff(Role::Admin).await?;
    let theirs = draft(&admin, "The admin's").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(admin.id);

    posts.page().acting_as_past_challenge(&editor).await.assert_status(403);
    posts
        .store(FormData::new().set(Post::title, "Sneaky"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    posts
        .edit(theirs.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    posts
        .call_action::<DeleteAction>(theirs.id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    assert!(Post::first_where(Post::title.eq("Sneaky")).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_partial_reload_by_a_user_who_lost_access_to_the_record_is_forbidden(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mut owner = staff(Role::Author).await?;
    draft(&owner, "Mine").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(owner.id);
    let version = app.halogen::<User>().asset_version().await;
    posts
        .reload(&version)
        .acting_as_past_challenge(&editor)
        .await
        .assert_ok();

    // Promoted to admin, whom only admins edit.
    owner.update().role(Role::Admin).await?;
    posts
        .reload(&version)
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn a_post_outside_the_post_resources_scope_is_invisible(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // Authors reach only their own posts through the post resource, and only their own record.
    let author = staff(Role::Author).await?;
    let other = staff(Role::Author).await?;
    let own = review(&author, &author, "Own draft").await?;
    let foreign = review(&other, &author, "Bob's draft").await?;
    draft(&author, "Unreviewed").await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(author.id);

    let page = reviews.page().acting_as_past_challenge(&author).await.assert_halogen();
    assert_eq!(titles(&page, &reviews.prop()), ["Own draft"]);
    // The Reviews tab lists no Edit, so it edits nothing, and the posts' form locks the reviewer for an author, so its
    // Dissociate releases none.
    reviews
        .edit(own.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_status(403);
    reviews
        .call_action::<DissociateAction>(foreign.id, ())
        .acting_as_past_challenge(&author)
        .from(&reviews.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "No access");
    assert_eq!(Post::find_or_fail(foreign.id).await?.reviewer_id, Some(author.id));

    // Associating offers the posts of the scope that the user doesn't review yet.
    let options = reviews
        .linkable::<AssociateAction>("")
        .acting_as_past_challenge(&author)
        .await
        .json();
    let labels: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|option| &option["label"])
        .collect();
    assert_eq!(labels, ["Unreviewed"]);
    let unrelated = draft(&other, "Bob's other draft").await?;
    reviews
        .link::<AssociateAction>([unrelated.id])
        .acting_as_past_challenge(&author)
        .from(&reviews.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "No access");
    assert_eq!(Post::find_or_fail(unrelated.id).await?.reviewer_id, None);
    Ok(())
}

#[laravel::test]
async fn an_editor_picks_the_reviews_to_hand_out_from_the_posts_own_table(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    review(&author, &author, "Already reviewed").await?;
    draft(&author, "Published").await?.update().published(true).await?;
    draft(&author, "Borrowing").await?;
    draft(&author, "Async traits").await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(author.id);

    // The table lists the drafts that the author doesn't review yet, as the picker offers them.
    let table = reviews
        .clone()
        .sort(Post::title, SortDirection::Asc)
        .linkable_table::<AssociateAction>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_select_table();
    assert_eq!(table.resource.slug, "posts");
    let labels: Vec<&str> = table.options.iter().map(|option| option.label.as_str()).collect();
    assert_eq!(labels, ["Async traits", "Borrowing"]);

    // The Posts manager's select of a section opens no table.
    app.halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(author.id)
        .select_table(Post::category_id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn only_an_editor_assigns_and_releases_reviews(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    // An author edits their own staff record and their own posts, but the post's form locks its reviewer for them.
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let own = review(&author, &author, "Own draft").await?;
    let unreviewed = draft(&author, "Unreviewed").await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(author.id);

    for request in [
        reviews.link::<AssociateAction>([unreviewed.id]),
        reviews.call_action::<DissociateAction>(own.id, ()),
    ] {
        request
            .acting_as_past_challenge(&author)
            .from(&reviews.page_url())
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, "No access");
    }
    assert_eq!(Post::find_or_fail(unreviewed.id).await?.reviewer_id, None);
    assert_eq!(Post::find_or_fail(own.id).await?.reviewer_id, Some(author.id));

    reviews
        .link::<AssociateAction>([unreviewed.id])
        .acting_as_past_challenge(&editor)
        .submitted_from(&reviews.page_url())
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(unreviewed.id).await?.reviewer_id, Some(author.id));
    reviews
        .call_action::<DissociateAction>(own.id, ())
        .acting_as_past_challenge(&editor)
        .submitted_from(&reviews.page_url())
        .await
        .assert_redirect();
    assert_eq!(Post::find(own.id).await?.expect("the post stays").reviewer_id, None);
    Ok(())
}

#[laravel::test]
async fn a_precognitive_associate_or_dissociate_checks_the_reviews_and_writes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let own = review(&author, &author, "Own draft").await?;
    let unreviewed = draft(&author, "Unreviewed").await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(author.id);
    reviews
        .link::<AssociateAction>([unreviewed.id])
        .acting_as_past_challenge(&editor)
        .precognitive()
        .await
        .assert_successful_precognition();
    reviews
        .call_action::<DissociateAction>(own.id, ())
        .acting_as_past_challenge(&editor)
        .precognitive()
        .await
        .assert_successful_precognition();
    // A post that the author reviews already is no post to associate, as the run finds it.
    reviews
        .link::<AssociateAction>([own.id])
        .acting_as_past_challenge(&editor)
        .precognitive()
        .await
        .assert_precognition_link_invalid();
    // The author, whom the post policy denies the choice, is refused as the run is.
    reviews
        .link::<AssociateAction>([unreviewed.id])
        .acting_as_past_challenge(&author)
        .precognitive()
        .await
        .assert_forbidden();
    reviews
        .call_action::<DissociateAction>(own.id, ())
        .acting_as_past_challenge(&author)
        .precognitive()
        .await
        .assert_forbidden();
    assert_eq!(Post::find_or_fail(unreviewed.id).await?.reviewer_id, None);
    assert_eq!(Post::find_or_fail(own.id).await?.reviewer_id, Some(author.id));
    Ok(())
}

#[laravel::test]
async fn a_managers_live_change_is_authorized_as_its_save(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let owner = staff(Role::Author).await?;
    let post = draft(&owner, "Before").await?;
    let editor = staff(Role::Editor).await?;
    let viewer = staff(Role::Viewer).await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(owner.id);
    let change = |key: Option<i64>| {
        let change = posts.form_state(FormData::new()).set(Post::title, "After");
        match key {
            Some(key) => change.record(key),
            None => change,
        }
    };

    // The manager's forms have no live field, so a change that the save allows finds none.
    for key in [None, Some(post.id)] {
        change(key).acting_as_past_challenge(&editor).await.assert_not_found();
    }
    // A viewer, who neither creates nor edits the writer's posts, is refused before any field.
    for key in [None, Some(post.id)] {
        change(key).acting_as_past_challenge(&viewer).await.assert_forbidden();
    }
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Before");
    Ok(())
}

#[laravel::test]
async fn the_reviews_page_by_their_own_cursor(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let reviewer = staff(Role::Editor).await?;
    for n in 1..=11 {
        review(&reviewer, &reviewer, &format!("Review {n:02}")).await?;
    }
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(reviewer.id);
    let prop = reviews.prop();

    let first = reviews
        .page()
        .acting_as_past_challenge(&reviewer)
        .await
        .assert_halogen();
    assert_eq!(titles(&first, &prop).len(), 10);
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
        .acting_as_past_challenge(&reviewer)
        .await
        .assert_halogen();
    assert_eq!(titles(&second, &prop), ["Review 11"]);
    let outer = app
        .get(format!("{}&cursor={next}", reviews.page_url()))
        .acting_as_past_challenge(&reviewer)
        .await
        .assert_halogen();
    assert_eq!(titles(&outer, &prop).len(), 10);
    Ok(())
}

#[laravel::test]
async fn the_view_pages_managers_leave_out_the_built_in_writes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let viewer = staff(Role::Viewer).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Read only").await?;

    let view = app
        .get(format!("/admin/forge/staff/{}?relation=posts", writer.id))
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals("relationManager:posts.resource.table.headerActions.0.name", "export")
        .missing("relationManager:posts.resource.table.headerActions.1")
        .equals("relationManager:posts.resource.table.recordActions.0.name", "publish")
        .missing("relationManager:posts.resource.table.recordActions.1");
    assert_eq!(titles(&view, "relationManager:posts"), ["Read only"]);

    // The viewer may view the staff member but not update them, so the manager's writes are forbidden.
    app.halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(writer.id)
        .call_action::<DeleteAction>(post.id, ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn an_editor_publishes_a_writers_post_from_their_record(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&author, "Ready").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(author.id);

    // The row offers the posts' own Publish, whose modal opens on the staff record.
    let page = posts.page().acting_as_past_challenge(&editor).await.assert_halogen();
    let rows: Vec<&Value> = page
        .prop(&format!("{}.resource.table.recordActions", posts.prop()))
        .and_then(Value::as_array)
        .expect("row actions")
        .iter()
        .map(|action| &action["name"])
        .collect();
    assert_eq!(rows, ["edit", "publish", "delete"]);
    let states = page
        .prop(&format!("{}.recordActions", posts.prop()))
        .expect("the rows' actions");
    assert!(states[post.id.to_string()].get("publish").is_some(), "{states}");

    posts
        .call_action::<Publish>(post.id, PublishInput { published_at: None })
        .acting_as_past_challenge(&editor)
        .from(&posts.page_url())
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published");
    assert!(Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn publish_on_a_staff_record_needs_the_record_the_action_and_the_posts_scope(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let author = staff(Role::Author).await?;
    let other = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let contributor = staff(Role::Contributor).await?;
    let post = draft(&admin, "The admin's").await?;
    let manager = |owner: &User| {
        app.halogen::<User>()
            .tenant(&forge)
            .relation_manager::<StaffResource, PostsRelationManager>(owner.id)
    };
    let now = || PublishInput { published_at: None };

    // An editor publishes any post, also from the View page of an admin's staff record, which they can't update.
    manager(&admin)
        .call_action::<Publish>(post.id, now())
        .acting_as_past_challenge(&editor)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Published");
    assert!(Post::find_or_fail(post.id).await?.published);

    // A contributor's record lists their drafts, but the action leaves publishing them to an editor,
    // as it refuses on the posts list.
    let filed = draft(&contributor, "Filed").await?;
    manager(&contributor)
        .call_action::<Publish>(filed.id, now())
        .acting_as_past_challenge(&contributor)
        .await
        .assert_status(403);

    // A post handed to another writer since the page loaded is no longer one of the owner's.
    let mut handed = draft(&author, "Handed over").await?;
    handed.update().user_id(other.id).await?;
    manager(&author)
        .call_action::<Publish>(handed.id, now())
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(404);

    for refused in [&filed, &handed] {
        assert!(!Post::find_or_fail(refused.id).await?.published, "{}", refused.title);
    }
    Ok(())
}

#[laravel::test]
async fn a_reviewer_reads_a_draft_in_its_view_modal(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor = staff(Role::Editor).await?;
    let viewer = staff(Role::Viewer).await?;
    let mut post = review(&author, &editor, "Under review").await?;
    post.update().excerpt(Some("Why borrowing matters.".to_owned())).await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(editor.id);

    let view = reviews.view(post.id).acting_as_past_challenge(&editor).await.json();
    assert_eq!(view["record"]["title"], "Under review");
    assert_eq!(view["record"]["excerpt"], "Why borrowing matters.");
    // The rows open no edit modal.
    reviews
        .edit(post.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(403);

    // The View page's tab keeps the View modal, and only it.
    let page = app
        .get(format!("/admin/forge/staff/{}?relation=reviewed_posts", editor.id))
        .acting_as_past_challenge(&viewer)
        .await
        .assert_halogen();
    page.component("Halogen/Resources/View")
        .equals("relationManager:reviewed_posts.resource.table.headerActions", json!([]))
        .equals(
            "relationManager:reviewed_posts.resource.table.recordActions.0.name",
            "view",
        )
        .has_count("relationManager:reviewed_posts.resource.table.recordActions", 1);
    let states = page
        .prop("relationManager:reviewed_posts.recordActions")
        .expect("the rows' actions");
    assert_eq!(states[post.id.to_string()], json!({ "view": {} }));
    let view = reviews.view(post.id).acting_as_past_challenge(&viewer).await.json();
    assert_eq!(view["record"]["title"], "Under review");
    reviews
        .call_action::<DissociateAction>(post.id, ())
        .acting_as_past_challenge(&viewer)
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn a_reviewer_is_assigned_only_unpublished_posts(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    draft(&author, "Awaiting review").await?;
    let published = Post::factory()
        .for_(Post::user, &author)
        .published()
        .recycle(&forge)
        .create()
        .await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, ReviewsRelationManager>(editor.id);

    let options = reviews
        .linkable::<AssociateAction>("")
        .acting_as_past_challenge(&editor)
        .await
        .json();
    let labels: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|option| &option["label"])
        .collect();
    assert_eq!(labels, ["Awaiting review"]);
    reviews
        .link::<AssociateAction>([published.id])
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(422);
    assert_eq!(Post::find_or_fail(published.id).await?.reviewer_id, None);
    Ok(())
}

#[laravel::test]
async fn the_tabs_count_a_writers_posts_and_reviews_after_the_page(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let other = staff(Role::Author).await?;
    for n in 1..=12 {
        draft(&author, &format!("Draft {n:02}")).await?;
    }
    for n in 1..=3 {
        review(&other, &author, &format!("To review {n}")).await?;
    }

    // The first response lists the tabs without their badges, which load once the page shows.
    let page = app
        .halogen()
        .tenant(&forge)
        .edit::<StaffResource>(author.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .missing("relationManagerBadges")
        .clone();
    page.deferred("default", &["relationManagerBadges"])
        .load_deferred_props()
        .await
        .equals(
            "relationManagerBadges",
            json!({
                "posts": { "label": "12" },
                "reviewed_posts": { "label": "3", "color": "warning", "tooltip": "Awaiting review" },
            }),
        );
    Ok(())
}

#[laravel::test]
async fn a_moderators_record_has_no_posts_tab(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let moderator = staff(Role::Moderator).await?;

    app.halogen()
        .tenant(&forge)
        .edit::<StaffResource>(moderator.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen()
        .equals(
            "relationManagers",
            json!([
                { "name": "reviewed_posts", "label": "Reviews", "icon": "clipboard-check" },
                { "name": "categories", "label": "Beats", "icon": "folder" },
            ]),
        )
        .missing("relationManager:posts");
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(moderator.id);
    posts
        .store(FormData::new().set(Post::title, "Ghost-written"))
        .acting_as_past_challenge(&admin)
        .await
        .assert_status(404);
    assert!(Post::first_where(Post::title.eq("Ghost-written")).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn a_managers_modal_validates_without_writing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let owner = staff(Role::Author).await?;
    let post = draft(&owner, "Before").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(owner.id);
    let events = event::fake();

    // The create modal's fields, on the manager's `store` route.
    let store = |title: &str| {
        posts
            .store(FormData::new().set(Post::title, title))
            .acting_as_past_challenge(&owner)
            .precognitive_only([Post::title])
    };
    store("").await.assert_precognition_invalid([Post::title]);
    store("Draft").await.assert_successful_precognition();

    // The edit modal's, on its `update` route, where an older version is no conflict yet.
    let update = |title: &str| {
        posts
            .update(post.id, FormData::new().set(Post::title, title).version("stale"))
            .acting_as_past_challenge(&owner)
            .precognitive_only([Post::title])
    };
    update("").await.assert_precognition_invalid([Post::title]);
    update("After").await.assert_successful_precognition();

    // A row's Delete, which has no modal, is authorized and stops before it deletes.
    posts
        .call_action::<DeleteAction>(post.id, ())
        .acting_as_past_challenge(&owner)
        .precognitive()
        .await
        .assert_successful_precognition();

    assert_eq!(Post::query().count().await?, 1, "a step creates nothing");
    assert_eq!(
        Post::find_or_fail(post.id).await?.title,
        "Before",
        "nor saves, nor deletes"
    );
    events
        .assert_not_dispatched::<RecordCreated>()
        .assert_not_dispatched::<RecordUpdated>();
    Ok(())
}

#[laravel::test]
async fn an_admin_exports_one_writers_posts_with_their_fees(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let other = staff(Role::Author).await?;
    let mut paid = draft(&writer, "Paid feature").await?;
    paid.update().fee(Some(1_500_000)).await?;
    draft(&writer, "Short note").await?;
    draft(&other, "Someone else's").await?;
    let posts = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(writer.id);

    // The header offers the export beside Create.
    let page = posts.page().acting_as_past_challenge(&admin).await;
    let page = page.assert_halogen();
    let names: Vec<&str> = page
        .prop(&format!("{}.resource.table.headerActions", posts.prop()))
        .and_then(Value::as_array)
        .expect("the header's actions")
        .iter()
        .filter_map(|action| action["name"].as_str())
        .collect();
    assert_eq!(names, ["create", "export"]);

    // The file holds the writer's posts alone, searched as the table is, with the fee of each.
    let download = async |user: &User, posts: &TestRelationManager<'_, User, PostsRelationManager>| {
        let started = posts
            .export()
            .acting_as_past_challenge(user)
            .header("x-inertia", "true")
            .await;
        started.assert_status(409);
        let link = started.header("x-inertia-location").expect("the link").to_owned();
        assert!(link.contains("/admin/forge/staff/exports/streams/"), "{link}");
        let file = app.get(link.as_str()).acting_as_past_challenge(user).await;
        file.assert_ok().assert_download("posts.csv");
        file.text()
    };
    let file = download(&admin, &posts).await;
    assert!(file.contains("Paid feature") && file.contains("Short note"), "{file}");
    assert!(!file.contains("Someone else's"), "{file}");
    assert!(file.contains("Fee") && file.contains("1500000"), "{file}");
    let file = download(&admin, &posts.clone().search("Paid")).await;
    assert!(file.contains("Paid feature") && !file.contains("Short note"), "{file}");

    // An editor's file leaves the fees out, which the table doesn't show them.
    let file = download(&editor, &posts).await;
    assert!(file.contains("Paid feature") && !file.contains("Fee"), "{file}");

    // Another writer's record exports their posts, never this one's.
    let theirs = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<StaffResource, PostsRelationManager>(other.id);
    let file = download(&admin, &theirs).await;
    assert!(
        file.contains("Someone else's") && !file.contains("Paid feature"),
        "{file}"
    );

    // A viewer exports what they read on the View page, without the fees.
    let viewer = staff(Role::Viewer).await?;
    let file = download(&viewer, &posts).await;
    assert!(file.contains("Paid feature") && !file.contains("Fee"), "{file}");

    // A writer's scope hides every colleague.
    let colleague = staff(Role::Author).await?;
    posts
        .export()
        .acting_as_past_challenge(&colleague)
        .await
        .assert_not_found();
    Ok(())
}

const ALREADY_OUT: &str = "This post is already out, so its review is over.";

#[halogen::relation_manager(
    relationship = User::reviewed_posts,
    user = User,
    foreign_key = Post::reviewer_id,
    record_title_attribute = Post::title
)]
impl halogen::RelationManagerHooks for LockedReviewsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    async fn form_locked(post: &Post, _user: &User) -> Option<String> {
        post.published.then(|| ALREADY_OUT.to_owned())
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions
            .add_owner_action::<Remind>()
            .add::<AssociateAction>()
            .add_owner_url(UrlAction::new("Write to").url_with(|user: &User| format!("mailto:{}", user.email)))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<EditAction>().add::<DissociateAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DissociateBulkAction>()
    }
}

#[derive(Input, Serialize, Deserialize)]
struct RemindInput {
    note: String,
}

/// Leaves the reviewer a note, which their bio keeps.
#[derive(Action)]
struct Remind;

impl Action for Remind {
    type Model = User;
    type User = User;
    type Input = RemindInput;

    fn definition(definition: ActionDefinition<User, RemindInput>) -> ActionDefinition<User, RemindInput> {
        definition.schema((TextInput::new(RemindInput::note).required(),))
    }

    async fn authorize(user: &User, reviewer: &User) -> laravel::Result<Access> {
        Ok(UserPolicy::update(user, reviewer))
    }

    async fn handle(reviewer: &mut User, _user: &User, input: RemindInput) -> laravel::Result<ActionResult> {
        reviewer.update().bio(Some(input.note)).await?;
        Ok(ActionResult::success("Reminded"))
    }
}

#[halogen::resource(model = User, policy = UserPolicy, without_tenant_scope, user = User, slug = "reviewers")]
impl halogen::ResourceHooks for ReviewerResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add_with::<LockedReviewsRelationManager>(|manager| manager.eager())
    }
}

fn with_locked_reviews() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = app::providers();
            providers.add(app::admin::panel().resource::<ReviewerResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_locked_reviews)]
async fn a_managers_header_runs_the_owners_actions_under_their_own_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let panel = app.halogen::<User>().tenant(&forge);
    let shown = async |request: TestRequest, user: &User| {
        let page = request.acting_as_past_challenge(user).await.assert_halogen();
        let manager = page
            .prop("relationManager:reviewed_posts")
            .expect("the eager manager")
            .clone();
        let header = manager["resource"]["table"]["headerActions"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|action| action["name"].as_str().unwrap_or_default().to_owned())
            .collect::<Vec<_>>();
        (header, manager["headerActionStates"].clone())
    };

    let (header, states) = shown(panel.edit::<ReviewerResource>(author.id), &editor).await;
    assert_eq!(header, ["remind", "associate", "write-to"]);
    assert_eq!(
        states,
        json!({ "remind": {}, "write-to": { "url": format!("mailto:{}", author.email) } }),
    );
    // The View page's manager only reads, and the owner's policy answers as in the page's own header.
    let (header, _) = shown(panel.show::<ReviewerResource>(author.id), &editor).await;
    assert_eq!(header, ["remind", "write-to"]);
    let (header, _) = shown(panel.show::<ReviewerResource>(editor.id), &author).await;
    assert_eq!(header, ["write-to"]);

    let remind = |key: i64, note: &str| {
        panel.call_action::<ReviewerResource, Remind>(key, RemindInput { note: note.to_owned() })
    };
    remind(author.id, "Two reviews wait for you")
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let reminded = User::find_or_fail(author.id).await?;
    assert_eq!(reminded.bio.as_deref(), Some("Two reviews wait for you"));
    remind(editor.id, "Mine")
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    remind(author.id + 1000, "Nobody")
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = with_locked_reviews)]
async fn a_locked_record_is_neither_associated_nor_dissociated(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let author = staff(Role::Author).await?;
    let mut locked = review(&author, &author, "Out already").await?;
    locked.update().published(true).await?;
    let open = review(&author, &author, "Still a draft").await?;
    let mut free = draft(&author, "Out without a review").await?;
    free.update().published(true).await?;
    let reviews = app
        .halogen::<User>()
        .tenant(&forge)
        .relation_manager::<ReviewerResource, LockedReviewsRelationManager>(author.id);

    for request in [
        reviews.update(locked.id, FormData::new().set(Post::title, "Changed")),
        reviews.call_action::<DissociateAction>(locked.id, ()),
        reviews.link::<AssociateAction>([free.id]),
    ] {
        request
            .acting_as_past_challenge(&editor)
            .from(&reviews.page_url())
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, ALREADY_OUT);
    }
    // A check is refused as the run is.
    for request in [
        reviews.call_action::<DissociateAction>(locked.id, ()),
        reviews.link::<AssociateAction>([free.id]),
    ] {
        request
            .acting_as_past_challenge(&editor)
            .precognitive()
            .await
            .assert_status(409);
    }
    assert_eq!(Post::find_or_fail(locked.id).await?.reviewer_id, Some(author.id));
    assert_eq!(Post::find_or_fail(free.id).await?.reviewer_id, None);

    // A selection releases the open record and rejects the locked one.
    reviews
        .call_bulk_action::<DissociateBulkAction>([locked.id, open.id], ())
        .acting_as_past_challenge(&editor)
        .submitted_from(&reviews.page_url())
        .await
        .assert_redirect();
    assert_eq!(Post::find_or_fail(locked.id).await?.reviewer_id, Some(author.id));
    assert_eq!(Post::find_or_fail(open.id).await?.reviewer_id, None);
    Ok(())
}
