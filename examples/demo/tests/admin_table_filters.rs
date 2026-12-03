use app::admin::resources::{CommentResource, PostResource};
use app::models::{Comment, Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn the_mine_toggle_keeps_the_users_own_posts(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let anns = create!(Post::factory() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;

    app.halogen()
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(
            "resource.table.filters.4",
            json!({ "component": "QueryFilter", "name": "mine", "label": "My posts", "toggle": true }),
        )
        .assert_can_see_table_records([anns.id, bobs.id]);

    app.halogen()
        .filter("mine", 1)
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals("query.filters.mine", "1")
        .assert_can_see_table_records([anns.id])
        .assert_can_not_see_table_records([bobs.id]);

    // Off, the toggle doesn't filter.
    app.halogen()
        .filter("mine", 0)
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id]);
    Ok(())
}

#[laravel::test]
async fn a_repeated_filter_key_keeps_the_records_of_each_value(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let draft = create!(Post::factory() { user: &admin, status: "draft" }).await?;
    let published = create!(Post::factory() { user: &admin, status: "published" }).await?;
    let review = create!(Post::factory() { user: &admin, status: "review" }).await?;

    app.halogen()
        .query([
            ("filter[status][]", "draft"),
            ("filter[status][]", "published"),
            ("filter[status][]", "unknown"),
        ])
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals("query.filters.status", json!(["draft", "published", "unknown"]))
        .assert_can_see_table_records([draft.id, published.id])
        .assert_can_not_see_table_records([review.id]);

    app.halogen()
        .filter("status", "review")
        .index::<PostResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_can_see_table_records([review.id])
        .assert_can_not_see_table_records([draft.id, published.id]);
    Ok(())
}

#[laravel::test]
async fn a_date_filter_keeps_the_records_of_a_range_of_days(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let post = create!(Post::factory() { user: &admin }).await?;
    let mut comments = Vec::new();
    for (body, at) in [
        ("Before", "2026-01-31T23:59:59Z"),
        ("First day", "2026-02-01T00:00:00Z"),
        ("Last day", "2026-02-28T23:59:59.5Z"),
        ("After", "2026-03-01T00:00:00Z"),
    ] {
        let mut comment = Comment::create().post_id(post.id).body(body).await?;
        let at: Timestamp = at.parse().expect("a timestamp");
        comment.update().created_at(at).await?;
        comments.push(comment.id);
    }
    let [before, first, last, after] = comments[..] else {
        unreachable!("four comments")
    };
    let filtered = |range: &str| {
        app.halogen()
            .filter("created_at", range)
            .index::<CommentResource>()
            .acting_as(&admin)
    };

    // The timestamps compare as timestamps, from the first instant of a day to the last of another.
    filtered("2026-02-01..2026-02-28")
        .await
        .assert_halogen()
        .assert_can_see_table_records([first, last])
        .assert_can_not_see_table_records([before, after]);
    filtered("2026-02-01..")
        .await
        .assert_halogen()
        .assert_can_see_table_records([first, last, after])
        .assert_can_not_see_table_records([before]);
    filtered("..2026-01-31")
        .await
        .assert_halogen()
        .assert_can_see_table_records([before])
        .assert_can_not_see_table_records([first, last, after]);
    Ok(())
}

#[laravel::test]
async fn the_author_filter_constrains_through_the_relation(app: Application) -> laravel::Result<()> {
    let ann = User::factory().create().await?;
    let bob = User::factory().create().await?;
    let cat = User::factory().create().await?;
    let anns = create!(Post::factory() { user: &ann }).await?;
    let bobs = create!(Post::factory() { user: &bob }).await?;
    let cats = create!(Post::factory() { user: &cat }).await?;

    // The filter is named after `Post::user`, and keeps the posts whose author is one of the keys.
    app.halogen()
        .query([
            ("filter[user][]", ann.id.to_string()),
            ("filter[user][]", bob.id.to_string()),
        ])
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .equals(
            "resource.table.filters.2.relationship",
            json!({ "name": "user", "titleAttribute": "name" }),
        )
        .assert_can_see_table_records([anns.id, bobs.id])
        .assert_can_not_see_table_records([cats.id]);

    // A key that isn't one of the related model's is ignored, and the foreign key is no filter.
    app.halogen()
        .query([
            ("filter[user][]", "x".to_owned()),
            ("filter[user][]", cat.id.to_string()),
        ])
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([cats.id])
        .assert_can_not_see_table_records([anns.id, bobs.id]);
    app.halogen()
        .filter("user_id", ann.id)
        .index::<PostResource>()
        .acting_as(&ann)
        .await
        .assert_halogen()
        .assert_can_see_table_records([anns.id, bobs.id, cats.id]);
    Ok(())
}
