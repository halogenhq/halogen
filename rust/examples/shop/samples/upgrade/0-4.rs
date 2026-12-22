// The samples of docs/prologue/upgrade/0-4.md, which no target compiles.

//#region upgrade/0-4/lowercase-ulids
use laravel::db::{AssertSqlSafe, Driver, Transaction};

const ULIDS: [(&str, &str); 15] = [
    ("notifications", "id"),
    ("saved_views", "id"),
    ("activity_log", "id"),
    ("halogen_discussion_messages", "id"),
    ("halogen_discussion_messages", "parent_id"),
    ("halogen_collaboration_drafts", "id"),
    ("halogen_access_tokens", "id"),
    ("halogen_oauth_clients", "id"),
    ("halogen_oauth_consents", "id"),
    ("halogen_oauth_consents", "oauth_client_id"),
    ("halogen_oauth_authorization_codes", "id"),
    ("halogen_oauth_authorization_codes", "oauth_client_id"),
    ("halogen_oauth_tokens", "id"),
    ("halogen_oauth_tokens", "oauth_client_id"),
    ("halogen_oauth_identities", "id"),
];

const REFERENCES_A_CLIENT: [&str; 3] = [
    "halogen_oauth_consents",
    "halogen_oauth_authorization_codes",
    "halogen_oauth_tokens",
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // MySQL and MariaDB compare these columns without their case.
    if !matches!(tx.driver(), Driver::Postgres | Driver::Sqlite) {
        return Ok(());
    }
    let has_clients = tx.schema().has_table("halogen_oauth_clients").await?;
    if has_clients {
        for table in REFERENCES_A_CLIENT {
            tx.schema()
                .alter(table, |table| table.drop_foreign(["oauth_client_id"]))
                .await?;
        }
    }
    for (table, column) in ULIDS {
        // Your panel may lack a feature, and so its table.
        if tx.schema().has_table(table).await? {
            let sql = format!("UPDATE {table} SET {column} = lower({column})");
            tx.query(AssertSqlSafe(sql)).update().await?;
        }
    }
    if has_clients {
        for table in REFERENCES_A_CLIENT {
            tx.schema()
                .alter(table, |table| {
                    table
                        .foreign(["oauth_client_id"])
                        .references("halogen_oauth_clients", ["id"])
                        .cascade_on_delete();
                })
                .await?;
        }
    }
    Ok(())
}
//#endregion upgrade/0-4/lowercase-ulids

