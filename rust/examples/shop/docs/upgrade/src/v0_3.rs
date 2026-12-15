//! The samples of docs/rust/upgrade/0-3.md.

pub mod models_need_no_columns_2 {
    //#region upgrade/0-3/3
    use laravel::model::{BelongsTo, model};
    use laravel::time::Timestamp;

    use crate::models::Store;

    #[model]
    pub struct Coupon {
        pub id: i64,
        pub store_id: i64,
        pub code: String,
        pub percent_off: i32,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub store: BelongsTo<Store>,
    }
    //#endregion upgrade/0-3/3
}

pub mod widget_derives_name_2 {
    //#region upgrade/0-3/6
    use halogen::widgets::{Context, StatsOverviewWidget, Widget};

    use crate::models::User;

    #[derive(Widget)]
    pub struct ShopOverview;

    impl Widget for ShopOverview {
        type User = User;
        type Filters = ();
        type Content = StatsOverviewWidget;
        async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
            Ok(StatsOverviewWidget::new([]))
        }
    }
    //#endregion upgrade/0-3/6
}

pub mod setters_named_they_take_2 {
    //#region upgrade/0-3/9
    use halogen::form::{Form, TextInput, Toggle};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy, User};

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            Toggle::new(Product::featured)
                .default_with(|user: &User| user.is_admin())
                .without_inline(),
            TextInput::new(Product::cost)
                .prefix("$")
                .visible_for(ProductPolicy::view_cost),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table
            .columns((TextColumn::new(Product::name)
                .searchable()
                .tooltip_with(|product: &Product| product.sku.clone()),))
            .without_split_search_terms()
    }
    //#endregion upgrade/0-3/9
}

pub mod replaced_write_named_record_2 {
    //#region upgrade/0-3/15
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::model::update;

    use crate::models::{Customer, CustomerPolicy, User};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<EditAction>()
                    .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
            )
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
        }
    }

    impl CustomerResource {
        async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
            let email = format!("erased-{}@shop.invalid", customer.id);
            update!(customer {
                name: "Erased customer".to_owned(),
                email,
                phone: None
            })
            .await
        }
    }
    //#endregion upgrade/0-3/15
}

pub mod page_titles_labels_take_2 {
    //#region upgrade/0-3/18
    use std::future::Future;

    use halogen::PanelPage;
    use halogen::custom::CustomPage;
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};

    use crate::models::{OrderPolicy, User};

    pub struct ScanToShipPage;
    impl PanelPage for ScanToShipPage {
        type User = User;
        const SLUG: &'static str = "scan-to-ship";

        fn title() -> Label {
            "Scan to ship".into()
        }
    }
    impl CustomPage for ScanToShipPage {
        type Props = ();
        type Query = ();
        const COMPONENT: &'static str = "ScanToShip";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(OrderPolicy::view_any, Some(user), ())
        }
        async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
            Ok(())
        }
    }
    //#endregion upgrade/0-3/18
}

pub mod plugins_configured_code_2 {
    //#region upgrade/0-3/21
    use halogen::{AnyPanel, Panel, Plugin};

    use crate::models::User;

    #[derive(Default)]
    pub struct StockAlerts;
    #[derive(Default)]
    pub struct StockAlertsConfig {
        pub threshold: i32,
    }
    impl Plugin<User> for StockAlerts {
        const ID: &'static str = "stock-alerts";
        const SCHEMA: u32 = 1;
        type Config = StockAlertsConfig;

        fn register(
            &self,
            panel: Panel<User>,
            _config: &StockAlertsConfig,
        ) -> Panel<User> {
            panel
        }

        async fn boot(
            &self,
            _panel: &AnyPanel<User>,
            config: &StockAlertsConfig,
        ) -> laravel::Result<()> {
            match config.threshold > 0 {
                true => Ok(()),
                false => Err(laravel::Error::msg(
                    "STOCK_ALERTS_THRESHOLD must be above 0",
                )),
            }
        }
    }
    //#endregion upgrade/0-3/21
}

pub mod custom_components_props_json_2 {
    //#region upgrade/0-3/28
    use halogen::custom::CustomField;
    use serde::Serialize;

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct StockStepperProps {
        pub step: i32,
    }

    pub struct StockStepper;

    impl CustomField for StockStepper {
        const COMPONENT: &'static str = "StockStepper";
        type Props = StockStepperProps;
        type Value = i32;
    }
    //#endregion upgrade/0-3/28
}

pub mod activity_log_records_where_2 {
    //#region upgrade/0-3/32
    use halogen::events::{FieldChange, Origin};
    use laravel::db::Json;
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    use crate::models::User;

    #[model(table = "activity_log")]
    #[derive(halogen::ActivityLogStore)]
    #[activity_log(user = User)]
    pub struct ActivityEntry {
        pub id: Ulid,
        pub user_id: Option<i64>,
        pub panel: String,
        pub resource: Option<String>,
        pub record_key: Option<String>,
        pub event: String,
        pub batch: Option<String>,
        pub tenant: Option<String>,
        pub origin: Option<Json<Origin>>,
        pub changes: Json<Vec<FieldChange>>,
        pub created_at: Timestamp,
    }
    //#endregion upgrade/0-3/32
}

pub mod names_become_ids_one {
    //#region upgrade/0-3/37
    use halogen::table::Row;
    use serde::Serialize;

    #[derive(Serialize)]
    pub struct CrawlError {
        pub url: String,
        pub status: u16,
    }

    impl Row for CrawlError {
        const NAME: &'static str = "CrawlError";
        const KEY: &'static str = "url";
    }
    //#endregion upgrade/0-3/37
}
