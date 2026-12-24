//! The review desk through The Forge's MCP server. An editor's agent lists unclaimed posts and
//! publishes a post once she confirms it. A change since she read it blocks the publish even after
//! confirmation. Without the version she read, the agent never asks her to confirm.

use app::admin::resources::PostResource;
use app::models::{Post, PostPolicy, Role, Stage, Tag, User};
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::TestMcp;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan, today};
use serde_json::{Value, json};

use crate::support::{draft, forge, staff};

/// The version of `post` that get-record gives `mcp`'s client.
async fn version<T>(mcp: &TestMcp<'_, User, T>, post: &Post) -> Value {
    let read = mcp
        .tool(Tool::GetRecord, json!({ "resource": "posts", "key": post.id }))
        .await;
    read.assert_ok();
    read.structured()["version"].clone()
}

#[laravel::test]
async fn needs_review_lists_only_posts_in_review_without_a_reviewer(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let _public = storage::fake("public")?;
    app.seed(app::seeders::newsroom).await;
    let forge = forge().await?;
    let editor = User::query()
        .filter(User::role.eq(Role::Editor))
        .first_or_fail()
        .await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);
    let arguments = json!({ "resource": "posts", "read": "needs_review", "per_page": 5 });
    let seeded = mcp.tool(Tool::ListRecords, arguments.clone()).await;
    assert_eq!(seeded.assert_ok().structured()["records"], json!([]));

    let post = create!(Post::factory().stage(Stage::InReview) {
        publication: &forge,
        user: &editor,
        title: "Async Rust in production",
    })
    .await?;
    let listed = mcp.tool(Tool::ListRecords, arguments).await;
    listed.assert_ok().assert_structured(json!({
        "count": 1,
        "records": [{ "key": post.id.to_string(), "title": post.title }],
    }));
    Ok(())
}

#[laravel::test]
async fn an_editor_s_agent_lists_the_posts_that_have_waited_in_review_for_a_week(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let mcp = app.halogen().tenant(&forge).mcp(&editor);
    let mut waiting = draft(&writer, "Pinning, a year on").await?;
    waiting.update().stage(Stage::InReview).await?;
    app.travel(8.days());
    let mut fresh = draft(&writer, "Async traits in practice").await?;
    fresh.update().stage(Stage::InReview).await?;

    let week_ago = today().minus(7.days());
    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "posts", "read": "needs_review", "filters": { "submitted_at": format!("..{week_ago}") } }),
        )
        .await;
    listed.assert_ok().assert_structured(json!({
        "count": 1,
        "records": [{ "key": waiting.id.to_string(), "title": waiting.title }],
    }));

    // A save of a post in review leaves its date, and one sent back to its writer is dated again.
    let submitted = Post::find_or_fail(waiting.id).await?.submitted_at;
    waiting.update().title("Pinning, two years on").await?;
    assert_eq!(Post::find_or_fail(waiting.id).await?.submitted_at, submitted);
    waiting.update().stage(Stage::Draft).await?;
    waiting.update().stage(Stage::InReview).await?;
    assert!(Post::find_or_fail(waiting.id).await?.submitted_at > submitted);
    Ok(())
}

#[laravel::test]
async fn an_editor_s_agent_publishes_a_post_once_she_confirms_it(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Async traits, a year on").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    mcp.tools().await.assert_listed([Tool::RunAction]);
    let version = version(&mcp, &post).await;
    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": version }),
        )
        .await;
    assert_eq!(asked.assert_input_required(), "Publish “Async traits, a year on”?");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "nothing runs before she answers"
    );

    mcp.accept(&asked).await.assert_ok().assert_structured(json!({
        "resource": "posts",
        "action": "publish",
        "outcomes": [{ "key": post.id.to_string(), "title": "Async traits, a year on", "outcome": "succeeded" }],
    }));
    assert!(Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn an_agent_reads_what_publish_does_in_the_newsroom_s_words(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);
    mcp.tool(Tool::DescribeResources, json!({ "resource": "posts" }))
        .await
        .assert_ok()
        .assert_structured(json!({
            "resources": [{
                "actions": [{
                    "name": "publish",
                    "description": "Publishes the post for readers: now, or at `published_at` when the editor gives a time.",
                    "input": { "properties": { "published_at": { "format": "date-time" } } },
                }],
            }],
        }));
    Ok(())
}

/// The keys of `post`'s tags.
async fn tagged(post: &Post) -> laravel::Result<Vec<i64>> {
    Ok(post.tags().query().get().await?.iter().map(|tag| tag.id).collect())
}

