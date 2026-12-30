//! The test samples of docs/ai-and-api/http-api.md.

//#region integrations/http-api/9
use app::models::{Order, User};
use halogen::ai::Scope;
use halogen::testing::prelude::*;
use integrations::http_api::{enable_api, orders::OrderResource};
use laravel::testing::prelude::*;

/// Omit `app = with_api` if the application's own panel serves the API.
fn with_api() -> Application {
    app::testing::create_with(enable_api::panel())
}

#[laravel::test(app = with_api)]
async fn the_warehouse_reads_an_order(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .api(&staff)
        .scopes([Scope::Read])
        .get::<OrderResource>(&order.number)
        .await
        .assert_ok();
    Ok(())
}
//#endregion integrations/http-api/9

#[laravel::test(app = with_api)]
async fn even_an_admin_cannot_read_or_write_the_order_taker(
    app: Application,
) -> laravel::Result<()> {
    use laravel::http::Method;
    use laravel::model::create;

    let admin = User::factory().create().await?;
    let order = create!(Order::factory() { user_id: Some(admin.id) }).await?;
    let api = app.halogen().api(&admin).scopes(Scope::ALL);
    let read = api.get::<OrderResource>(&order.number).await;
    read.assert_ok();
    assert!(read.json().get("user_id").is_none());
    api.request(Method::GET, "/orders?sort=user_id")
        .await
        .assert_problem_status(422);
    api.patch::<OrderResource>(&order.number, json!({ "user_id": null }))
        .header(
            "if-match",
            read.header("etag").expect("the order's version"),
        )
        .await
        .assert_problem(422, "/user_id");
    api.delete::<OrderResource>(&order.number)
        .await
        .assert_problem_status(404);
    Ok(())
}

fn api_only() -> Application {
    app::testing::create_with(integrations::http_api::api_only::integrations())
}

#[laravel::test(app = api_only)]
async fn the_marketplace_reads_the_feed_and_updates_only_the_price(
    app: Application,
) -> laravel::Result<()> {
    use app::models::Product;
    use integrations::http_api::products::ProductResource;
    use laravel::model::create;

    let admin = User::factory().create().await?;
    let product = create!(Product::factory() { stock: 3 }).await?;
    let api = app
        .halogen()
        .api(&admin)
        .scopes([Scope::Read, Scope::Write]);
    let read = api.get::<ProductResource>(&product.slug).await;
    read.assert_ok();
    assert_eq!(
        read.json(),
        json!({
            "sku": product.sku,
            "name": product.name,
            "price": product.price.to_string(),
            "in_stock": true,
        })
    );
    let etag = read.header("etag").expect("the product's version");
    api.patch::<ProductResource>(
        &product.slug,
        json!({ "name": "Free", "price": "0.00" }),
    )
    .header("if-match", etag)
    .await
    .assert_problem(422, "/name");
    api.patch::<ProductResource>(&product.slug, json!({ "price": "19.99" }))
        .header("if-match", etag)
        .await
        .assert_ok();
    let saved = Product::find_or_fail(product.id).await?;
    assert_eq!(saved.price.to_string(), "19.99");
    assert_eq!(saved.name, product.name);
    app.get("/integrations/login").await.assert_not_found();
    Ok(())
}

fn with_files() -> Application {
    app::testing::configure(app::configure_with(enable_api::panel()).with_routing(
        |routing, _| {
            routing.api(integrations::http_api::files::routes);
        },
    ))
    .create()
}

#[laravel::test(app = with_files)]
async fn a_script_downloads_the_manual_of_a_product_that_its_user_may_view(
    app: Application,
) -> laravel::Result<()> {
    use app::models::{AccessToken, Product, ProductStatus};
    use halogen::ai::{AccessTokens, Grant};
    use laravel::model::create;
    use laravel::storage;

    storage::fake("local")?;
    storage::disk("local")?
        .put("manuals/aria.pdf", "%PDF-1.7")
        .await?;
    let draft = create!(Product::factory() {
        status: ProductStatus::Draft,
        manual: Some("manuals/aria.pdf".to_owned()),
    })
    .await?;
    let bare = create!(Product::factory() { manual: None }).await?;
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let read = async |user: &User, resource: &'static str, id: i64| {
        let token = AccessTokens::<User>::of::<AccessToken>()
            .create(&app::admin::panel(), user, "Script")
            .grant(Grant::new([Scope::Read]).only([resource]))
            .await
            .expect("a token");
        app.get(format!("/api/products/{id}/manual"))
            .header("authorization", format!("Bearer {}", token.plain_text()))
            .await
    };

    let manual = read(&admin, "products", draft.id).await;
    manual.assert_ok();
    assert_eq!(manual.text(), "%PDF-1.7");
    read(&staff, "products", draft.id).await.assert_forbidden();
    read(&admin, "orders", draft.id).await.assert_forbidden();
    read(&admin, "products", bare.id).await.assert_not_found();
    app.get(format!("/api/products/{}/manual", draft.id))
        .await
        .assert_unauthorized();
    Ok(())
}
