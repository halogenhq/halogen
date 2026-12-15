// The samples of docs/rust/upgrade/0-3.md, which no target compiles.

//#region upgrade/0-3/2
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use app::models::Store;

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

halogen::columns!(Coupon);
//#endregion upgrade/0-3/2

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

//#region upgrade/0-3/5
use halogen::widgets::{Context, StatsOverviewWidget, Widget};

use crate::models::User;

pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;
    async fn content(_: &Context<'_, Self>) -> laravel::Result<StatsOverviewWidget> {
        Ok(StatsOverviewWidget::new([]))
    }
}
//#endregion upgrade/0-3/5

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

//#region upgrade/0-3/8
use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy, User};

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        Toggle::new(Product::featured)
            .default_with(|user: &User| user.is_admin())
            .inline(false),
        TextInput::new(Product::cost).prefix("$").visible_to(ProductPolicy::view_cost),
    ))
}

fn table(table: Table<Product>) -> Table<Product> {
    table
        .columns((TextColumn::new(Product::name)
            .searchable()
            .tooltip_using(|product: &Product| product.sku.clone()),))
        .split_search_terms(false)
}
//#endregion upgrade/0-3/8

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

//#region upgrade/0-3/11
use app::admin::resources::CustomerResource;
use halogen::Resource;

fn check_the_customer_import() {
    let customers = CustomerResource::new();
    let importer = customers.importer().expect("the customer import");
    assert_eq!(importer.names(), ["name", "email", "phone", "country"]);
}
//#endregion upgrade/0-3/11

//#region upgrade/0-3/12
use app::admin::resources::CustomerResource;
use halogen::ResourceImports;

#[test]
fn the_customer_import_maps_four_columns() {
    let customers = CustomerResource::new();
    let importer = customers.importer().expect("the customer import");
    assert_eq!(importer.names(), ["name", "email", "phone", "country"]);
}
//#endregion upgrade/0-3/12

//#region upgrade/0-3/14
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
impl CustomerResource {
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<DeleteAction>(DeleteAction::using(Self::erase)),
        )
    }

    async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer { name: "Erased customer".to_owned(), email, phone: None }).await
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}
//#endregion upgrade/0-3/14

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
impl CustomerResource {
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<DeleteAction>(DeleteAction::delete_with(Self::erase)),
        )
    }

    async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer {
            name: "Erased customer".to_owned(),
            email,
            phone: None
        })
        .await
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}
//#endregion upgrade/0-3/15

//#region upgrade/0-3/17
use std::future::Future;
use halogen::custom::CustomPage;
use laravel::auth::{Ability, Access};
use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;
impl CustomPage for ScanToShipPage {
    type User = User;
    type Props = ();
    type Query = ();
    const COMPONENT: &'static str = "ScanToShip";
    const SLUG: &'static str = "scan-to-ship";
    const TITLE: &'static str = "Scan to ship";
    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(OrderPolicy::view_any, Some(user), ())
    }
    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-3/17

//#region upgrade/0-3/18
use std::future::Future;

use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;
impl CustomPage for ScanToShipPage {
    type User = User;
    type Props = ();
    type Query = ();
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
    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-3/18

//#region upgrade/0-3/20
use halogen::{Panel, Plugin};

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

    fn register(&self, panel: Panel<User>, _config: &StockAlertsConfig) -> Panel<User> {
        panel
    }

    async fn boot(&self, _panel: &Panel<User>, config: &StockAlertsConfig) -> laravel::Result<()> {
        match config.threshold > 0 {
            true => Ok(()),
            false => Err(laravel::Error::msg("STOCK_ALERTS_THRESHOLD must be above 0")),
        }
    }
}
//#endregion upgrade/0-3/20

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

//#region upgrade/0-3/27
use halogen::custom::CustomField;
use serde::Serialize;

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/stock-stepper.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct StockStepperProps {
    pub step: i32,
}

pub struct StockStepper;

impl CustomField for StockStepper {
    const COMPONENT: &'static str = "StockStepper";
    type Props = StockStepperProps;
}
//#endregion upgrade/0-3/27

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

//#region upgrade/0-3/31
use halogen::events::FieldChange;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "activity_log")]
#[halogen::activity_log(user = User)]
pub struct ActivityEntry {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub resource: Option<String>,
    pub record_key: Option<String>,
    pub event: String,
    pub batch: Option<String>,
    pub tenant: Option<String>,
    pub changes: Json<Vec<FieldChange>>,
    pub created_at: Timestamp,
}
//#endregion upgrade/0-3/31

//#region upgrade/0-3/32
use halogen::events::{FieldChange, Origin};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

#[model(table = "activity_log")]
#[halogen::activity_log(user = User)]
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

//#region upgrade/0-3/33
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("activity_log", |table| {
            table.json("origin").nullable();
        })
        .await
}
//#endregion upgrade/0-3/33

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
