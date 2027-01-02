//! The samples of docs/panels/custom-pages.md.

pub mod write_settings_page {
    //#region panels/pages/1
    use halogen::form::{Form, Section, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use laravel::auth::Access;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    /// What the Settings page edits of the store's settings.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((
                Section::new("Store").aside().schema((
                    TextInput::new(StoreSettings::store_name)
                        .required()
                        .max_length(100),
                    TextInput::new(StoreSettings::support_email)
                        .email()
                        .required(),
                )),
                Section::new("Shipping").aside().schema([TextInput::new(
                    StoreSettings::free_shipping_threshold,
                )
                .label("Free shipping from")
                .prefix("$")
                .min_value(0.0)
                .helper_text("Leave it empty when shipping is never free.")]),
            ))
        }

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                free_shipping_threshold: setting.free_shipping_threshold,
            }))
        }

        /// The whole team reads the settings, and an admin changes them.
        async fn authorize_submit(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the store's settings.")
            })
        }

        async fn submit(
            _user: &User,
            settings: StoreSettings,
        ) -> laravel::Result<ActionResult> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .support_email(settings.support_email)
                .free_shipping_threshold(settings.free_shipping_threshold)
                .await?;
            Ok(ActionResult::none())
        }
    }
    //#endregion panels/pages/1
}

pub mod gateway_key_column {
    //#region panels/pages/gateway-key-column
    use laravel::crypt::Encrypted;
    use laravel::model::model;
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

    /// The store's settings: the one row that the Settings page edits.
    #[model]
    pub struct Setting {
        pub id: i64,
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
        /// The key that the store takes payments with, which the database stores encrypted.
        #[serde(skip)]
        pub payment_gateway_key: Option<Encrypted<String>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }
    //#endregion panels/pages/gateway-key-column

    use laravel::model::create;

    impl Setting {
        /// The store's settings, made with their defaults the first time they're read.
        pub async fn current() -> laravel::Result<Setting> {
            match Setting::query().order_by(Setting::id.asc()).first().await? {
                Some(setting) => Ok(setting),
                None => {
                    create!(Setting {
                        store_name: "Shop",
                        support_email: "support@example.com",
                    })
                    .await
                }
            }
        }
    }
}

pub mod read_save_through_store {
    use super::gateway_key_column::Setting;

    //#region panels/pages/settings-store
    use halogen::form::{Form, Secret, TextInput};
    use halogen::{Icon, Input, PageStore};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// What the Settings page edits of the store's settings.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub payment_gateway_key: Option<Secret>,
    }

    /// Where the Settings page reads the store's settings and saves them.
    pub struct SettingsStore;

    impl PageStore<User> for SettingsStore {
        type Data = StoreSettings;

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                payment_gateway_key: setting
                    .payment_gateway_key
                    .map(|key| Secret::new(key.into_inner())),
            }))
        }

        async fn version(_user: &User) -> laravel::Result<Option<String>> {
            let setting = Setting::query().lock_for_update().first().await?;
            Ok(setting.map(|setting| setting.updated_at.to_string()))
        }

        async fn save(_user: &User, settings: StoreSettings) -> laravel::Result<()> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .support_email(settings.support_email)
                .payment_gateway_key(
                    settings
                        .payment_gateway_key
                        .map(|key| key.expose().to_owned()),
                )
                .await?;
            Ok(())
        }
    }

    #[halogen::page(
        policy = AdminPolicy::view_panel,
        store = SettingsStore,
        navigation_icon = Icon::Settings
    )]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((
                TextInput::new(StoreSettings::store_name)
                    .required()
                    .max_length(100),
                TextInput::new(StoreSettings::support_email)
                    .email()
                    .required(),
                TextInput::new(StoreSettings::payment_gateway_key)
                    .label("Payment gateway key")
                    .helper_text("Leave it blank to keep the current key."),
            ))
        }

        /// The whole team reads the settings, and an admin changes them.
        async fn authorize_submit(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the store's settings.")
            })
        }
    }
    //#endregion panels/pages/settings-store
}

pub mod choose_related_records_check {
    //#region panels/pages/2
    use halogen::form::{Form, Select, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::str::Str;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, Product, ProductPolicy, User};

    /// A product that arrives at the warehouse.
    #[derive(Input, Serialize, Deserialize)]
    pub struct Arrival {
        pub name: String,
        pub sku: String,
        pub category_id: i64,
        pub price: Decimal,
    }

