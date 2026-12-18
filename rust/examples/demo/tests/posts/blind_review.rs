//! A hostile configuration: a resource that keeps the key of each post's author from its clients, and
//! shows the author all the same in its table, its View page and its search. What shows the author
//! leaves with the key, through the MCP server, the HTTP API and the assistant alike.

use app::models::{Category, Post, PostPolicy, Role, User};
use halogen::ai::{AiAccess, Scope, Tool};
use halogen::api::ApiAccess;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, Select, TextInput};
use halogen::schema::MessageStatus;
use halogen::table::{Group, SelectFilter, Table, TextColumn};
use halogen::testing::Reply;
use halogen::testing::prelude::*;
use laravel::db::Builder;
use laravel::foundation::Providers;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{forge, staff};

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    without_tenant_scope,
    user = User,
    slug = "blind-posts",
    record_title_attribute = Post::title,
    globally_searchable_attributes = [Post::title, (Post::user, User::name)]
)]
impl halogen::ResourceHooks for BlindPostResource {
    fn query(query: Builder<Post>, user: Option<&User>, _: &()) -> Builder<Post> {
        match user {
            Some(_) => query.with(Post::user),
            None => halogen::reaches_nothing(query),
        }
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            Select::relationship(Post::user_id, User::name).required(),
        ))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::new(Post::title),
            TextEntry::relationship(Post::user, User::name),
            TextEntry::relationship(Post::category, Category::name),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextColumn::new(Post::title).sortable().searchable(),
                TextColumn::relationship(Post::user, User::name).sortable().searchable(),
                TextColumn::relationship(Post::category, Category::name).sortable(),
            ))
            .filters((SelectFilter::relationship(Post::user, User::name),))
            .groups([Group::relationship(Post::user, User::name)])
    }

    fn ai() -> AiAccess<Self> {
        AiAccess::read().without_fields([Post::user_id])
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().without_fields([Post::user_id])
    }
}

fn with_blind_posts() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<BlindPostResource>());
            providers.add(app::write::panel());
        })
        .create()
}

/// A post of The Forge's in its News section, by a writer whose name no other record holds.
async fn signed_post() -> laravel::Result<Post> {
    let forge = forge().await?;
    let writer = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Quill" }).await?;
    let news = Category::create()
        .publication_id(forge.id)
        .name("News")
        .slug("news")
        .await?;
    create!(Post::factory() { user: &writer, title: "Rust 1.92 lands", category_id: news.id })
        .recycle(&forge)
        .await
}

fn assert_unsigned(answer: &Value) {
    let text = answer.to_string();
    assert!(!text.contains("Ann Quill") && !text.contains("\"user"), "{text}");
}

#[laravel::test(app = with_blind_posts)]
async fn an_agent_reads_no_author_whose_key_is_kept_out(app: Application) -> laravel::Result<()> {
    let post = signed_post().await?;
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    let mcp = app
        .halogen()
        .tenant(&forge)
        .mcp(&editor)
        .scopes([Scope::Read])
        .only::<BlindPostResource>();

    let described = mcp
        .tool(Tool::DescribeResources, json!({ "resource": "blind-posts" }))
        .await;
    let blind = described.assert_ok().structured()["resources"][0].clone();
    assert_eq!(blind["sorts"], json!(["title", "category__name"]));
    assert_eq!(blind["groups"], json!([]));
    assert_eq!(blind["filters"]["properties"], json!({}));
    assert_eq!(blind["search"]["columns"], json!(["title"]));
    assert_unsigned(&described.structured());

    let listed = mcp
        .tool(
            Tool::ListRecords,
            json!({ "resource": "blind-posts", "search": "Rust 1.92" }),
        )
        .await;
    listed.assert_ok().assert_structured(json!({
        "count": 1,
        "records": [{ "title": "Rust 1.92 lands", "attributes": { "category__name": "News" } }],
    }));
    assert_unsigned(&listed.structured());

    let read = mcp
        .tool(Tool::GetRecord, json!({ "resource": "blind-posts", "key": post.id }))
        .await;
    read.assert_ok()
        .assert_structured(json!({ "attributes": { "category__name": "News" }, "related": [] }));
    assert_unsigned(&read.structured());

    // A match, an order or a group would tell the author as well as their name does.
    mcp.tool(
        Tool::ListRecords,
        json!({ "resource": "blind-posts", "search": "Quill" }),
    )
    .await
    .assert_ok()
    .assert_structured(json!({ "count": 0 }));
    let found = mcp.tool(Tool::SearchRecords, json!({ "query": "Quill" })).await;
    assert_eq!(found.assert_ok().structured()["results"], json!([]));
    for asked in [
        json!({ "sort": "user__name" }),
        json!({ "group": "user__name" }),
        json!({ "filters": { "user": post.user_id } }),
    ] {
        let mut arguments = asked;
        arguments["resource"] = json!("blind-posts");
        mcp.tool(Tool::ListRecords, arguments)
            .await
            .assert_tool_error("invalid");
    }
    Ok(())
}

#[laravel::test(app = with_blind_posts)]
async fn a_script_reads_no_author_whose_key_is_kept_out(app: Application) -> laravel::Result<()> {
    let post = signed_post().await?;
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    let api = app.halogen().tenant(&forge).api(&editor);

    let listed = api.request(Method::GET, "/blind-posts?search=Rust").await;
    listed.assert_ok();
    let page = listed.json();
    assert_eq!(page["data"][0]["category__name"], "News", "{page}");
    assert_unsigned(&page["data"]);

    let read = api.get::<BlindPostResource>(post.id).await;
    read.assert_ok();
    assert_eq!(read.json()["category__name"], "News", "{}", read.json());
    assert_unsigned(&read.json());

    let found = api.request(Method::GET, "/blind-posts?search=Quill").await;
    assert_eq!(found.json()["data"], json!([]));
    for query in ["sort=user__name", "group=user__name", "filter%5Buser%5D=1"] {
        api.request(Method::GET, &format!("/blind-posts?{query}"))
            .await
            .assert_problem_status(422);
    }
    Ok(())
}

#[laravel::test(app = with_blind_posts)]
async fn the_assistant_sends_its_provider_no_author_whose_key_is_kept_out(app: Application) -> laravel::Result<()> {
    let post = signed_post().await?;
    let (forge, editor) = (forge().await?, staff(Role::Editor).await?);
    let provider = app.fake_assistant().script([
        Reply::call("describe-resources", json!({ "resource": "blind-posts" })),
        Reply::calls([
            (
                "list-records",
                json!({ "resource": "blind-posts", "search": "Rust 1.92" }),
            ),
            ("get-record", json!({ "resource": "blind-posts", "key": post.id })),
            // The panel's search finds Ann Quill on the Staff list, which the editor reads.
            ("list-records", json!({ "resource": "blind-posts", "search": "Quill" })),
        ]),
        Reply::text("The post doesn't say who wrote it."),
    ]);

    app.halogen()
        .tenant(&forge)
        .assistant(&editor)
        .send("Who wrote the Rust 1.92 post?")
        .await
        .assert_status(MessageStatus::Completed)
        .assert_tool_called(Tool::GetRecord);
    provider.assert_sent(|step| step.contains("Rust 1.92 lands"));
    provider.assert_not_prompted("Ann Quill");
    Ok(())
}
