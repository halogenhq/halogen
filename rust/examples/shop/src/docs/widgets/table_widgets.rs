//! The samples of docs/rust/widgets/table-widgets.md.

pub mod usage {
    //#region widgets/table-widgets/1
    use halogen::table::{SortDirection, TAB};
    use halogen::widgets::{Context, TableWidget, Widget};

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

    /// The paid orders that wait to be packed, oldest first, with the list's row actions.
    #[derive(Widget)]
    pub struct OrdersToPack;

    impl Widget for OrdersToPack {
        type User = User;
        type Filters = ();
        type Content = TableWidget<OrderResource>;

        const HEADING: Option<&'static str> = Some("To pack");

        async fn content(
            _context: &Context<'_, Self>,
        ) -> laravel::Result<TableWidget<OrderResource>> {
            Ok(TableWidget::new()
                .filter(TAB, "processing")
                .default_sort(Order::placed_at, SortDirection::Asc)
                .record_actions())
        }
    }
    //#endregion widgets/table-widgets/1
}

pub mod columns {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/2
        TableWidget::<OrderResource>::new().columns((
            Order::number,
            Order::total,
            Order::placed_at,
        ))
        //#endregion widgets/table-widgets/2
    }
}

pub mod query_narrowing {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::widgets::TableWidget;
    use laravel::numeric::Decimal;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/3
        // The large orders, which the team checks before they ship.
        TableWidget::<OrderResource>::new()
            .query_with(|orders| orders.filter(Order::total.ge(Decimal::from(500))))
        //#endregion widgets/table-widgets/3
    }
}

pub mod filter_defaults {
    use crate::admin::resources::OrderResource;
    use halogen::table::TAB;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/4
        TableWidget::<OrderResource>::new().filter(TAB, "pending")
        //#endregion widgets/table-widgets/4
    }
}

pub mod sort_defaults {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/5
        TableWidget::<OrderResource>::new()
            .default_sort(Order::total, SortDirection::Desc)
        //#endregion widgets/table-widgets/5
    }
}

pub mod page_size {
    use crate::admin::resources::OrderResource;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/6
        TableWidget::<OrderResource>::new().per_page(10)
        //#endregion widgets/table-widgets/6
    }
}

pub mod record_limits {
    use crate::admin::resources::OrderResource;
    use crate::models::Order;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    fn table() -> TableWidget<OrderResource> {
        //#region widgets/table-widgets/7
        TableWidget::<OrderResource>::new()
            .default_sort(Order::placed_at, SortDirection::Desc)
            .limit(5)
        //#endregion widgets/table-widgets/7
    }
}