    #[halogen::page(policy = ProductPolicy::create, navigation_icon = Icon::PackagePlus)]
    impl halogen::Page for ReceiveStockPage {
        fn components(form: Form<Arrival>) -> Form<Arrival> {
            form.components((
                TextInput::new(Arrival::name).required().max_length(255),
                TextInput::new(Arrival::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique_in(Product::sku),
                Select::relationship(Arrival::category_id, Category::name).required(),
                TextInput::new(Arrival::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
            ))
        }

        async fn submit(_user: &User, arrival: Arrival) -> laravel::Result<ActionResult> {
            create!(Product {
                category_id: arrival.category_id,
                slug: arrival.name.slug(),
                name: arrival.name,
                sku: arrival.sku,
                price: arrival.price,
            })
            .await?;
            Ok(ActionResult::success("Product received."))
        }
    }
    //#endregion panels/pages/2
}

pub mod show_table_under_form {
    //#region panels/pages/4
    use halogen::form::Form;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    use halogen::{Icon, PageTable};

    use crate::admin::Department;
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, User};

    #[halogen::page(
        policy = ProductPolicy::view_any,
        navigation_icon = Icon::PackageMinus,
        navigation_group = Department::Catalog
    )]
    impl halogen::Page for LowStockPage {
        fn components(form: Form<()>) -> Form<()> {
            form
        }

        fn table() -> Option<PageTable<User>> {
            Some(PageTable::resource(
                TableWidget::<ProductResource>::new()
                    .columns((Product::name, Product::sku, Product::stock))
                    .scope(|query| query.filter(Product::stock.lt(10)))
                    .default_sort(Product::stock, SortDirection::Asc),
            ))
        }
    }
    //#endregion panels/pages/4
}

pub mod add_actions_widgets_header {
    //#region panels/pages/6
    use halogen::action::{PageAction, PageActions};
    use halogen::form::{Form, Section, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use laravel::cache;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components([Section::new("Store")
                .schema([TextInput::new(StoreSettings::store_name).required()])])
        }

        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<ClearCache>()
        }
    }

    /// Clears every value in the store's cache, so that the next requests read afresh.
    #[derive(Action)]
    pub struct ClearCache;

    impl PageAction<SettingsPage> for ClearCache {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Clear the cache")
                .icon(Icon::RefreshCw)
                .requires_confirmation()
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin clears the cache.")
            })
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            cache::flush().await?;
            Ok(ActionResult::success("The cache was cleared."))
        }
    }
    //#endregion panels/pages/6
}

pub mod check_settings_version {
    use halogen::form::{Form, TextInput};
    use halogen::{ActionResult, Input};
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
    }

    #[halogen::page(policy = AdminPolicy::view_panel)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components([TextInput::new(StoreSettings::store_name).required()])
        }

        //#region panels/pages/settings-version
        async fn version(_user: &User) -> laravel::Result<Option<String>> {
            let setting = Setting::query().lock_for_update().first().await?;
            Ok(setting.map(|setting| setting.updated_at.to_string()))
        }
        //#endregion panels/pages/settings-version

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let store_name = Setting::current().await?.store_name;
            Ok(Some(StoreSettings { store_name }))
        }

        async fn submit(
            _user: &User,
            settings: StoreSettings,
        ) -> laravel::Result<ActionResult> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .await?;
            Ok(ActionResult::none())
        }
    }
}

pub mod word_heading_button_user {
    use halogen::form::{Form, Section, TextInput};
    use halogen::{Icon, Input};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components([Section::new("Store")
                .schema([TextInput::new(StoreSettings::store_name).required()])])
        }

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                free_shipping_threshold: setting.free_shipping_threshold,
            }))
        }

        //#region panels/pages/7
        fn heading(_user: &User, settings: Option<&StoreSettings>) -> String {
            match settings {
                Some(settings) => format!("{} settings", settings.store_name),
                None => "Settings".to_owned(),
            }
        }

        fn subheading(user: &User, _settings: Option<&StoreSettings>) -> Option<String> {
            (!user.is_admin()).then(|| "Ask an admin to change these.".to_owned())
        }

        fn submit_label(
            _user: &User,
            _settings: Option<&StoreSettings>,
        ) -> Option<String> {
            Some("Save the settings".to_owned())
        }
        //#endregion panels/pages/7
    }
}

pub mod declare_page_handlers {
    //#region panels/pages/custom-pages-1
    use std::future::Future;

    use halogen::custom::{CustomPage, PageHandler, PageHandlers};
    use halogen::i18n::Label;
    use halogen::{Icon, PanelPage};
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

    impl PanelPage for ScanToShipPage {
        type User = User;
        const SLUG: &'static str = "scan-to-ship";
        const NAVIGATION_ICON: Option<Icon> = Some(Icon::ScanBarcode);

