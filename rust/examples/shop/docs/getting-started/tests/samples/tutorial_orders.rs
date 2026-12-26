//! The samples of docs/tutorial/customers-and-orders.md.

mod seeded_sales_populate_workflow {
    use app::seeders::{catalog, sales, team};
    //#region getting-started/tutorial-orders/6
    use laravel::db::seeder;
    use laravel::time::{Timestamp, ToSpan};

    #[seeder(default, without_events)]
    pub async fn database() -> laravel::Result<()> {
        team().await?;
        catalog().await?;
        sales().await?;

        Ok(())
    }

    /// The moment that many minutes before the seed runs.
    fn ago(minutes: i64) -> Timestamp {
        (laravel::now() - minutes.minutes()).into()
    }
    //#endregion getting-started/tutorial-orders/6
}

mod total_follows_items {
    use app::admin::resources::{
        CategoryResource, CustomerResource, OrderItemResource, ProductResource,
        TagResource,
    };
    use app::models::{Order, OrderItem, OrderPolicy, Product, User};
    use app::policies::AdminPolicy;
    use getting_started::tutorial_orders::total_follows_items::ItemsRelationManager;
    use halogen::Panel;
    use halogen::action::DeleteAction;
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};
    use halogen::testing::prelude::*;
    use halogen_react::React;
    use laravel::numeric::Decimal;
    use laravel::testing::prelude::*;

    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required()])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<ItemsRelationManager>()
        }
    }

    fn create() -> Application {
        app::testing::create_with(
            Panel::new(AdminPolicy::view_panel)
                .renderer::<React>()
                .resource::<OrderResource>()
                .resource::<OrderItemResource>()
                .resource::<CustomerResource>()
                .resource::<ProductResource>()
                .resource::<CategoryResource>()
                .resource::<TagResource>(),
        )
    }

    #[laravel::test(app = create)]
    async fn the_total_is_the_sum_of_the_items(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let order = Order::factory().create().await?;
        let product = Product::factory().create().await?;
        let items = app
            .halogen()
            .relation_manager::<OrderResource, ItemsRelationManager>(&order.number);
        let line = |quantity: i32| {
            FormData::new()
                .set(OrderItem::product_id, product.id)
                .set(OrderItem::quantity, quantity)
                .set(OrderItem::unit_price, Decimal::from(20))
        };

        for quantity in [2, 1] {
            items
                .store(line(quantity))
                .acting_as(&staff)
                .await
                .assert_redirect();
        }
        assert_eq!(total(&order).await?, Decimal::from(60));

        let item = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .filter(OrderItem::quantity.eq(2))
            .first_or_fail()
            .await?;
        items
            .update(item.id, line(5))
            .acting_as(&staff)
            .await
            .assert_redirect();
        assert_eq!(total(&order).await?, Decimal::from(120));

        items
            .call_action::<DeleteAction>(item.id, ())
            .acting_as(&staff)
            .await
            .assert_redirect();
        assert_eq!(total(&order).await?, Decimal::from(20));
        Ok(())
    }

    async fn total(order: &Order) -> laravel::Result<Decimal> {
        Ok(Order::find_or_fail(order.id).await?.total)
    }
}
