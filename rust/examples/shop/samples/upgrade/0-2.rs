// The samples of docs/rust/upgrade/0-2.md, which no target compiles.

//#region upgrade/0-2/2
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name");
            table.timestamps();
        })
        .await
}
//#endregion upgrade/0-2/2

//#region upgrade/0-2/3
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("customers", |table| {
            table.id();
            table.string("name");
            table.timestamps();
        })
        .await
}
//#endregion upgrade/0-2/3

//#region upgrade/0-2/5
use halogen::schema::{Breakpoint, Breakpoints};
//#endregion upgrade/0-2/5

//#region upgrade/0-2/6
use halogen::schema::{Columns, ContainerSize, Responsive};
use halogen::ScreenSize;
//#endregion upgrade/0-2/6

//#region upgrade/0-2/7
use halogen::form::{ContainerSize, Flex, Form, Responsive, Section, TextInput};

use crate::models::Order;

pub fn form(form: Form<Order>) -> Form<Order> {
    let order = Section::new("Order")
        .columns(Responsive::new(1).at(ContainerSize::Md, 2).at(ContainerSize::Xl, 3))
        .schema((
            TextInput::new(Order::number).prefix("#"),
            TextInput::new(Order::shipping_country),
            TextInput::new(Order::total).prefix("$"),
        ));

    form.components((Flex::new().from(ContainerSize::Xl3).schema((order,)),))
}
//#endregion upgrade/0-2/7

//#region upgrade/0-2/9
use halogen::custom::CustomPage;
use laravel::auth::Access;
use laravel::auth::Ability;
use crate::models::User;
use crate::policies::AdminPolicy;

pub struct ReportsPage;

impl CustomPage for ReportsPage {
    type User = User;
    type Props = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "reports";
    const TITLE: &'static str = "Reports";

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_panel, Some(user), ()).await
    }

    async fn props(_user: &User) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-2/9

//#region upgrade/0-2/10
use halogen::custom::CustomPage;
use laravel::auth::Access;
use laravel::auth::Ability;
use crate::models::User;
use crate::policies::AdminPolicy;

pub struct ReportsPage;

impl CustomPage for ReportsPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "Reports";
    const SLUG: &'static str = "reports";
    const TITLE: &'static str = "Reports";

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ability::check(AdminPolicy::view_panel, Some(user), ()).await
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
//#endregion upgrade/0-2/10

//#region upgrade/0-2/12
laravel::workflow::tables!();
//#endregion upgrade/0-2/12

//#region upgrade/0-2/13
use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("imported_rows", |table| {
            table.string("import_id").length(26);
            table.big_integer("line");
            table.primary(["import_id", "line"]);
        })
        .await
}
//#endregion upgrade/0-2/13

//#region upgrade/0-2/14
use crate::admin::resources::CustomerResource;
use crate::models::User;
use halogen::testing::prelude::*;

fn assert_dispatch() {
    let jobs = laravel::queue::fake();
    jobs.assert_import_queued::<CustomerResource, User>(1);
}
//#endregion upgrade/0-2/14

//#region upgrade/0-2/15
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::import::DurableImport;
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_sign_up_sheet_starts_an_import(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let workflows = laravel::workflow::fake();
    let sheet = "Full name,Email,Country\nMai Pham,mai@example.com,Vietnam\n";

    app.halogen()
        .import::<CustomerResource>(
            sheet,
            ImportMapping::new().column(Customer::name, "Full name"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();

    workflows.assert_started::<<CustomerResource as DurableImport>::Workflow>();
    Ok(())
}
//#endregion upgrade/0-2/15

//#region upgrade/0-2/16
use halogen::form::{ContainerSize, Form, Responsive};
use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.columns(Responsive::new(1).at(ContainerSize::Md, 3))
}
//#endregion upgrade/0-2/16

//#region upgrade/0-2/17
use halogen::table::{FiltersLayout, Table};
use crate::models::Product;

pub fn table(table: Table<Product>) -> Table<Product> {
    table.filters_layout(FiltersLayout::AboveContent)
}
//#endregion upgrade/0-2/17

//#region upgrade/0-2/18
use halogen::table::TextColumn;
use crate::models::Product;
let _ = TextColumn::new(Product::name).card_title();
//#endregion upgrade/0-2/18

//#region upgrade/0-2/19
use halogen::{Panel, UserMenuPosition};
use halogen_react::React;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .user_menu_position(UserMenuPosition::Sidebar)
}
//#endregion upgrade/0-2/19