        fn title() -> Label {
            "Scan to ship".into()
        }

        fn navigation_group() -> Option<Label> {
            Some(Department::Sales.into())
        }
    }

    impl CustomPage for ScanToShipPage {
        type Props = ScanToShipProps;
        type Query = ();

        const COMPONENT: &'static str = "ScanToShip";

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
    //#endregion panels/pages/custom-pages-1
}

pub mod own_html {
    //#region panels/pages/own-html
    use laravel::auth::{Authenticate, Authenticated};
    use laravel::prelude::*;
    use laravel::view::Html;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn routes(route: &mut Router) {
        route.middleware(Authenticate).group(|route| {
            route.get("/packing-board", packing_board);
        });
    }

    /// Shows the board to everyone who may open the panel.
    async fn packing_board(
        Authenticated(user): Authenticated<User>,
    ) -> laravel::Result<Html> {
        user.authorize(AdminPolicy::view_panel, ()).await?;
        Ok(Html::raw(include_str!("../resources/packing-board.html")))
    }
    //#endregion panels/pages/own-html
}

pub mod validate_query_parameters {
    use std::future::Future;

    use halogen::PanelPage;
    use halogen::custom::{CustomPage, PageHandler};
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};
    use laravel::time::ToSpan;

    use super::declare_page_handlers::{ScanToShipProps, ShipScanned, ShippedOrder};
    use crate::admin::resources::OrderResource;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    pub struct ScanToShipPage;

    impl PanelPage for ScanToShipPage {
        type User = User;
        const SLUG: &'static str = "scan-to-ship";

        fn title() -> Label {
            "Scan to ship".into()
        }
    }

    //#region panels/pages/scan-query
    use laravel::http::Query;

    /// How far back the list of shipped orders goes, 12 hours unless the address says.
    #[laravel::query]
    pub struct ScanQuery {
        pub hours: Option<i64>,
    }
    //#endregion panels/pages/scan-query

    impl CustomPage for ScanToShipPage {
        type Props = ScanToShipProps;

        const COMPONENT: &'static str = "ScanToShip";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }

        //#region panels/pages/custom-pages-2
        type Query = Query<ScanQuery>;

        async fn props(
            user: &User,
            Query(query): Query<ScanQuery>,
        ) -> laravel::Result<ScanToShipProps> {
            let hours = query.hours.unwrap_or(12).clamp(1, 72);
            let orders = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Shipped))
                .filter(Order::shipped_at.ge(laravel::now() - hours.hours()))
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
        //#endregion panels/pages/custom-pages-2
    }
}

pub mod read_the_request {
    use std::future::Future;

    use halogen::PanelPage;
    use halogen::custom::CustomPage;
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};
    use serde::Serialize;

    use super::validate_query_parameters::ScanQuery;
    use crate::models::{OrderPolicy, User};

    //#region panels/pages/page-query
    use halogen::custom::PageQuery;
    use laravel::prelude::*;

    /// What a packing table lists: the orders to its own country, which the session holds.
    pub struct PackingTable {
        pub hours: i64,
        pub country: Option<String>,
    }

    impl PageQuery for PackingTable {
        async fn read(request: &Request) -> laravel::Result<Self> {
            let query = request.query::<ScanQuery>().await?;
            Ok(Self {
                hours: query.hours.unwrap_or(12).clamp(1, 72),
                country: request.session()?.get("packing_country"),
            })
        }
    }
    //#endregion panels/pages/page-query

    #[derive(Serialize)]
    pub struct PackingProps {
        pub hours: i64,
        pub country: Option<String>,
    }

    pub struct PackingPage;

    impl PanelPage for PackingPage {
        type User = User;
        const SLUG: &'static str = "packing";

        fn title() -> Label {
            "Packing".into()
        }
    }

    impl CustomPage for PackingPage {
        type Props = PackingProps;
        type Query = PackingTable;

        const COMPONENT: &'static str = "Packing";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }

        async fn props(_: &User, table: PackingTable) -> laravel::Result<PackingProps> {
            Ok(PackingProps {
                hours: table.hours,
                country: table.country,
            })
        }
    }
}

pub mod read_the_address {
    use std::future::Future;

    use laravel::auth::{Ability, Access};

    use crate::models::OrderPolicy;

    // The year that the shop opened in.
    const OPENED: i16 = 2021;

    //#region panels/custom-pages/value
    use halogen::PanelPage;
    use halogen::custom::{self, CustomPage};
    use halogen::i18n::Label;
    use serde::Serialize;

