//! The test samples of docs/rust/notifications/database.md.

mod queue_delivery_several_users_3 {
    //#region notifications/database/8
    use halogen::Status;
    use laravel::notification;

    use crate::models::{Order, User};

    pub struct OrderCancelled {
        pub order: Order,
    }

    #[notification]
    impl OrderCancelled {
        #[via(halogen::Database)]
        fn database(&self, _user: &User) -> halogen::Notification {
            halogen::Notification::new(format!(
                "Order #{} was cancelled",
                self.order.number
            ))
            .status(Status::Danger)
        }
    }
    //#endregion notifications/database/8
}

mod prune_read_messages {
    //#region notifications/database/12
    use laravel::schedule::{self, Schedule};
    use laravel::time::ToSpan;

    use crate::models::DatabaseNotification;

    #[schedule::tasks]
    fn schedule(schedule: &mut Schedule) {
        schedule.call(prune_notifications).daily();
    }

    /// Deletes the notifications read more than 90 days ago.
    async fn prune_notifications() -> laravel::Result<()> {
        let cutoff = laravel::now() - 90.days();
        DatabaseNotification::query()
            .filter(DatabaseNotification::read_at.lt(&cutoff))
            .delete()
            .await?;
        Ok(())
    }
    //#endregion notifications/database/12
}

mod test_recipients_content {
    //#region notifications/database/13
    use app::models::{Product, Role, User};
    use halogen::testing::prelude::*;
    use halogen::{Notification, Status};
    use laravel::notification;
    use laravel::testing::prelude::*;

    async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
        let admins = User::query()
            .filter(User::role.eq(Role::Admin))
            .get()
            .await?;
        let sold_out = Notification::new(format!("{} sold out", product.name))
            .status(Status::Danger);
        notification::to(admins.as_slice()).queue(sold_out).await?;
        Ok(())
    }

    #[laravel::test]
    async fn the_admins_hear_of_a_sold_out_product(
        _app: Application,
    ) -> laravel::Result<()> {
        let notifications = notification::fake();
        let admin = User::factory().create().await?;
        let staff = User::factory().staff().create().await?;
        let product = Product::factory().create().await?;

        tell_sold_out(&product).await?;

        notifications
            .assert_database_notification_sent::<Notification>(&admin, |sent| {
                sent.title.ends_with("sold out")
            })
            .assert_database_notification_not_sent::<Notification>(&staff);
        Ok(())
    }
    //#endregion notifications/database/13
}
