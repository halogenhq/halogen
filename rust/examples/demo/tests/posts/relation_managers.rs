//! A post's Tags page: the editors attach, create, edit and detach its tags, one by one or several at
//! once, and the tags outlive it, while a writer or a viewer reads them and changes none.

use app::admin::relation_managers::TagsRelationManager;
use app::admin::resources::{PostResource, TagResource};
use app::models::{Post, Role, Tag, User};
use halogen::Status;
use halogen::action::{AttachAction, DetachAction, DetachBulkAction};
use halogen::events::{ActionRan, BulkActionRan, RecordCreated};
use halogen::testing::prelude::*;
use laravel::event;
use laravel::model::create;
use laravel::testing::TestRequest;
use laravel::testing::prelude::*;
use serde_json::Value;

use crate::support::{ActingAsStaff, draft, forge, staff};

/// The titles of the records of a manager's table, in its order.
fn titles(page: &AssertableHalogenPage, prop: &str, title: &str) -> Vec<String> {
    page.prop(&format!("{prop}.records.data"))
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the page has the table of `{prop}`"))
        .iter()
        .map(|record| record[title].as_str().unwrap_or_default().to_owned())
        .collect()
}

/// The names of the tags linked to `post`, sorted.
async fn linked(post: &Post) -> laravel::Result<Vec<String>> {
    let mut names: Vec<String> = post
        .tags()
        .query()
        .get()
        .await?
        .into_iter()
        .map(|tag| tag.name)
        .collect();
    names.sort();
    Ok(names)
}

#[laravel::test]
async fn an_editor_attaches_creates_and_detaches_a_posts_tags(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Tagged").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let laravel = create!(Tag {
        publication: &forge,
        name: "Laravel",
        handle: "laravel"
    })
    .await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();

    tags.link::<AttachAction>([rust.id, laravel.id])
        .acting_as_staff(&editor)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Attached.");
    let page = tags.page().acting_as_staff(&editor).await.assert_halogen();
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

    // Attaching opens a modal that lists the tags to attach, ordered by their name.
    let attach = &page
        .prop(&format!("{}.resource.table.headerActions", tags.prop()))
        .expect("header actions")[1];
    assert_eq!(attach["name"], "attach");
    assert_eq!(attach["schema"][0]["name"], "records");
    assert_eq!(attach["schema"][0]["multiple"], true);
    assert_eq!(
        attach["schema"][0]["relationship"],
        json!({ "titleAttribute": "name", "preload": true })
    );
    tags.link::<AttachAction>(Vec::<i64>::new())
        .acting_as_staff(&editor)
        .await
        .assert_status(422);

    // An attached tag isn't offered again, nor attached twice.
    let options = tags.linkable::<AttachAction>("").acting_as_staff(&editor).await.json();
    assert_eq!(options, json!([]));
    tags.link::<AttachAction>([rust.id])
        .acting_as_staff(&editor)
        .await
        .assert_status(422);

    let events = event::fake();
    tags.call_action::<DetachAction>(rust.id, ())
        .acting_as_staff(&editor)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_write_event::<ActionRan>(&events, |event| {
        event.resource == "tags" && event.action == "detach" && event.key == json!(rust.id)
    });
    assert_eq!(linked(&post).await?, ["Laravel"]);
    assert!(Tag::find(rust.id).await?.is_some(), "a detached tag stays");

    // A tag created through the manager is attached to the post.
    tags.store(FormData::new().set(Tag::name, "React").set(Tag::handle, "react"))
        .acting_as_staff(&editor)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["Laravel", "React"]);
    Ok(())
}

