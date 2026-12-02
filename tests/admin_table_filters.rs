use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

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