#[laravel::test]
async fn an_editor_s_agent_tags_a_post_and_takes_a_tag_off_once_she_confirms_it(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Async traits, a year on").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Write]);

    let described = mcp.tool(Tool::DescribeResources, json!({ "resource": "posts" })).await;
    described.assert_ok().assert_structured(json!({
        "resources": [{
            "relationships": [{ "name": "tags", "relatedResource": "tags", "actions": ["attach", "detach"], "input": null }],
        }],
    }));
    let tag = json!({
        "resource": "posts",
        "relationship": "tags",
        "record": post.id,
        "action": "attach",
        "keys": [rust.id],
    });
    mcp.tool(Tool::RunAction, tag)
        .await
        .assert_ok()
        .assert_structured(json!({
            "resource": "posts",
            "action": "attach",
            "outcomes": [{ "key": rust.id.to_string(), "outcome": "succeeded" }],
        }));
    assert_eq!(tagged(&post).await?, [rust.id]);

    let untag = json!({
        "resource": "posts",
        "relationship": "tags",
        "record": post.id,
        "action": "detach",
        "keys": [rust.id],
    });
    let asked = mcp.tool(Tool::RunAction, untag).await;
    assert_eq!(
        asked.assert_input_required(),
        "Remove “Rust” (Post “Async traits, a year on”, Tags)?"
    );
    assert_eq!(tagged(&post).await?, [rust.id], "nothing runs before she answers");
    let untagged = mcp.accept(&asked).await;
    untagged.assert_ok();
    // The tags' own resource may keep their titles from an agent.
    assert_eq!(untagged.structured()["outcomes"][0]["title"], Value::Null);
    assert!(tagged(&post).await?.is_empty());
    assert_eq!(
        Tag::query().filter(Tag::id.eq(rust.id)).count().await?,
        1,
        "the tag itself stays"
    );
    Ok(())
}

#[laravel::test]
async fn a_detach_names_nothing_that_the_client_can_t_read(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Async traits, a year on").await?;
    let tag = async |name: &'static str, handle: &'static str| {
        create!(Tag {
            publication: &forge,
            name: name,
            handle: handle
        })
        .await
    };
    let (linked, other) = (tag("Rust", "rust").await?, tag("Embargoed", "embargoed").await?);
    post.tags().attach(&linked).await?;
    let detach = |key: i64| {
        json!({
            "resource": "posts",
            "relationship": "tags",
            "record": post.id,
            "action": "detach",
            "keys": [key],
        })
    };

    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Write]);
    let refused = mcp.tool(Tool::RunAction, detach(other.id)).await;
    refused.assert_tool_error("not_found");
    assert!(!refused.text().contains("Embargoed"), "{}", refused.text());

    let writer = app.halogen().tenant(&forge).mcp(&editor).scopes([Scope::Write]);
    let asked = writer.tool(Tool::RunAction, detach(linked.id)).await;
    assert_eq!(
        asked.assert_input_required(),
        format!("Remove “{}” (Post “{}”, Tags)?", linked.id, post.id)
    );
    Ok(())
}

// The client sends the state back, and a request has a limit.
#[laravel::test]
async fn a_question_s_state_is_small_whatever_it_is_about(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Async traits, a year on").await?;
    let mut keys = Vec::new();
    for number in 0..200 {
        let tag = create!(Tag {
            publication: &forge,
            name: format!("Topic {number}"),
            handle: format!("topic-{number}")
        })
        .await?;
        post.tags().attach(&tag).await?;
        keys.push(tag.id.to_string());
    }
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Write]);
    let detach = json!({
        "resource": "posts",
        "relationship": "tags",
        "record": post.id,
        "action": "detach",
        "keys": keys,
    });

    let asked = mcp.tool(Tool::RunAction, detach).await;
    asked.assert_input_required();
    assert!(asked.request_state().len() < 1024, "{}", asked.request_state());
    mcp.accept(&asked).await.assert_ok();
    assert!(tagged(&post).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_read_token_tags_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&editor, "Async traits, a year on").await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    let mcp = app.halogen().tenant(&forge).mcp(&editor).scopes([Scope::Read]);
    let tag = json!({
        "resource": "posts",
        "relationship": "tags",
        "record": post.id,
        "action": "attach",
        "keys": [rust.id],
    });
    let refused = mcp.tool(Tool::RunAction, tag).await;
    refused.assert_status(403);
    let challenge = refused.header("www-authenticate").unwrap_or_default();
    assert!(
        challenge.contains("error=\"insufficient_scope\"") && challenge.contains("write"),
        "{challenge}"
    );
    assert!(tagged(&post).await?.is_empty());
    Ok(())
}

#[laravel::test]
async fn a_post_changed_since_its_version_was_read_publishes_nothing(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Pinning in practice").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);
    let read = version(&mcp, &post).await;
    let arguments = json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": read.clone() });

    // The editor confirmed the publish of the post as she read it, then its writer saved it again.
    let asked = mcp.tool(Tool::RunAction, arguments.clone()).await;
    asked.assert_input_required();
    app.halogen()
        .tenant(&forge)
        .mcp(&writer)
        .scopes([Scope::Read, Scope::Write])
        .tool(
            Tool::UpdateRecord,
            json!({ "resource": "posts", "key": post.id, "version": read, "values": { "title": "Pinning, in practice" } }),
        )
        .await
        .assert_ok();
    mcp.accept(&asked).await.assert_tool_error("stale");
    assert!(!Post::find_or_fail(post.id).await?.published);

    // Asked again with the stale version, the agent learns at once, before the editor is asked.
    mcp.tool(Tool::RunAction, arguments).await.assert_tool_error("stale");
    Ok(())
}