//#region upgrade/0-4/hooks-before
use halogen::form::{Form, FormData, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    pub fn query(query: Builder<Product>, user: &User) -> Builder<Product> {
        query.when(!user.is_admin(), |query| {
            query.filter(Product::status.ne(ProductStatus::Archived))
        })
    }

    fn mutate_before_save(
        data: &mut FormData<Product>,
        _product: &Product,
        _user: &User,
    ) -> laravel::Result<()> {
        if data.get(Product::status) == Some(ProductStatus::Archived) {
            data.insert(Product::featured, false);
        }
        Ok(())
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Select::new(Product::status).enum_options(),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
//#endregion upgrade/0-4/hooks-before

//#region upgrade/0-4/hooks-after
use halogen::form::{Form, FormData, Select, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use laravel::db::Builder;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn query(
        query: Builder<Product>,
        user: Option<&User>,
        _: &(),
    ) -> Builder<Product> {
        let Some(user) = user else {
            return halogen::reaches_nothing(query);
        };
        query.when(!user.is_admin(), |query| {
            query.filter(Product::status.ne(ProductStatus::Archived))
        })
    }

    async fn mutate_before_save(
        data: &mut FormData<Product>,
        _product: &Product,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        if data.get(Product::status) == Some(ProductStatus::Archived) {
            data.insert(Product::featured, false);
        }
        Ok(())
    }

    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            Select::new(Product::status).enum_options(),
            Toggle::new(Product::featured),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
//#endregion upgrade/0-4/hooks-after

//#region upgrade/0-4/view-policy-after
use laravel::auth::policy;

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(user: &User, order: &Order) -> bool {
        user.is_admin() || order.status.is_open()
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(user: &User, order: &Order) -> bool {
        user.is_admin() || order.status.is_open()
    }

    pub fn delete(user: &User, _order: &Order) -> bool {
        user.is_admin()
    }
}
//#endregion upgrade/0-4/view-policy-after

//#region upgrade/0-4/schema-page-before
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct StoreName {
    pub store_name: String,
}

#[halogen::page(policy = AdminPolicy::view_panel)]
impl StoreNamePage {
    fn components(form: Form<StoreName>) -> Form<StoreName> {
        form.components((TextInput::new(StoreName::store_name).required(),))
    }

    async fn mount(_user: &User) -> laravel::Result<StoreName> {
        let setting = Setting::current().await?;
        Ok(StoreName {
            store_name: setting.store_name,
        })
    }

    fn authorize_submit(user: &User) -> Access {
        user.is_admin().into()
    }

    async fn submit(_user: &User, input: StoreName) -> laravel::Result<ActionResult> {
        Setting::current()
            .await?
            .update()
            .store_name(input.store_name)
            .await?;
        Ok(ActionResult::none())
    }
}
//#endregion upgrade/0-4/schema-page-before

//#region upgrade/0-4/schema-page-after
use halogen::form::{Form, TextInput};
use halogen::{ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct StoreName {
    pub store_name: String,
}

#[halogen::page(policy = AdminPolicy::view_panel)]
impl halogen::Page for StoreNamePage {
    fn components(form: Form<StoreName>) -> Form<StoreName> {
        form.components((TextInput::new(StoreName::store_name).required(),))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<StoreName>> {
        let setting = Setting::current().await?;
        Ok(Some(StoreName {
            store_name: setting.store_name,
        }))
    }

    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(user.is_admin().into())
    }

    async fn submit(_user: &User, input: StoreName) -> laravel::Result<ActionResult> {
        Setting::current()
            .await?
            .update()
            .store_name(input.store_name)
            .await?;
        Ok(ActionResult::none())
    }
}
//#endregion upgrade/0-4/schema-page-after

//#region upgrade/0-4/custom-page-before
use std::future::Future;

use halogen::HasLabel;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::admin::Department;
use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;

impl CustomPage for ScanToShipPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "ScanToShip";
    const SLUG: &'static str = "scan-to-ship";
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
        Some(&Department::Sales);

    fn title() -> Label {
        "Scan to ship".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(OrderPolicy::view_any, Some(user), ())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-4/custom-page-before

//#region upgrade/0-4/custom-page-after
use std::future::Future;

use halogen::PanelPage;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::admin::Department;
use crate::models::{OrderPolicy, User};

pub struct ScanToShipPage;

impl PanelPage for ScanToShipPage {
    type User = User;
    const SLUG: &'static str = "scan-to-ship";

    fn title() -> Label {
        "Scan to ship".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(Department::Sales.into())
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
//#endregion upgrade/0-4/custom-page-after

//#region upgrade/0-4/cluster-before
use halogen::Icon;

#[halogen::cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
//#endregion upgrade/0-4/cluster-before

//#region upgrade/0-4/cluster-after
use halogen::Icon;

#[derive(halogen::Cluster)]
#[cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
//#endregion upgrade/0-4/cluster-after

//#region upgrade/0-4/query-closures-before
use halogen::form::{Form, TextInput};
use halogen::table::{
    FilterValue, QueryFilter, Sort, SortDirection, Tab, Table, TextColumn,
};
use laravel::db::{Builder, Direction, expr};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters([QueryFilter::new("to_ship").toggle()])
            .tabs([Tab::new("all"), Tab::new("late").query("late")])
            .search_by("order_number")
            .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)])
    }

    #[filter("to_ship")]
    fn to_ship(
        query: Builder<Order>,
        _user: &User,
        _value: &FilterValue,
    ) -> Builder<Order> {
        query.filter(Order::shipped_at.is_null())
    }

    #[tab("late")]
    fn late(query: Builder<Order>, _user: &User) -> Builder<Order> {
        query.filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
    }

    #[search("order_number")]
    fn order_number(query: Builder<Order>, _user: &User, search: &str) -> Builder<Order> {
        query.filter(Order::number.eq(search))
    }

    #[sort("waiting_first")]
    fn waiting_first(query: Builder<Order>, direction: Direction) -> Builder<Order> {
        query.order_by(expr(Order::shipped_at.is_null()).order(direction))
    }
}
//#endregion upgrade/0-4/query-closures-before

//#region upgrade/0-4/query-closures-after
use halogen::form::{Form, TextInput};
use halogen::table::{QueryFilter, Sort, SortDirection, Tab, Table, TextColumn};
use laravel::db::{Builder, Direction, expr};
use laravel::time::{Timestamp, ToSpan};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table
            .columns((TextColumn::new(Order::number),))
            .filters([QueryFilter::new("to_ship").toggle().query_with(
                |query: Builder<Order>, _user: &User| {
                    query.filter(Order::shipped_at.is_null())
                },
            )])
            .tabs([
                Tab::new("all"),
                Tab::new("late").query_with(|query: Builder<Order>, _user: &User| {
                    query.filter(Order::placed_at.lt(Timestamp::now() - 3.days()))
                }),
            ])
            .search_with(|query: Builder<Order>, _user: &User, search: &str| {
                query.filter(Order::number.eq(search))
            })
            .default_sort_by([Sort::named("waiting_first", SortDirection::Desc)
                .query_with(|query: Builder<Order>, direction: Direction| {
                    query.order_by(expr(Order::shipped_at.is_null()).order(direction))
                })])
    }
}
//#endregion upgrade/0-4/query-closures-after

