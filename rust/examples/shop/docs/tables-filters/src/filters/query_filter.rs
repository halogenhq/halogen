//! The samples of docs/tables/filters.md.

pub mod usage {
    use crate::models::*;
    use halogen::table::{QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/query-filter-1
            QueryFilter::new("low_stock").label("Low stock").query_with(
                |query: Builder<Product>, _user: &User| {
                    query.filter(Product::stock.lt(10))
                },
            ),
            //#endregion tables/filters/query-filter-1
        ))
    }
}

pub mod toggle {
    use crate::models::*;
    use halogen::table::{QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            //#region tables/filters/query-filter-toggle
            QueryFilter::new("low_stock")
                .label("Low stock")
                .toggle()
                .query_with(|query: Builder<Product>, _user: &User| {
                    query.filter(Product::stock.lt(10))
                }),
            //#endregion tables/filters/query-filter-toggle
        ))
    }
}

pub mod default {
    use crate::models::*;
    use halogen::table::{QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/query-filter-4
            QueryFilter::new("open")
                .label("To ship")
                .default()
                .query_with(|query: Builder<Order>, _user: &User| {
                    query.filter(
                        Order::status
                            .is_in([OrderStatus::Pending, OrderStatus::Processing]),
                    )
                }),
            //#endregion tables/filters/query-filter-4
        ))
    }
}

pub mod schema {
    use halogen::Input;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Indicator, QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, User};

    //#region tables/filters/price-range
    #[derive(Input, Serialize, Deserialize)]
    pub struct PriceRange {
        pub min: Option<Decimal>,
        pub max: Option<Decimal>,
    }
    //#endregion tables/filters/price-range

    pub fn price() -> QueryFilter<Product, PriceRange> {
        //#region tables/filters/query-filter-5
        QueryFilter::new("price")
            .label("Price")
            .schema(|form: Form<PriceRange>| {
                form.columns(2).components((
                    TextInput::new(PriceRange::min).label("From").prefix("$"),
                    TextInput::new(PriceRange::max).label("To").prefix("$"),
                ))
            })
            .query_with(
                |query: Builder<Product>, _user: &User, range: &PriceRange| {
                    query
                        .when_some(range.min.clone(), |query, min| {
                            query.filter(Product::price.ge(min))
                        })
                        .when_some(range.max.clone(), |query, max| {
                            query.filter(Product::price.le(max))
                        })
                },
            )
        //#endregion tables/filters/query-filter-5
    }

    pub fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name),))
            .filters((price(),))
    }

    pub fn chips(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            price()
                //#region tables/filters/indicators
                .indicators_with(|range: &PriceRange| {
                    let mut chips = Vec::new();
                    if let Some(min) = &range.min {
                        chips.push(
                            Indicator::new(format!("From ${min}"))
                                .removing(PriceRange::min),
                        );
                    }
                    if let Some(max) = &range.max {
                        chips.push(
                            Indicator::new(format!("Up to ${max}"))
                                .removing(PriceRange::max),
                        );
                    }
                    chips
                }),
            //#endregion tables/filters/indicators
        ))
    }

    pub fn whole_filter(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),)).filters((
            price()
                //#region tables/filters/indicator-removable
                .indicators_with(|_range: &PriceRange| {
                    vec![Indicator::new("In the price range").removable()]
                }),
            //#endregion tables/filters/indicator-removable
        ))
    }
}

pub mod related {
    use halogen::Input;
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Customer, Order, User};

    //#region tables/filters/customer-orders
    #[derive(Input, Serialize, Deserialize)]
    pub struct CustomerOrders {
        pub customer_id: Option<i64>,
        pub min_total: Option<Decimal>,
    }
    //#endregion tables/filters/customer-orders

    pub fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),)).filters((
            //#region tables/filters/form-relationship
            QueryFilter::new("orders_of")
                .label("Orders of a customer")
                .schema(|form: Form<CustomerOrders>| {
                    form.columns(2).components((
                        Select::relationship(CustomerOrders::customer_id, Customer::name)
                            .label("Customer"),
                        TextInput::new(CustomerOrders::min_total)
                            .label("Total from")
                            .prefix("$"),
                    ))
                })
                .query_with(
                    |query: Builder<Order>, _user: &User, orders: &CustomerOrders| {
                        query
                            .when_some(orders.customer_id, |query, customer| {
                                query.filter(Order::customer_id.eq(customer))
                            })
                            .when_some(orders.min_total.clone(), |query, total| {
                                query.filter(Order::total.ge(total))
                            })
                    },
                ),
            //#endregion tables/filters/form-relationship
        ))
    }
}
