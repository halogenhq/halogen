use app::admin::resources::PostResource;
use app::models::{Post, User};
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

#[laravel::test]
async fn columns_carry_their_formats(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    create!(Post::factory() { user: &author, status: "review" }).await?;

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    index.equals("records.data.0.status", "review");
    let status = column(&index, "status").expect("the status column");
    assert_eq!(status["badge"], json!(true));
    assert_eq!(
        status["labels"],
        json!([
            { "value": "draft", "label": "Draft" },
            { "value": "review", "label": "In review" },
            { "value": "published", "label": "Published" },
        ])
    );
    let reading_time = column(&index, "reading_time").expect("the reading time column");
    assert_eq!(
        (&reading_time["numeric"], &reading_time["suffix"]),
        (&json!({ "decimalPlaces": 0 }), &json!(" min"))
    );
    assert_eq!(
        (&reading_time["alignment"], &reading_time["visibleFrom"]),
        (&json!("end"), &json!("md"))
    );
    assert_eq!(
        (&reading_time["toggleable"], &reading_time["toggledHiddenByDefault"]),
        (&json!(true), &json!(true))
    );
    Ok(())
}

#[laravel::test]
async fn a_column_the_policy_denies_leaves_the_page(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    create!(Post::factory() { user: &author, cost: 120.5 }).await?;

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    assert!(column(&index, "cost").is_none(), "the schema has no cost column");
    index.has("records.data.0.title").missing("records.data.0.cost");
    Ok(())
}

#[laravel::test]
async fn a_column_carries_its_description_to_the_page(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    create!(Post::factory() { user: &author, canonical_url: "https://example.com/first" }).await?;

    let index = app
        .halogen()
        .index::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let title = column(&index, "title").expect("the title column");
    assert_eq!(title["description"], json!("canonical_url"));
    index.equals("records.data.0.canonical_url", "https://example.com/first");
    Ok(())
}
