//! A product's View page: its infolist, which the whole team reads, the cost that only
//! the admins receive, and the search engines' section that loads once it shows.

use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_an_admin_receives_a_products_cost(app: Application) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    // SQLite drops a decimal's trailing zero, so the cents end in another digit.
    let product = create!(Product::factory() {
        name: "Aria Wireless Headphones",
        cost: Some("118.45".parse::<Decimal>()?),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ProductResource>()
        .assert_infolist_entry_state(Product::name, "Aria Wireless Headphones")
        .assert_infolist_entry_state(Product::cost, "118.45");

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<ProductResource>()
        .assert_infolist_entry_exists(Product::price)
        .missing("record.cost");
    Ok(())
}

#[laravel::test]
async fn the_search_engines_section_loads_once_it_shows(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        keywords: Some("headphones, wireless, noise cancelling"),
    })
    .await?;

    let view = app
        .halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen();
    view.missing("lazyEntries.search-engines");

    view.reload_only(&["lazyEntries.search-engines"])
        .await
        .equals(
            "lazyEntries.search-engines.values.keywords",
            "headphones, wireless, noise cancelling",
        )
        .equals(
            "lazyEntries.search-engines.values.structured_data",
            json!(null),
        );
    Ok(())
}
