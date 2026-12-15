//! The samples of docs/rust/resources/record-pages.md.

pub mod register_destinations {
    //#region resources/record-pages/1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{ActionResult, Icon, Input, SubNavigation};
    use laravel::auth::{Access, policy};
    use serde::{Deserialize, Serialize};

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
            table.columns((TextColumn::new(Product::name).searchable(),))
        }

        /// A product's pages: the product, its editing, and its stock, which the staff
        /// keep.
        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().page::<StockPage>()
        }
    }

    /// What the Stock page edits.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StockLevel {
        pub stock: i32,
    }

    /// The whole team counts stock, though only an admin changes the catalog.
    pub struct StockPolicy;

    #[policy]
    impl StockPolicy {
        pub fn restock(_user: &User, _product: &Product) -> bool {
            true
        }
    }

    #[halogen::page(
        resource = ProductResource,
        policy = StockPolicy::restock,
        title = "Stock",
        navigation_icon = Icon::Warehouse
    )]
    impl halogen::RecordPage for StockPage {
        fn components(form: Form<StockLevel>) -> Form<StockLevel> {
            form.components((TextInput::new(StockLevel::stock)
                .min_value(0)
                .suffix("units")
                .helper_text("Count the shelf, then save."),))
        }

        async fn mount(_user: &User, product: &Product) -> laravel::Result<StockLevel> {
            Ok(StockLevel {
                stock: product.stock,
            })
        }

        async fn authorize_submit(
            user: &User,
            product: &Product,
        ) -> laravel::Result<Access> {
            Ok(StockPolicy::restock(user, product).into())
        }

        async fn submit(
            _user: &User,
            product: &Product,
            level: StockLevel,
        ) -> laravel::Result<ActionResult> {
            product.clone().update().stock(level.stock).await?;
            Ok(ActionResult::success(format!(
                "{} restocked.",
                product.name
            )))
        }
    }
    //#endregion resources/record-pages/1
}

pub mod choose_related_records_check {
    //#region resources/record-pages/2
    use halogen::form::{FileUpload, Form, Select, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::ProductResource;
    use crate::models::{Category, Product, ProductPolicy, User};

    /// Where a product sits, and the manual that comes with it.
    #[derive(Input, Serialize, Deserialize)]
    pub struct Shelf {
        pub sku: String,
        pub category_id: i64,
        #[serde(default)]
        pub manual: Option<String>,
    }

    #[halogen::page(
        resource = ProductResource,
        policy = ProductPolicy::view,
        navigation_icon = Icon::Warehouse
    )]
    impl halogen::RecordPage for ShelfPage {
        fn components(form: Form<Shelf>) -> Form<Shelf> {
            form.components((
                TextInput::new(Shelf::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique_in(Product::sku),
                Select::relationship(Shelf::category_id, Category::name).required(),
                FileUpload::new(Shelf::manual)
                    .disk("public")
                    .directory("manuals")
                    .accepted_file_types(["application/pdf"]),
            ))
        }

        async fn mount(_user: &User, product: &Product) -> laravel::Result<Shelf> {
            Ok(Shelf {
                sku: product.sku.clone(),
                category_id: product.category_id,
                manual: product.manual.clone(),
            })
        }

        async fn submit(
            _user: &User,
            product: &Product,
            shelf: Shelf,
        ) -> laravel::Result<ActionResult> {
            product
                .clone()
                .update()
                .sku(shelf.sku)
                .category_id(shelf.category_id)
                .manual(shelf.manual)
                .await?;
            Ok(ActionResult::none())
        }
    }
    //#endregion resources/record-pages/2
}

pub mod show_manager_own_page {
    use halogen::form::DateTimePicker;
    //#region resources/record-pages/4
    use halogen::SubNavigation;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }

        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().relation::<OrdersRelationManager>()
        }
    }
    //#endregion resources/record-pages/4
    #[halogen::relation_manager(relationship = Customer::orders, record_title_attribute = Order::number)]
    impl halogen::RelationManagerHooks for OrdersRelationManager {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total).required(),
                TextInput::new(Order::shipping_country).required(),
                DateTimePicker::new(Order::placed_at).required(),
            ))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
}

pub mod position_shared_navigation {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    //#region resources/record-pages/5
    use halogen::{Panel, SubNavigationPosition};
    use halogen_react::React;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .sub_navigation_position(SubNavigationPosition::Top)
    }
    //#endregion resources/record-pages/5
}
