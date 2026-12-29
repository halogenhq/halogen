//! The review desk through The Forge's MCP server: an editor's agent lists the posts that wait, and
//! without the version of a post that it read, never asks her to confirm its publish.

use app::admin::resources::PostResource;
use app::models::{Post, PostPolicy, Role, Stage, Tag, User};
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::TestMcp;
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{ToSpan, today};
use serde_json::{Value, json};

use crate::support::{draft, forge, staff};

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
            json!({ "resource": "posts", "tab": "needs_review", "filters": { "submitted_at": format!("..{week_ago}") } }),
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

/// The keys of `post`'s tags.
async fn tagged(post: &Post) -> laravel::Result<Vec<i64>> {
    Ok(post.tags().query().get().await?.iter().map(|tag| tag.id).collect())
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
