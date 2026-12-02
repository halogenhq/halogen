use app::admin::resources::PostResource;
use app::models::{Comment, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

/// The posts table's column named `name`, with its props.
fn column<'a>(page: &'a AssertableHalogenPage, name: &str) -> Option<&'a Value> {
    page.prop("resource.table.columns")
        .and_then(Value::as_array)
        .expect("the table's columns")
        .iter()
        .find(|column| column["name"] == name)
}

/// The titles of the listed posts, in order.
fn titles(page: &AssertableHalogenPage) -> Vec<String> {
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the listed records")
        .iter()
        .map(|record| record["title"].as_str().expect("a title").to_owned())
        .collect()
}

#[laravel::test]
async fn the_posts_list_shows_each_authors_name_and_comment_count(app: Application) -> laravel::Result<()> {
    let author = create!(User::factory() { name: "Ann Author" }).await?;
    let post = create!(Post::factory() { user: &author, title: "Commented" }).await?;
    for body in ["First", "Second"] {
        Comment::create().post_id(post.id).body(body).await?;
    }

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    index
        .equals("records.data.0.user__name", "Ann Author")
        .equals("records.data.0.comments_count", 2)
        .missing("records.data.0.user")
        .missing("records.data.0.user_id");
    let author_column = column(&index, "user__name").expect("the author column");
    assert_eq!(
        (
            &author_column["label"],
            &author_column["sortable"],
            &author_column["searchable"]
        ),
        (&json!("Author"), &json!(true), &json!(true))
    );
    let comments = column(&index, "comments_count").expect("the comment count column");
    assert_eq!(
        (&comments["label"], &comments["sortable"], &comments["alignment"]),
        (&json!("Comments"), &json!(false), &json!("end"))
    );
    Ok(())
}

#[laravel::test]
async fn a_post_without_comments_counts_none(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    create!(Post::factory() { user: &author }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("records.data.0.comments_count", 0);
    Ok(())
}

#[laravel::test]
async fn the_search_matches_the_authors_name(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    let ann = create!(User::factory() { name: "Ann Quillfeather", email: "ann@example.test" }).await?;
    let bob = create!(User::factory() { name: "Bob Inkwell", email: "bob@example.test" }).await?;
    let by_ann = create!(Post::factory() { user: &ann, title: "Spring notes" }).await?;
    let by_bob = create!(Post::factory() { user: &bob, title: "Autumn notes" }).await?;

    app.halogen()
        .search("quillfeather")
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([by_ann.id])
        .assert_can_not_see_table_records([by_bob.id]);
    Ok(())
}

#[laravel::test]
async fn the_list_sorts_by_the_authors_name(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    for (name, title) in [("Carol", "By Carol"), ("Alice", "By Alice"), ("Bob", "By Bob")] {
        let author = create!(User::factory() { name: name }).await?;
        create!(Post::factory() { user: &author, title: title }).await?;
    }

    let page = |sort: &str| app.halogen().sort(sort).index::<PostResource>().acting_as(&editor);
    let ascending = page("user__name").await.assert_halogen();
    assert_eq!(titles(&ascending), ["By Alice", "By Bob", "By Carol"]);
    let descending = page("-user__name").await.assert_halogen();
    assert_eq!(titles(&descending), ["By Carol", "By Bob", "By Alice"]);
    Ok(())
}

#[laravel::test]
async fn the_cursor_pages_through_posts_sorted_by_author(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    // Alice's nine posts and Bob's fill the first page of ten.
    for (name, title, posts) in [("Carol", "By Carol", 1), ("Alice", "By Alice", 9), ("Bob", "By Bob", 1)] {
        let author = create!(User::factory() { name: name }).await?;
        for _ in 0..posts {
            create!(Post::factory() { user: &author, title: title }).await?;
        }
    }

    let first = app
        .halogen()
        .sort("user__name")
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    let mut expected = vec!["By Alice"; 9];
    expected.push("By Bob");
    assert_eq!(titles(&first), expected);
    let cursor = first
        .prop("records.next_cursor")
        .and_then(Value::as_str)
        .expect("a next page")
        .to_owned();
    let second = app
        .halogen()
        .sort("user__name")
        .query([("cursor", cursor.as_str())])
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    assert_eq!(titles(&second), ["By Carol"]);
    Ok(())
}

#[laravel::test]
async fn a_column_the_policy_allows_shows_with_its_values(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory() { email: "root@admin.test" }).await?;
    create!(Post::factory() { user: &admin, cost: 120.5 }).await?;

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    assert!(column(&index, "cost").is_some(), "the schema has the cost column");
    index.equals("records.data.0.cost", 120.5);
    Ok(())
}
