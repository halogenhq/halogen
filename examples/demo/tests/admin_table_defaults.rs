use app::admin::resources::{AnnouncementResource, CategoryResource};
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_table_sends_its_default_sort_and_whether_to_create_another(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .index::<AnnouncementResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .equals(
            "resource.table.defaultSort",
            json!({ "column": "created_at", "descending": true }),
        )
        .equals("resource.table.createAnother", true);
    app.halogen()
        .create::<CategoryResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .missing("resource.table.defaultSort")
        .missing("resource.table.createAnother");
    Ok(())
}