#[laravel::test]
async fn a_precognitive_attach_or_detach_checks_the_tags_and_links_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Tagged").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let laravel = create!(Tag {
        publication: &forge,
        name: "Laravel",
        handle: "laravel"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let precognitive = |request: TestRequest| {
        request
            .acting_as_staff(&editor)
            .header("accept", "application/json")
            .header("precognition", "true")
    };

    precognitive(tags.link::<AttachAction>([laravel.id]))
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    // A tag that the post has is no tag to attach, as the run finds it.
    precognitive(tags.link::<AttachAction>([rust.id]))
        .await
        .assert_unprocessable()
        .assert_invalid(&["records"]);
    precognitive(tags.call_action::<DetachAction>(rust.id, ()))
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");
    assert_eq!(linked(&post).await?, ["Rust"], "the join table is unchanged");
    Ok(())
}

#[laravel::test]
async fn the_tags_page_checks_the_posts_scope_before_the_tag_policy(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let contributor = staff(Role::Contributor).await?;
    let author = staff(Role::Author).await?;
    let post = draft(&author, "Another writer's pitch").await?;
    app.halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id)
        .page()
        .acting_as_staff(&contributor)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_viewer_reads_the_tags_page_and_changes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let viewer = User::factory()
        .has(User::publications, &forge)
        .viewer()
        .create()
        .await?;
    let post = Post::factory()
        .for_(Post::user, &editor)
        .published()
        .recycle(&forge)
        .create()
        .await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();
    assert_eq!(from, format!("/admin/forge/posts/{}/tags", post.id));

    // The page is one of the post's, which the viewer may view, and the tag policy keeps every row's
    // write from them.
    let page = tags.page().acting_as_staff(&viewer).await.assert_halogen();
    page.component("Halogen/Resources/Related")
        .equals("relation.name", "tags")
        .equals(
            &format!("{}.recordActions", tags.prop()),
            json!({ rust.id.to_string(): {} }),
        );
    assert_eq!(titles(&page, &tags.prop(), "name"), ["Rust"]);

    tags.call_action::<DetachAction>(rust.id, ())
        .acting_as_staff(&viewer)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors curate the tags.");
    assert_eq!(linked(&post).await?, ["Rust"]);
    Ok(())
}

#[laravel::test]
async fn a_writer_neither_attaches_nor_detaches_a_tag(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = draft(&author, "Tagged").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let laravel = create!(Tag {
        publication: &forge,
        name: "Laravel",
        handle: "laravel"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();

    // The row offers neither Edit nor Detach, which the tag policy's `update` denies to writers.
    let page = tags.page().acting_as_staff(&author).await.assert_halogen();
    let states = page
        .prop(&format!("{}.recordActions", tags.prop()))
        .expect("the rows' actions");
    assert_eq!(states[rust.id.to_string()], json!({}));

    let events = event::fake();
    tags.call_action::<DetachAction>(rust.id, ())
        .acting_as_staff(&author)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors curate the tags.");
    tags.link::<AttachAction>([laravel.id])
        .acting_as_staff(&author)
        .from(&from)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The editors curate the tags.");
    assert_eq!(linked(&post).await?, ["Rust"], "the join table is unchanged");
    events.assert_not_dispatched::<ActionRan>();
    Ok(())
}

#[laravel::test]
async fn an_editor_retags_a_post_by_detaching_several_tags_at_once(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let author = User::factory()
        .has(User::publications, &forge)
        .author()
        .create()
        .await?;
    let post = draft(&author, "Retagged").await?;
    let mut attached = Vec::new();
    for (name, handle) in [("Rust", "rust"), ("Laravel", "laravel"), ("React", "react")] {
        attached.push(
            create!(Tag {
                publication: &forge,
                name: name,
                handle: handle
            })
            .await?,
        );
    }
    post.tags().attach(&attached).await?;
    let [rust, laravel, react] = [&attached[0], &attached[1], &attached[2]];
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);

    // The toolbar detaches the selection, which each editor's row allows.
    let page = tags.page().acting_as_staff(&editor).await.assert_halogen();
    page.equals(
        &format!("{}.resource.table.toolbarActions.0.name", tags.prop()),
        "detach",
    )
    .equals(&format!("{}.bulkActions.{}", tags.prop(), rust.id), json!(["detach"]));

    // A writer's selection is refused row by row, and nothing is detached.
    tags.call_bulk_action::<DetachBulkAction>([rust.id, laravel.id], ())
        .acting_as_staff(&author)
        .submitted_from(&tags.page_url())
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["Laravel", "React", "Rust"]);

    let events = event::fake();
    tags.call_bulk_action::<DetachBulkAction>([rust.id, laravel.id], ())
        .acting_as_staff(&editor)
        .submitted_from(&tags.page_url())
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["React"]);
    for detached in [rust, laravel] {
        assert_write_event::<BulkActionRan>(&events, |event| {
            event.resource == "tags" && event.action == "detach" && event.key == json!(detached.id)
        });
        assert!(Tag::find(detached.id).await?.is_some(), "a detached tag stays");
    }
    assert!(Tag::find(react.id).await?.is_some());
    Ok(())
}

