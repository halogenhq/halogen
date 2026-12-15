//! The samples of docs/rust/extending/custom-components.md.

pub mod bind_field_column {
    //#region extending/custom-components/5
    use halogen::custom::CustomField;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::components::{StockStepper, StockStepperProps};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                StockStepper::new(Product::stock, StockStepperProps { step: 10 })
                    .label("Stock")
                    .required()
                    .live_on_blur(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion extending/custom-components/5
}

pub mod register_asset_module {
    //#region extending/custom-components/7
    use halogen::{AssetModule, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .asset_module(
                AssetModule::new::<React>("/build/halogen-extensions/extensions.js")
                    .components([
                        "StockStepper",
                        "StockLevel",
                        "StockLevelEntry",
                        "StockSlider",
                        "ShelfTag",
                    ]),
            )
    }
    //#endregion extending/custom-components/7
}

pub mod add_column_2 {
    //#region extending/custom-components/9
    use halogen::custom::CustomColumn;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Alignment, Table, TextColumn};

    use crate::admin::components::{LEVELS, StockLevel};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable(),
                StockLevel::new(Product::stock, LEVELS)
                    .label("Stock")
                    .sortable()
                    .alignment(Alignment::End)
                    .description(Product::sku)
                    .tooltip_with(|product: &Product| {
                        Some(format!("{} units on the shelf", product.stock))
                    }),
            ))
        }
    }
    //#endregion extending/custom-components/9
}

pub mod add_entry {
    //#region extending/custom-components/10
    use halogen::custom::CustomEntry;
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::components::{LEVELS, StockLevelEntry};
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components((
                TextEntry::new(Product::name),
                StockLevelEntry::new(Product::stock, LEVELS).label("Stock"),
            ))
        }
    }
    //#endregion extending/custom-components/10
}

pub mod add_filter {
    //#region extending/custom-components/11
    use halogen::Input;
    use halogen::custom::CustomFilter;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Indicator, Table, TextColumn};
    use laravel::db::Builder;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    /// The stock a slider of two thumbs keeps, in units.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StockBounds {
        pub min: i32,
        pub max: i32,
    }

    /// What the slider receives besides the filter's props.
    #[derive(Serialize)]
    pub struct StockSliderProps {
        /// The slider's end, the most units a shelf holds.
        pub most: i32,
    }

    pub struct StockSlider;

    impl CustomFilter for StockSlider {
        const COMPONENT: &'static str = "StockSlider";
        type Props = StockSliderProps;
        type Value = StockBounds;
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters((StockSlider::new("stock", StockSliderProps { most: 100 })
                    .label("Stock")
                    .indicators_with(|bounds: &StockBounds| {
                        let label = format!("{} to {} units", bounds.min, bounds.max);
                        vec![Indicator::new(label).removable()]
                    }),))
        }

        /// "Stock": the products whose stock lies between the slider's thumbs.
        #[filter("stock")]
        fn stock(
            query: Builder<Product>,
            _user: &User,
            bounds: &StockBounds,
        ) -> Builder<Product> {
            query
                .filter(Product::stock.ge(bounds.min))
                .filter(Product::stock.le(bounds.max))
        }
    }
    //#endregion extending/custom-components/11
}

pub mod add_layout {
    //#region extending/custom-components/13
    use halogen::custom::CustomLayout;
    use halogen::form::{Form, Operation, TextInput};
    use halogen::table::{Table, TextColumn};
    use serde::Serialize;

    use crate::models::{Product, ProductPolicy};

    /// What the shelf tag receives besides its slots.
    #[derive(Serialize)]
    pub struct ShelfTagProps {
        /// The currency the tag prints its prices in.
        pub currency: &'static str,
    }

    /// A card shaped as the tag on the shop's shelves, around the product's prices.
    pub struct ShelfTag;

    impl CustomLayout for ShelfTag {
        const COMPONENT: &'static str = "ShelfTag";
        type Props = ShelfTagProps;
    }

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required(),
                ShelfTag::new(ShelfTagProps { currency: "USD" })
                    .column_span(1)
                    .hidden_on(Operation::View)
                    .schema((
                        TextInput::new(Product::price).required().prefix("$"),
                        TextInput::new(Product::sale_price).prefix("$"),
                    )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion extending/custom-components/13
}