//#region upgrade/0-2/20
use halogen::{Density, Panel};
use halogen_react::React;
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .density(Density::Compact)
}
//#endregion upgrade/0-2/20

//#region upgrade/0-2/22
use sqlx::types::Json;

type ProductImages = Option<Json<Vec<String>>>;
type ProductDocument = Option<Json<serde_json::Value>>;
//#endregion upgrade/0-2/22

//#region upgrade/0-2/23
use laravel::db::Json;

type ProductImages = Option<Json<Vec<String>>>;
type ProductDocument = Option<serde_json::Value>;
//#endregion upgrade/0-2/23

//#region upgrade/0-2/25
use halogen::ResourcePage;
use crate::models::User;

pub fn orders() -> laravel::Result<String> {
    ResourcePage::Index.url::<User>("orders")
}
//#endregion upgrade/0-2/25

//#region upgrade/0-2/26
use halogen::{Admin, ResourcePage};
use crate::admin::resources::OrderResource;
use crate::models::User;

pub fn orders() -> laravel::Result<String> {
    ResourcePage::<str>::Index.url::<User, Admin>("orders")
}

pub fn orders_by_type() -> laravel::Result<String> {
    OrderResource::url(ResourcePage::Index)
}
//#endregion upgrade/0-2/26

//#region upgrade/0-2/28
use crate::models::User;
use halogen::testing::ImportMapping;
use halogen::testing::prelude::*;
use laravel::Application;

fn panel_request(app: &Application) {
    let _ = app.halogen::<User>().path("/backoffice");
}
//#endregion upgrade/0-2/28

//#region upgrade/0-2/29
use crate::models::User;
use halogen::testing::prelude::*;
use laravel::Application;

fn panel_request(app: &Application) {
    let _ = app.halogen::<User>();
}
//#endregion upgrade/0-2/29

//#region upgrade/0-2/30
use halogen::form::TextInput;
use crate::models::Product;
let _ = TextInput::new(Product::name).column_start(2);
//#endregion upgrade/0-2/30

//#region upgrade/0-2/31
use halogen::form::{ContainerSize, Responsive, TextInput};
use crate::models::Product;
let _ = TextInput::new(Product::name)
    .column_start(Responsive::new(1).at(ContainerSize::Md, 2));
//#endregion upgrade/0-2/31

//#region upgrade/0-2/32
use halogen::form::TextInput;
use crate::models::Product;
let _ = TextInput::new(Product::stock).default(0);
//#endregion upgrade/0-2/32

//#region upgrade/0-2/41
use crate::models::{Product, User};
use halogen::entries::Infolist;
use halogen::table::Table;

async fn read(user: &User) -> laravel::Result<()> {
    let infolist = Infolist::<Product>::new();
    let table = Table::<Product>::new();
    let _ = infolist.access(user).await?;
    let _ = table.visible_to(user).await?;
    Ok(())
}
//#endregion upgrade/0-2/41

//#region upgrade/0-2/42
use crate::models::{Product, User};
use halogen::entries::Infolist;
use halogen::table::Table;

async fn read(user: &User) -> laravel::Result<()> {
    let infolist = Infolist::<Product>::new();
    let table = Table::<Product>::new();
    let _ = infolist.access(Some(user)).await?;
    let _ = table.visible_to(Some(user)).await?;
    Ok(())
}
//#endregion upgrade/0-2/42