#[laravel::test]
async fn the_attach_picker_finds_a_tag_by_its_handle_or_its_name(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Picked").await?;
    let wasm = create!(Tag {
        publication: &forge,
        name: "WebAssembly",
        handle: "wasm"
    })
    .await?;
    create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);

    // The picker loads its first tags as the modal opens.
    let page = tags.page().acting_as_staff(&editor).await.assert_halogen();
    page.equals(
        &format!(
            "{}.resource.table.headerActions.1.schema.0.relationship.preload",
            tags.prop()
        ),
        true,
    );

    let labels = |options: Value| -> Vec<String> {
        options
            .as_array()
            .expect("options")
            .iter()
            .map(|option| option["label"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    let by_handle = tags
        .linkable::<AttachAction>("wasm")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(labels(by_handle), ["WebAssembly"]);
    let by_name = tags
        .linkable::<AttachAction>("Rus")
        .acting_as_staff(&editor)
        .await
        .json();
    assert_eq!(labels(by_name), ["Rust"]);
    let all = tags.linkable::<AttachAction>("").acting_as_staff(&editor).await.json();
    assert_eq!(labels(all), ["Rust", "WebAssembly"]);

    tags.link::<AttachAction>([wasm.id])
        .acting_as_staff(&editor)
        .submitted_from(&tags.page_url())
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["WebAssembly"]);
    Ok(())
}

#[laravel::test]
async fn a_tag_typed_on_a_post_that_the_magazine_has_is_the_one_it_takes(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = User::factory().has(User::publications, &forge).create().await?;
    let post = draft(&editor, "Retagged").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let tags = app
        .halogen()
        .tenant(&forge)
        .relation_manager::<PostResource, TagsRelationManager>(post.id);
    let from = tags.page_url();
    let events = event::fake();

    // The manager's `CreateAction::create_with` finds the tag by its handle, and the post takes it.
    tags.store(FormData::new().set(Tag::name, "Rust lang").set(Tag::handle, "Rust"))
        .acting_as_staff(&editor)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["Rust"]);
    assert_eq!(Tag::query().count().await?, 1, "no second tag");
    assert_write_event::<RecordCreated>(&events, |event| event.resource == "tags" && event.key == json!(rust.id));
    // Typed again, the tag the post has stays one link.
    tags.store(FormData::new().set(Tag::name, "Rust").set(Tag::handle, "rustlang"))
        .acting_as_staff(&editor)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["Rust"]);
    // A tag the magazine hasn't is created and attached.
    tags.store(FormData::new().set(Tag::name, "Zig").set(Tag::handle, "zig"))
        .acting_as_staff(&editor)
        .submitted_from(&from)
        .await
        .assert_redirect();
    assert_eq!(linked(&post).await?, ["Rust", "Zig"]);

    // The Tags list's own create keeps the model's insert, which refuses a taken handle.
    app.halogen()
        .tenant(&forge)
        .store::<TagResource>(FormData::new().set(Tag::name, "Rust again").set(Tag::handle, "rust"))
        .acting_as_staff(&editor)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["handle"]);
    assert_eq!(Tag::query().count().await?, 2);
    Ok(())
}