//#region upgrade/0-4/stores-before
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
//#endregion upgrade/0-4/stores-before

//#region upgrade/0-4/stores-after
use halogen::events::{FieldChange, Origin};
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

#[model(table = "activity_log")]
#[derive(halogen::ActivityLogStore)]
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
//#endregion upgrade/0-4/stores-after

//#region upgrade/0-4/aggregates-before
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        let revenue = Trend::sum(paid(), Order::placed_at, Order::total)
            .per(Interval::Day)
            .last(30)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::sum(Order::total)
                .query(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .await?
                .money("USD")
                .chart(revenue.iter().map(|day| day.aggregate)),
            Stat::count::<Order>().query(paid()).label("Orders").await?,
        ]))
    }
}
//#endregion upgrade/0-4/aggregates-before

//#region upgrade/0-4/aggregates-after
use halogen::widgets::{Context, Interval, Stat, StatsOverviewWidget, Trend, Widget};

use crate::models::{Order, OrderStatus, User};

#[derive(Widget)]
pub struct ShopOverview;

impl Widget for ShopOverview {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let paid = || {
            context
                .scope::<Order>(Order::query())
                .filter(Order::status.ne(OrderStatus::Cancelled))
        };
        let revenue = Trend::of(paid(), Order::placed_at)
            .per(Interval::Day)
            .last(30)
            .sum(Order::total)
            .await?;

        Ok(StatsOverviewWidget::new([
            Stat::of(paid())
                .label("Revenue")
                .compare_previous(Order::placed_at, 30)
                .sum(Order::total)
                .await?
                .money("USD")
                .chart(revenue.iter().map(|day| day.aggregate)),
            Stat::of(paid()).label("Orders").count().await?,
        ]))
    }
}
//#endregion upgrade/0-4/aggregates-after

//#region upgrade/0-4/lengths-of-time-before
use halogen::auth::EmailAuthentication;

use crate::models::User;

pub fn mailed_codes() -> EmailAuthentication<User> {
    EmailAuthentication::new().code_expiry_minutes(10)
}
//#endregion upgrade/0-4/lengths-of-time-before

//#region upgrade/0-4/lengths-of-time-after
use halogen::auth::EmailAuthentication;
use laravel::time::ToSpan;

use crate::models::User;

pub fn mailed_codes() -> EmailAuthentication<User> {
    EmailAuthentication::new().code_expiry(10.minutes())
}
//#endregion upgrade/0-4/lengths-of-time-after

//#region upgrade/0-4/password-resets-before
use halogen::auth::{ResetPassword, ResetPasswordFields};
use halogen::form::Form;

