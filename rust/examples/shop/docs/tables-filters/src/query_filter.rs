//! The samples of docs/rust/tables/query-filter.md.

pub mod usage {
    //#region tables/query-filter/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Product, ProductPolicy, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters([QueryFilter::new("low_stock").label("Low stock").toggle()])
        }

        /// "Low stock": the products to reorder, below 10 units.
        #[filter("low_stock")]
        fn low_stock(
            query: Builder<Product>,
            _user: &User,
            _value: &FilterValue,
        ) -> Builder<Product> {
            query.filter(Product::stock.lt(10))
        }
    }
    //#endregion tables/query-filter/1
}

pub mod default {
    //#region tables/query-filter/4
    use halogen::form::{Form, TextInput};
    use halogen::table::{FilterValue, QueryFilter, Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((TextColumn::new(Order::number).searchable(),))
                .filters([QueryFilter::new("open").label("To ship").toggle().default()])
        }

        #[filter("open")]
        fn open(
            query: Builder<Order>,
            _user: &User,
            _value: &FilterValue,
        ) -> Builder<Order> {
            query.filter(
                Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]),
            )
        }
    }
    //#endregion tables/query-filter/4
}

pub mod schema {
    //#region tables/query-filter/5
    use halogen::Input;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Indicator, QueryFilter, Table, TextColumn};
    use laravel::db::Builder;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    /// The cheapest and the dearest price a customer asked about, in dollars.
    #[derive(Input, Serialize, Deserialize)]
    pub struct PriceRange {
        pub min: Option<Decimal>,
        pub max: Option<Decimal>,
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters([QueryFilter::new("price")
                    .label("Price")
                    .schema(|form: Form<PriceRange>| {
                        form.columns(2).components((
                            TextInput::new(PriceRange::min)
                                .label("From")
                                .prefix("$")
                                .min_value(0.0),
                            TextInput::new(PriceRange::max)
                                .label("To")
                                .prefix("$")
                                .min_value(0.0),
                        ))
                    })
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
                    })])
        }

        /// "Price": the products from `min` to `max` dollars, either bound left open.
        #[filter("price")]
        fn price(
            query: Builder<Product>,
            _user: &User,
            range: &PriceRange,
        ) -> Builder<Product> {
            let query = match range.min.clone() {
                Some(min) => query.filter(Product::price.ge(min)),
                None => query,
            };
            match range.max.clone() {
                Some(max) => query.filter(Product::price.le(max)),
                None => query,
            }
        }
    }
    //#endregion tables/query-filter/5
}