    use crate::admin::resources::OrderResource;
    use crate::models::{Order, User};

    /// What the `SalesYear` component receives as `props`.
    #[derive(Serialize)]
    pub struct SalesYearProps {
        pub year: i16,
        pub orders: i64,
    }

    /// The orders of the year in its address, as `/admin/sales/2026`.
    pub struct SalesYearPage;

    impl PanelPage for SalesYearPage {
        type User = User;
        const SLUG: &'static str = "sales/{year}";

        fn title() -> Label {
            "Sales of the year".into()
        }
    }

    impl CustomPage for SalesYearPage {
        type Props = SalesYearProps;
        type Query = ();

        const COMPONENT: &'static str = "SalesYear";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }

        async fn props(user: &User, _query: ()) -> laravel::Result<SalesYearProps> {
            let year = custom::param::<i16>("year")?;
            if !(OPENED..=laravel::now().year()).contains(&year) {
                return Err(laravel::abort(404));
            }
            let orders = OrderResource::scoped_query(user)?
                .filter(Order::placed_at.year().eq(year))
                .count()
                .await?;
            Ok(SalesYearProps { year, orders })
        }
    }
    //#endregion panels/custom-pages/value
}

pub mod link_to_the_address {
    use super::read_the_address::SalesYearPage;
    use crate::admin::dashboard::ShopDashboard;
    use crate::models::User;

    use halogen::action::{PageActions, PageUrlAction};
    use halogen::custom::CustomPage;

    pub struct Linked;

    impl Linked {
        //#region panels/custom-pages/value-link
        pub fn header_actions(
            actions: PageActions<ShopDashboard>,
        ) -> PageActions<ShopDashboard> {
            actions.add_url(PageUrlAction::new("This year's sales").url_with(
                |_user: &User| SalesYearPage::url_to([("year", laravel::now().year())]),
            ))
        }
        //#endregion panels/custom-pages/value-link
    }
}

pub mod load_custom_page {
    use super::declare_page_handlers::ScanToShipPage;
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{AssetModule, Panel};
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/pages/asset-module
            .custom_page::<ScanToShipPage>()
            .asset_module(
                AssetModule::new(React, "/build/halogen-extensions/extensions.js")
                    .pages(["ScanToShip"]),
            )
        //#endregion panels/pages/asset-module
    }
}

pub mod place_page {
    use halogen::form::{Form, TextInput};
    use halogen::{Icon, Input, Width};
    use serde::{Deserialize, Serialize};

    use crate::admin::Department;
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
    }

    //#region panels/pages/page-options
    #[halogen::page(
        policy = AdminPolicy::view_panel,
        slug = "store",
        title = "Store settings",
        max_content_width = Width::ThreeExtraLarge,
        navigation_label = "Store",
        navigation_icon = Icon::Store,
        navigation_group = Department::Catalog,
        navigation_sort = 9,
        without_activity_log
    )]
    //#endregion panels/pages/page-options
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components([TextInput::new(StoreSettings::store_name).required()])
        }
    }
}

pub mod add_page_widgets {
    use halogen::form::Form;
    use halogen::widgets::Widgets;

    use crate::admin::widgets::{OrdersByStatus, ShopOverview};
    use crate::models::User;
    use crate::policies::AdminPolicy;

    #[halogen::page(policy = AdminPolicy::view_panel)]
    impl halogen::Page for ReportPage {
        fn components(form: Form<()>) -> Form<()> {
            form
        }

        //#region panels/pages/widgets
        fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add::<ShopOverview>()
        }

        fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add::<OrdersByStatus>()
        }
        //#endregion panels/pages/widgets
    }
}

pub mod lead_elsewhere {
    use halogen::form::{Form, TextInput};
    use halogen::{ActionResult, Input, ResourcePage};
    use serde::{Deserialize, Serialize};

    use crate::admin::resources::ProductResource;
    use crate::models::{ProductPolicy, User};

    #[derive(Input, Serialize, Deserialize)]
    pub struct Arrival {
        pub name: String,
    }

    #[halogen::page(policy = ProductPolicy::create)]
    impl halogen::Page for ReceiveStockPage {
        fn components(form: Form<Arrival>) -> Form<Arrival> {
            form.components([TextInput::new(Arrival::name).required()])
        }

        //#region panels/pages/redirect
        async fn submit(
            _user: &User,
            _arrival: Arrival,
        ) -> laravel::Result<ActionResult> {
            // …
            Ok(ActionResult::success("Product received.")
                .redirect(ProductResource::url(ResourcePage::Index)?))
        }
        //#endregion panels/pages/redirect
    }
}
