//! The samples of docs/rust/resources/widgets.md.

pub mod register_list_summary {
    //#region resources/widgets/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::{
        Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets,
    };
    use halogen::{Color, Icon};

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    /// The active products, and how many of them are low on stock or sold out.
    #[derive(Widget)]
    pub struct StockLevels;

    impl Widget for StockLevels {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let active = || {
                context
                    .scope::<Product>(Product::query())
                    .filter(Product::status.eq(ProductStatus::Active))
            };
            Ok(StatsOverviewWidget::new([
                Stat::count::<Product>()
                    .query(active())
                    .label("Active products")
                    .await?,
                Stat::count::<Product>()
                    .query(active().filter(Product::stock.between(1, 9)))
                    .label("Low on stock")
                    .await?
                    .description("Below 10 units")
                    .icon(Icon::TriangleExclamationPoint)
                    .color(Color::Warning),
                Stat::count::<Product>()
                    .query(active().filter(Product::stock.le(0)))
                    .label("Sold out")
                    .await?
                    .color(Color::Danger),
            ]))
        }
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<StockLevels>(|widget| widget.on(WidgetPage::Index))
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).sortable().searchable(),))
        }
    }
    //#endregion resources/widgets/1
}

pub mod compute_record_specific_figures {
    //#region resources/widgets/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::{
        Context, Stat, StatsOverviewWidget, Widget, WidgetPage, Widgets,
    };

    use crate::models::{Customer, CustomerPolicy, Order, OrderStatus, User};

    /// The orders a customer placed and what they spent, cancelled orders left out.
    #[derive(Widget)]
    pub struct CustomerOrders;

    impl Widget for CustomerOrders {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let key = context.record_key().and_then(|key| key.parse::<i64>().ok());
            let Some(customer) = key else {
                return Ok(StatsOverviewWidget::new([]));
            };
            let paid = || {
                context
                    .scope::<Order>(Order::query())
                    .filter(Order::customer_id.eq(customer))
                    .filter(Order::status.ne(OrderStatus::Cancelled))
            };
            Ok(StatsOverviewWidget::new([
                Stat::count::<Order>().query(paid()).label("Orders").await?,
                Stat::sum(Order::total)
                    .query(paid())
                    .label("Spent")
                    .await?
                    .money("USD"),
            ]))
        }
    }

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<CustomerOrders>(|widget| {
                widget.on(WidgetPage::Edit).on(WidgetPage::View)
            })
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }
    //#endregion resources/widgets/2
}

pub mod set_audience_refreshes {
    use crate::models::{ProductPolicy, User};
    use halogen::widgets::{Context, StatsOverviewWidget, Widget, WidgetPage, Widgets};
    use std::time::Duration;
    #[derive(Widget)]
    pub struct StockLevels;
    impl Widget for StockLevels {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
    }
    //#region resources/widgets/3
    fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets.add_with::<StockLevels>(|widget| {
            widget
                .on(WidgetPage::Index)
                .visible_for(ProductPolicy::create)
                .poll(Duration::from_secs(60))
        })
    }
    //#endregion resources/widgets/3
}
