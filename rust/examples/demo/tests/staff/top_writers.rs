//! The staff list's Top writers lens: the writers whose posts readers got this quarter, from the most
//! posts down, who reaches it, what its selection covers and what an AI client reads of it.

use app::admin::resources::StaffResource;
use app::models::{Post, Publication, Role, User};
use halogen::action::DeleteBulkAction;
use halogen::mcp::Tool;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::{Dates, ToSpan};
use serde_json::Value;

use crate::support::{Masthead, forge, staff};

const LENS: &str = "top-writers";

/// Posts of `writer` that readers got today, and one from before the quarter.
async fn publish(writer: &User, forge: &Publication, posts: usize) -> laravel::Result<()> {
    for _ in 0..posts {
        create!(Post::factory().published() { publication: forge, user: writer }).await?;
    }
    create!(Post::factory().published() {
        publication: forge,
        user: writer,
        published_at: laravel::now().minus(100.days()),
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn the_quarter_s_writers_are_listed_from_the_most_posts_down(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    publish(&masthead.contributor, &forge, 1).await?;
    publish(&masthead.author, &forge, 2).await?;
    // Out of the quarter, and a draft.
    publish(&masthead.viewer, &forge, 0).await?;
    create!(Post::factory() { publication: &forge, user: &masthead.moderator }).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .lens(LENS)
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_halogen()
        .resource::<StaffResource>();
    page.equals("resource.slug", "staff")
        .equals("resource.lens", LENS)
        .assert_count_table_records(2)
        .equals("records.data.0.id", masthead.author.id)
        .equals("records.data.0.posts_this_quarter_count", 2)
        .equals("records.data.1.id", masthead.contributor.id)
        .equals("records.data.1.posts_this_quarter_count", 1)
        .missing("records.data.0.email")
        .missing("records.data.0.posts_this_quarter_sum_fee");
    let columns: Vec<&str> = page
        .prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the lens's columns")
        .iter()
        .filter_map(|column| column["name"].as_str())
        .collect();
    assert_eq!(columns, ["avatar", "name", "role", "posts_this_quarter_count"]);

    // The list and the lens link to each other.
    page.equals(
        "resource.breadcrumbs",
        json!([{ "title": "Staff", "url": "http://localhost/admin/forge/staff" }]),
    )
    .equals(
        "heading",
        json!({ "title": "Top writers", "breadcrumb": "Top writers" }),
    )
    .equals(
        "subNavigation",
        json!([
            { "label": "Staff", "icon": "users", "url": "http://localhost/admin/forge/staff" },
            {
                "label": "Top writers",
                "icon": "trophy",
                "url": "http://localhost/admin/forge/staff/lenses/top-writers",
                "isActive": true,
            },
        ]),
    );
    app.halogen()
        .tenant(&forge)
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_halogen()
        .missing("resource.lens")
        .equals(
            "subNavigation",
            json!([
                { "label": "Staff", "icon": "users", "url": "http://localhost/admin/forge/staff", "isActive": true },
                {
                    "label": "Top writers",
                    "icon": "trophy",
                    "url": "http://localhost/admin/forge/staff/lenses/top-writers",
                },
            ]),
        );
    Ok(())
}

#[laravel::test]
async fn a_lens_opens_for_whoever_lists_the_staff_and_reaches_no_more_of_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    publish(&masthead.author, &forge, 1).await?;
    publish(&masthead.contributor, &forge, 1).await?;

    // A writer's list holds their own record, and so does the lens.
    app.halogen()
        .tenant(&forge)
        .lens(LENS)
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.author)
        .await
        .assert_halogen()
        .resource::<StaffResource>()
        .assert_can_see_table_records([masthead.author.id])
        .assert_count_table_records(1);
    app.halogen()
        .tenant(&forge)
        .lens(LENS)
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.moderator)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .lens("worst-writers")
        .index::<StaffResource>()
        .acting_as_past_challenge(&masthead.admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_whole_selection_of_a_lens_is_what_the_lens_lists(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let writer = staff(Role::Author).await?;
    let idle = staff(Role::Contributor).await?;
    publish(&writer, &forge, 1).await?;

    // The writer still has posts, so the delete skips them, and no one else was selected.
    app.halogen()
        .tenant(&forge)
        .lens(LENS)
        .call_bulk_action_on_matching::<StaffResource, DeleteBulkAction>(())
        .acting_as_past_challenge(&admin)
        .await;
    app.assert_database_has("users", json!({ "id": writer.id })).await;
    app.assert_database_has("users", json!({ "id": idle.id })).await;
    Ok(())
}

#[laravel::test]
async fn an_ai_client_reads_a_lens_by_its_name(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let writer = staff(Role::Author).await?;
    publish(&writer, &forge, 1).await?;
    let mcp = app.halogen().tenant(&forge).mcp(&editor);

    let described = mcp
        .tool(Tool::DescribeResources, json!({ "resource": "staff" }))
        .await
        .structured();
    let read = &described["resources"][0]["reads"][0];
    assert_eq!((&read["name"], &read["label"]), (&json!(LENS), &json!("Top writers")));

    mcp.tool(Tool::ListRecords, json!({ "resource": "staff", "read": LENS }))
        .await
        .assert_ok()
        .assert_structured(json!({ "count": 1, "records": [{ "key": writer.id.to_string(), "title": writer.name }] }));
    mcp.tool(
        Tool::ListRecords,
        json!({ "resource": "staff", "read": "worst-writers" }),
    )
    .await
    .assert_tool_error("invalid");
    Ok(())
}
