use app::admin::resources::PostResource;
use app::models::{Post, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn each_word_of_the_search_matches_one_of_the_searchable_columns(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    let rusty = create!(User::factory() { name: "Rusty Quill", email: "rusty@example.test" }).await?;
    let notes = create!(Post::factory() { user: &editor, title: "Release notes for Rust" }).await?;
    let by_rusty = create!(Post::factory() { user: &rusty, title: "Release party" }).await?;
    let tips = create!(Post::factory() { user: &editor, title: "Rust tips" }).await?;
    let party = create!(Post::factory() { user: &editor, title: "Launch party" }).await?;

    let page = app
        .halogen()
        .search("rust   release")
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen();
    page.equals("resource.table.searchable", true)
        .assert_count_table_records(2)
        .assert_can_see_table_records([notes.id, by_rusty.id])
        .assert_can_not_see_table_records([tips.id, party.id]);

    app.halogen()
        .search(r#""party" launch"#)
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([party.id]);
    Ok(())
}

#[laravel::test]
async fn a_quoted_phrase_is_searched_as_a_whole(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    let train = create!(Post::factory() { user: &editor, title: "The rust release train" }).await?;
    let notes = create!(Post::factory() { user: &editor, title: "Release notes for Rust" }).await?;

    app.halogen()
        .search(r#""rust release""#)
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([train.id])
        .assert_can_not_see_table_records([notes.id]);
    Ok(())
}

#[laravel::test]
async fn a_search_finds_a_post_by_its_exact_id(app: Application) -> laravel::Result<()> {
    let editor = create!(User::factory() { name: "Eve Editor", email: "eve@example.test" }).await?;
    let first = create!(Post::factory() { user: &editor, title: "First post" }).await?;
    let second = create!(Post::factory() { user: &editor, title: "Second post" }).await?;

    app.halogen()
        .search(&second.id.to_string())
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([second.id])
        .assert_can_not_see_table_records([first.id]);

    // A word that isn't a number matches no ID, and leaves the text columns to match it.
    app.halogen()
        .search("first")
        .index::<PostResource>()
        .acting_as(&editor)
        .await
        .assert_halogen()
        .assert_count_table_records(1)
        .assert_can_see_table_records([first.id]);
    Ok(())
}
