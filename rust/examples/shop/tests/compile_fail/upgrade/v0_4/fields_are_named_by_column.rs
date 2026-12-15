//#region upgrade/0-4/test-kit-before
use app::admin::resources::ProductResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let page = app
        .halogen()
        .create::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    page.assert_form_field_visible("sku");
    assert_eq!(page.form_field("sku")["required"], true);
    Ok(())
}
//#endregion upgrade/0-4/test-kit-before

fn main() {}