use crate::models::User;

pub struct NewPassword;

impl ResetPassword for NewPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
        form.components((
            fields.login,
            fields.password.helper_text("Choose a strong password."),
            fields.password_confirmation,
        ))
    }
}
//#endregion upgrade/0-4/password-resets-before

//#region upgrade/0-4/password-resets-after
use halogen::auth::{ResetPassword, ResetPasswordFields};
use halogen::form::Form;

use crate::models::User;

pub struct NewPassword;

impl ResetPassword for NewPassword {
    type User = User;
    type Data = ();

    fn form(form: Form<()>, fields: ResetPasswordFields<()>) -> Form<()> {
        form.components((
            fields.email,
            fields.password.helper_text("Choose a strong password."),
            fields.password_confirmation,
        ))
    }
}
//#endregion upgrade/0-4/password-resets-after

//#region upgrade/0-4/content-security-policy-before
use halogen::Panel;
use halogen::csp::Directive;

use crate::models::User;

pub fn allow_the_cdn(panel: Panel<User>) -> Panel<User> {
    panel.content_security_policy(|csp| {
        csp.add(Directive::ImgSrc, ["https://cdn.shop.example.com"])
            .report_to_panel()
    })
}
//#endregion upgrade/0-4/content-security-policy-before

//#region upgrade/0-4/content-security-policy-after
use halogen::Panel;
use halogen::csp::Directive;

use crate::models::User;

pub fn allow_the_cdn(panel: Panel<User>) -> Panel<User> {
    panel
        .content_security_policy(Directive::ImgSrc, ["https://cdn.shop.example.com"])
        .content_security_policy_report_to_panel()
}
//#endregion upgrade/0-4/content-security-policy-after

//#region upgrade/0-4/plugin-providers-before
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;

/// How long a link has to answer, which the deploy sets.
#[derive(Clone, Section)]
pub struct LinkCheckerConfig {
    #[env("LINK_CHECKER_TIMEOUT", default = 5)]
    pub timeout: u64,
}

#[derive(Default)]
pub struct LinkChecker;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for LinkChecker {
    const ID: &'static str = "link-checker";
    const SCHEMA: u32 = 1;
    type Config = LinkCheckerConfig;

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn services(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn register(&self, panel: Panel<U, P>, _config: &LinkCheckerConfig) -> Panel<U, P> {
        panel
    }
}
//#endregion upgrade/0-4/plugin-providers-before

//#region upgrade/0-4/plugin-providers-after
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};

/// How long a link has to answer, which the deploy sets.
#[derive(Clone, Section)]
pub struct LinkCheckerConfig {
    #[env("LINK_CHECKER_TIMEOUT", default = 5)]
    pub timeout: u64,
}

pub struct LinkCheckerServiceProvider;

impl ServiceProvider for LinkCheckerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

#[derive(Default)]
pub struct LinkChecker;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for LinkChecker {
    const ID: &'static str = "link-checker";
    const SCHEMA: u32 = 1;
    type Config = LinkCheckerConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(LinkCheckerServiceProvider);
    }

    fn register(
        &self,
        panel: Panel<U, P>,
        _config: &LinkCheckerConfig,
    ) -> Panel<U, P> {
        panel
    }
}
//#endregion upgrade/0-4/plugin-providers-after

//#region upgrade/0-4/test-kit-before
use app::admin::resources::ProductResource;
use app::models::User;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let page = app
        .halogen()
        .create::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();

    page.assert_form_field_visible("sku");
    assert_eq!(page.form_field("sku")["required"], true);
    Ok(())
}
//#endregion upgrade/0-4/test-kit-before

//#region upgrade/0-4/test-kit-after
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_needs_a_sku(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let page = app
        .halogen()
        .create::<ProductResource>()
        .acting_as(&admin)
        .await
        .assert_halogen()
        .resource::<ProductResource>();

    page.assert_form_field_visible(Product::sku);
    assert_eq!(page.form_field(Product::sku)["required"], true);
    Ok(())
}
//#endregion upgrade/0-4/test-kit-after
