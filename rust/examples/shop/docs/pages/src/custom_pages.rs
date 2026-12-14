//! The samples of docs/rust/pages/custom-pages.md.

pub mod declare_page_handlers {
    //#region pages/custom-pages/1
    use std::future::Future;

    use halogen::custom::{BoxFuture, CustomPage, PageHandler, PageHandlers};
    use halogen::i18n::Label;
    use halogen::{HasLabel, Icon};
    use laravel::auth::{Ability, Access};
    use laravel::time::ToSpan;
    use serde::Serialize;

    use crate::admin::Department;
    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// What the `ScanToShip` component receives as `props`.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ScanToShipProps {
        /// The orders shipped in the last 12 hours, the latest first.
        pub shipped: Vec<ShippedOrder>,
        /// Where the component posts each number that the scanner reads.
        pub ship_url: String,
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct ShippedOrder {
        pub number: String,
        pub shipping_country: String,
    }

    pub struct ScanToShipPage;

    impl CustomPage for ScanToShipPage {
        type User = User;
        type Props = ScanToShipProps;
        type Query = ();

        const COMPONENT: &'static str = "ScanToShip";
        const SLUG: &'static str = "scan-to-ship";
        const NAVIGATION_ICON: Option<Icon> = Some(Icon::ScanBarcode);
        const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
            Some(&Department::Sales);

        fn title() -> Label {
            "Scan to ship".into()
        }

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }

        async fn props(user: &User, _query: ()) -> laravel::Result<ScanToShipProps> {
            let orders = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Shipped))
                .filter(Order::shipped_at.ge(laravel::now() - 12.hours()))
                .order_by(Order::shipped_at.desc())
                .get()
                .await?;
            Ok(ScanToShipProps {
                shipped: orders
                    .into_iter()
                    .map(|order| ShippedOrder {
                        number: order.number,
                        shipping_country: order.shipping_country,
                    })
                    .collect(),
                ship_url: ShipScanned::url()?,
            })
        }

        fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
            handlers.add::<ShipScanned>()
        }

        fn transaction<'a, T: Send + 'a>(
            enabled: bool,
            write: BoxFuture<'a, T>,
        ) -> BoxFuture<'a, T> {
            match enabled {
                true => Box::pin(laravel::db::transaction(async move |_| write.await)),
                false => write,
            }
        }
    }

    /// The order number that the scanner reads off a packing slip.
    #[laravel::input]
    #[validate(authenticated)]
    pub struct ScanInput {
        #[validate(required)]
        pub number: String,
    }

    /// What the station tells the packer once the order shipped.
    #[derive(Serialize)]
    pub struct Shipped {
        pub message: String,
    }

    /// Ships the order whose number the scanner read.
    pub struct ShipScanned;

    impl PageHandler<ScanToShipPage> for ShipScanned {
        const NAME: &'static str = "ship";
        type Input = ScanInput;
        type Output = Shipped;

        async fn handle(user: &User, input: ScanInput) -> laravel::Result<Shipped> {
            let missing =
                || laravel::abort_with(404, format!("No order #{}.", input.number));
            let mut order = OrderResource::scoped_query(user)?
                .filter(Order::number.eq(input.number.as_str()))
                .first()
                .await?
                .ok_or_else(missing)?;
            OrderPolicy::ship(user, &order).authorize()?;
            order
                .update()
                .status(OrderStatus::Shipped)
                .shipped_at(laravel::now())
                .await?;
            Ok(Shipped {
                message: format!("Order #{} shipped.", order.number),
            })
        }
    }
    //#endregion pages/custom-pages/1
}

pub mod validate_query_parameters {
    //#region pages/custom-pages/2
    use std::future::Future;

    use halogen::custom::CustomPage;
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};
    use laravel::http::Query;
    use laravel::time::ToSpan;
    use serde::Serialize;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[derive(Serialize)]
    pub struct ScanToShipProps {
        pub shipped: Vec<String>,
    }

    /// How far back the list of shipped orders goes, 12 hours unless the URL says.
    #[laravel::query]
    pub struct ScanQuery {
        pub hours: Option<i64>,
    }

    pub struct ScanToShipPage;

    impl CustomPage for ScanToShipPage {
        type User = User;
        type Props = ScanToShipProps;
        type Query = Query<ScanQuery>;

        const COMPONENT: &'static str = "ScanToShip";
        const SLUG: &'static str = "scan-to-ship";

        fn title() -> Label {
            "Scan to ship".into()
        }

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }

        async fn props(
            user: &User,
            Query(query): Query<ScanQuery>,
        ) -> laravel::Result<ScanToShipProps> {
            let hours = query.hours.unwrap_or(12).clamp(1, 72);
            let orders = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Shipped))
                .filter(Order::shipped_at.ge(laravel::now() - hours.hours()))
                .get()
                .await?;
            // …
            Ok(ScanToShipProps {
                shipped: orders.into_iter().map(|order| order.number).collect(),
            })
        }
    }
    //#endregion pages/custom-pages/2
}