#[laravel::test]
async fn a_publish_without_the_post_s_version_asks_the_editor_nothing_and_publishes_nothing(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let post = draft(&staff(Role::Author).await?, "Error handling, revisited").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions]);

    for arguments in [
        json!({ "resource": "posts", "action": "publish", "keys": [post.id] }),
        json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": null }),
    ] {
        let refused = mcp.tool(Tool::RunAction, arguments).await;
        refused.assert_tool_error("invalid");
        assert!(refused.text().contains("`version`"), "{}", refused.text());
    }
    assert!(!Post::find_or_fail(post.id).await?.published);
    Ok(())
}

#[laravel::test]
async fn a_client_that_opens_urls_alone_confirms_the_publish_in_the_panel(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    let post = draft(&writer, "Arenas without tears").await?;
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read, Scope::Actions])
        .capabilities(json!({ "elicitation": { "url": {} } }));
    let version = version(&mcp, &post).await;

    let asked = mcp
        .tool(
            Tool::RunAction,
            json!({ "resource": "posts", "action": "publish", "keys": [post.id], "version": version }),
        )
        .await;
    asked.assert_input_required_at(&format!(
        "http://localhost/admin/forge/posts?action=publish&record={}&version={version}",
        post.id
    ));
    mcp.accept(&asked).await.assert_tool_error("confirm_in_panel");
    assert!(
        !Post::find_or_fail(post.id).await?.published,
        "the panel's modal publishes it"
    );
    Ok(())
}

#[laravel::test]
async fn an_admin_s_agent_reads_the_desk_by_stage_and_sums_no_fee(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    draft(&writer, "Async traits, a year on").await?;
    draft(&writer, "Pinning in practice").await?;
    let mcp = app.halogen().tenant(&forge).mcp(&admin);

    let described = mcp.tool(Tool::DescribeResources, json!({ "resource": "posts" })).await;
    assert_eq!(
        described.structured()["resources"][0]["groups"],
        json!([
            { "name": "stage", "label": "Stage" },
            { "name": "category__name", "label": "Section" },
        ])
    );

    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "posts", "group": "stage", "summaries": true }),
        )
        .await;
    listed.assert_ok();
    let page = listed.structured();
    assert!(
        page["groups"].as_array().is_some_and(|groups| !groups.is_empty()),
        "{page}"
    );
    // The fee is the list's one sum, and no AI client reads it, an admin's included.
    let summaries = serde_json::to_string(&page["summaries"])?;
    assert!(!summaries.contains("fee"), "{summaries}");
    mcp.tool(Tool::ListRecords, json!({ "resource": "posts", "group": "fee" }))
        .await
        .assert_tool_error("invalid");
    Ok(())
}

/// A credential for the posts alone learns of no other resource, and one that only reads, of no action.
#[laravel::test]
async fn a_description_names_what_the_credential_reaches_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let described = async |mcp: TestMcp<'_, User, _>| {
        let described = mcp.tool(Tool::DescribeResources, json!({ "resource": "posts" })).await;
        described.assert_ok();
        described.structured()["resources"][0].clone()
    };
    let related = |posts: &Value| {
        let fields = posts["fields"].as_array().into_iter().flatten();
        let mut related: Vec<String> = fields
            .filter_map(|field| field["relatedResource"].as_str().map(str::to_owned))
            .collect();
        related.sort();
        related.dedup();
        related
    };

    let posts = described(app.halogen().tenant(&forge).mcp(&editor)).await;
    assert!(related(&posts).contains(&"categories".to_owned()), "{posts}");
    assert_eq!(posts["actions"], json!([]));

    let posts = described(app.halogen().tenant(&forge).mcp(&editor).only::<PostResource>()).await;
    assert!(!related(&posts).contains(&"categories".to_owned()), "{posts}");
    Ok(())
}

/// The admins alone see who reviews a post.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "assignments")]
impl halogen::ResourceHooks for AssignmentResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            Select::relationship(Post::reviewer_id, User::name).visible_for(PostPolicy::view_fee),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read()
    }
}

fn with_assignments() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<AssignmentResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_assignments)]
async fn an_agent_follows_no_relationship_that_the_form_hides_from_its_user(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let reviewer = staff(Role::Author).await?;
    let mut post = draft(&staff(Role::Author).await?, "Rust 1.92 lands").await?;
    post.update().reviewer_id(Some(reviewer.id)).await?;

    for (role, related) in [
        (
            Role::Admin,
            json!([{ "field": "reviewer_id", "resource": "staff", "key": reviewer.id.to_string() }]),
        ),
        (Role::Editor, json!([])),
    ] {
        let reader = staff(role).await?;
        let read = app
            .halogen()
            .tenant(&forge)
            .mcp(&reader)
            .tool(Tool::GetRecord, json!({ "resource": "assignments", "key": post.id }))
            .await;
        read.assert_ok();
        let record = read.structured();
        assert_eq!(record["related"], related, "{role:?} reads {record}");
        assert_eq!(
            record["attributes"].get("reviewer_id").is_some(),
            role == Role::Admin,
            "{role:?} reads {record}"
        );
    }
    Ok(())
}
