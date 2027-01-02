//! The samples of docs/resources/record-pages.md.

pub mod register_destinations {
    use halogen::SubNavigation;
    use halogen::table::{Table, TextColumn};

    use crate::models::ProductPolicy;

    //#region resources/record-pages/1
    use halogen::form::{Form, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, User};

    #[derive(Input, Serialize, Deserialize)]
    pub struct StockLevel {
        pub stock: i32,
    }

    #[halogen::page(
        resource = ProductResource,
        policy = StockPolicy::restock,
        title = "Stock",
        navigation_icon = Icon::Warehouse
    )]
    impl halogen::RecordPage for StockPage {
        fn components(form: Form<StockLevel>) -> Form<StockLevel> {
            form.components([TextInput::new(StockLevel::stock)
                .min_value(0)
                .suffix("units")
                .helper_text("Count the shelf, then save.")])
        }

        async fn mount(_user: &User, product: &Product) -> laravel::Result<StockLevel> {
            Ok(StockLevel {
                stock: product.stock,
            })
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
        async fn authorize_submit(
            user: &User,
            product: &Product,
        ) -> laravel::Result<Access> {
            Ok(StockPolicy::restock(user, product).into())
        }
    }
    //#endregion resources/record-pages/1

    //#region resources/record-pages/policy
    use laravel::auth::policy;

    pub struct StockPolicy;

    #[policy]
    impl StockPolicy {
        /// The whole team counts stock, though only an admin changes the catalog.
        pub fn restock(_user: &User, _product: &Product) -> bool {
            true
        }
    }
    //#endregion resources/record-pages/policy

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required().max_length(255)])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name).searchable()])
        }

        //#region resources/record-pages/register
        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().page::<StockPage>()
        }
        //#endregion resources/record-pages/register
    }

    //#region resources/record-pages/url
    use halogen::RecordPage;

    pub fn stock_url(product: &Product) -> laravel::Result<String> {
        StockPage::url(product)
    }
    //#endregion resources/record-pages/url
}

pub mod name_page {
    use halogen::action::{Actions, EditAction, UrlAction};
    use halogen::form::{Form, TextInput};
    use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget, Widgets};
    use halogen::{Icon, Input, Width};
    use serde::{Deserialize, Serialize};

    use super::register_destinations::ProductResource;
    use crate::models::{OrderItem, Product, ProductPolicy, User};

    #[derive(Widget)]
    pub struct UnitsSold;

    impl Widget for UnitsSold {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;

        async fn content(
            context: &Context<'_, Self>,
        ) -> laravel::Result<StatsOverviewWidget> {
            let slug = context.record_key().unwrap_or_default().to_owned();
            let items = OrderItem::query().where_has(OrderItem::product, |product| {
                product.filter(Product::slug.eq(slug))
            });
            Ok(StatsOverviewWidget::new([Stat::of(items)
                .label("Units sold")
                .sum(OrderItem::quantity)
                .await?]))
        }
    }

    #[derive(Input, Serialize, Deserialize)]
    pub struct SearchText {
        pub keywords: Option<String>,
    }

    //#region resources/record-pages/names
    #[halogen::page(
        resource = ProductResource,
        policy = ProductPolicy::view,
        title = "Search engines",
        slug = "seo",
        navigation_label = "SEO",
        navigation_icon = Icon::Search,
        max_content_width = Width::ThreeExtraLarge
    )]
    //#endregion resources/record-pages/names
    impl halogen::RecordPage for SearchPage {
        fn components(form: Form<SearchText>) -> Form<SearchText> {
            form.components([TextInput::new(SearchText::keywords)])
        }

        async fn mount(_user: &User, product: &Product) -> laravel::Result<SearchText> {
            Ok(SearchText {
                keywords: product.keywords.clone(),
            })
        }

        //#region resources/record-pages/heading
        fn heading(_user: &User, product: &Product, _data: &SearchText) -> String {
            format!("{} on search engines", product.name)
        }
        //#endregion resources/record-pages/heading

        //#region resources/record-pages/header
        fn header_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
            actions.add::<EditAction>().add_url(
                UrlAction::new("Open in the store")
                    .url_with(|product: &Product| {
                        format!("https://shop.example.com/products/{}", product.slug)
                    })
                    .open_url_in_new_tab(),
            )
        }

        fn subheading(
            _user: &User,
            _product: &Product,
            _data: &SearchText,
        ) -> Option<String> {
            Some("What people read about the product before they open it.".to_owned())
        }

        fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add::<UnitsSold>()
        }
        //#endregion resources/record-pages/header
    }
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
                Select::relationship(Shelf::category_id, Category::name)
                    .label("Category")
                    .required(),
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
    use halogen::SubNavigation;
    use halogen::form::{DateTimePicker, Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy, Order};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required().max_length(255)])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name).searchable()])
        }

        //#region resources/record-pages/4
        fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
            pages.view().edit().relation::<OrdersRelationManager>()
        }
        //#endregion resources/record-pages/4
    }

    //#region resources/record-pages/relation-url
    pub fn orders_url(customer: &Customer) -> laravel::Result<String> {
        CustomerResource::relation_url::<OrdersRelationManager>(&customer.id)
    }
    //#endregion resources/record-pages/relation-url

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
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod position_shared_navigation {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Panel, SubNavigationPosition};
    use halogen_react::React;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/record-pages/5
            .sub_navigation_position(SubNavigationPosition::Top)
        //#endregion resources/record-pages/5
    }
}
