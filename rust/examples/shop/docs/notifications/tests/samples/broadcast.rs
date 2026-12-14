//! The test samples of docs/rust/notifications/broadcast.md.

mod test_recipient {
    //#region notifications/broadcast/6
    use app::models::{Product, Role, User};
    use halogen::testing::prelude::*;
    use halogen::{Notification, Status};
    use laravel::broadcast;
    use laravel::testing::prelude::*;

    async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        let sold_out = Notification::new(format!("{} sold out", product.name))
            .status(Status::Danger);
        for admin in &admins {
            sold_out.clone().broadcast(admin).await?;
        }
        Ok(())
    }

    #[laravel::test]
    async fn the_admins_see_a_product_sell_out(_app: Application) -> laravel::Result<()> {
        let broadcasts = broadcast::fake();
        let admin = User::factory().create().await?;
        let product = Product::factory().create().await?;

        announce_sold_out(&product).await?;

        let title = format!("{} sold out", product.name);
        broadcasts.assert_notification_broadcast(&admin, &title);
        Ok(())
    }
    //#endregion notifications/broadcast/6
}
