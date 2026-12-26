//! The preview scenes of docs/resources that show more than a resource's own four pages:
//! relation managers, nested resources, record pages, lenses, record stores and the
//! dialogs of exports and imports.

mod common;
#[path = "common/related.rs"]
mod related;

use std::process::ExitCode;

// The resources below read the user's model from the crate root.
use app::models::{
    self, Customer, CustomerPolicy, DatabaseNotification, Order, OrderPolicy, Product,
    User,
};
use app::policies::AdminPolicy;
use common::{Parts, Scene, run};
use halogen::Panel;
use halogen::form::{Form, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::db;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use resources_data::{exports, lenses, record_stores};
use resources_structure::record_pages::{
    choose_related_records_check, register_destinations,
};
use resources_structure::relation_managers::{
    attach_existing_records_2 as suppliers, create_in_a_slide_over,
    declare_parent_relationship, declare_register_manager, list_through_another_relation,
    store_details_about_a_link, take_a_file,
};
use serde_json::Value;

fn main() -> ExitCode {
    run(related::owns, scenes())
}

fn scenes() -> Vec<(&'static str, Scene)> {
    const SUPPLIER: &str = "/admin/suppliers/1/edit?relation=products";
    vec![
        (
            "resources/relation-managers/3",
            manager("/admin/customers/2/edit?relation=orders", "orders", |panel| {
                panel
                    .resource::<declare_register_manager::CustomerResource>()
                    .resource::<OrderResource>()
            }),
        ),
        (
            "resources/relation-managers/5",
            manager(SUPPLIER, "products", |panel| {
                panel
                    .resource::<SupplierResource>()
                    .resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/managing-relationships/join-row",
            manager(SUPPLIER, "products", |panel| {
                panel
                    .resource::<DeliveriesResource>()
                    .resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/managing-relationships/files",
            page(SUPPLIER, "relationManager:products".to_owned(), "form", |panel| {
                panel
                    .resource::<ManualsResource>()
                    .resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/relation-managers/customer-items",
            manager("/admin/customers/2/edit?relation=items", "items", |panel| {
                panel
                    .resource::<BuyerResource>()
                    .resource::<declare_parent_relationship::OrderResource>()
                    .resource::<declare_parent_relationship::OrderItemResource>()
                    .resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/managing-relationships/slide-over",
            page("/admin/customers/2/edit?relation=orders", "relationManager:orders".to_owned(), "resource", |panel| {
                panel
                    .resource::<SlidingResource>()
                    .resource::<OrderResource>()
            }),
        ),
        (
            "resources/relation-managers/nested-resources-1",
            list("/admin/orders/10263/order-items", |panel| {
                panel
                    .resource::<declare_parent_relationship::OrderResource>()
                    .resource::<declare_parent_relationship::OrderItemResource>()
                    .resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/record-pages/1",
            record_page("stock", |panel| {
                panel.resource::<register_destinations::ProductResource>()
            }),
        ),
        (
            "resources/record-pages/2",
            common::form_scene(<choose_related_records_check::ShelfPage as halogen::RecordPage>::components(Form::new())),
        ),
        (
            "resources/exports/1",
            list("/admin/products", |panel| {
                panel.resource::<exports::offer_export::ProductResource>()
            }),
        ),
        (
            "resources/exports/3",
            list("/admin/products", |panel| {
                panel.resource::<exports::offer_workbook_output::ProductResource>()
            }),
        ),
        (
            "resources/exports/9",
            list("/admin/products", |panel| {
                panel.resource::<exports::collect_export_options::ProductResource>()
            }),
        ),
        (
            "resources/exporting/selection",
            list("/admin/products", |panel| {
                panel.resource::<exports::start_unchecked::ProductResource>()
            }),
        ),
        (
            "resources/exports/imports-1",
            list("/admin/customers", |panel| {
                panel.resource::<exports::import_customers::CustomerResource>()
            }),
        ),
        (
            "resources/exports/imports-4",
            list("/admin/customers", |panel| {
                panel.resource::<exports::collect_import_options::CustomerResource>()
            }),
        ),
        (
            "resources/lenses/1",
            list("/admin/products/lenses/low-stock", |panel| {
                panel.resource::<lenses::list_low_stock::ProductResource>()
            }),
        ),
        (
            "resources/record-stores/2",
            page("/admin/photos", "resource".to_owned(), "table", |panel| {
                panel.resource::<record_stores::register_resource::ProductPhotoResource>()
            }),
        ),
    ]
}

type Register = fn(Panel<User>) -> Panel<User>;

/// A manager's sample: its table, on its tab of the page at `url`.
fn manager(url: &'static str, relation: &str, register: Register) -> Scene {
    page(
        url,
        format!("relationManager:{relation}"),
        "table",
        register,
    )
}

/// A list's sample: the resource that the page at `url` lists.
fn list(url: &'static str, register: Register) -> Scene {
    page(url, "resource".to_owned(), "resource", register)
}

/// A record page's sample: its form, on the page of Shop's first product.
fn record_page(slug: &'static str, register: Register) -> Scene {
    page(slug, "page".to_owned(), "form", register)
}

/// The `part` of the prop that the page at `url` answers an admin with, and its header
/// actions when the scene draws them, in a panel that registers the sample's resources alone. A `url` that isn't absolute is a page of a product.
fn page(
    url: &'static str,
    prop: String,
    part: &'static str,
    register: Register,
) -> Scene {
    Scene::Page(Box::new(move |scene: &Value| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| error.to_string())?;
        runtime.block_on(async {
            let panel = register(
                Panel::new(AdminPolicy::view_panel)
                    .renderer::<React>()
                    .database_notifications::<DatabaseNotification>(),
            );
            let app = app::testing::create_with(panel);
            let mut page = app
                .scope(async || answer(&app, url, &prop, part).await)
                .await
                .map_err(|error| error.to_string())?;
            page.retain(|part, _| part != "headerActions" || scene.get(part).is_some());
            Ok(page)
        })
    }))
}

async fn answer(
    app: &Application,
    url: &str,
    prop: &str,
    part: &str,
) -> laravel::Result<Parts> {
    create_supplies().await?;
    let admin = User::factory().create().await?;
    let url = if url.starts_with('/') {
        url.to_owned()
    } else {
        let product = Product::query().first_or_fail().await?;
        format!("/admin/products/{}/{url}", product.slug)
    };
    let page = app.get(&url).acting_as(&admin).await.assert_halogen();
    let header_actions = page.prop("headerActions").cloned();
    let prop = page.prop(prop).cloned().unwrap_or(Value::Null);
    let resource = prop.get("resource").unwrap_or(&prop);
    let mut value = match part {
        "form" => resource["form"].clone(),
        "table" => resource["table"].clone(),
        _ => resource.clone(),
    };
    // The scene names its icons, and the previews' frame loads their drawings.
    if let Value::Object(resource) = &mut value {
        resource.remove("iconNodes");
    }
    Ok([
        (part.to_owned(), value),
        (
            "headerActions".to_owned(),
            header_actions.unwrap_or(Value::Null),
        ),
    ]
    .into_iter()
    .collect())
}

/// The join table of the page's suppliers, which Shop has none of, and one supplier.
async fn create_supplies() -> laravel::Result<()> {
    db::default_connection()?
        .schema()
        .create("product_supplier", |table| {
            table.foreign_id("supplier_id");
            table.foreign_id("product_id");
            table.boolean("preferred").default(false);
            table.integer("lead_time_days").nullable();
        })
        .await?;
    let now = Timestamp::now();
    // PostgreSQL's sequence keeps counting after a test rolls back, and the scenes' addresses name supplier 1.
    db::table("suppliers")
        .insert(db::values! {
            id: 1_i64,
            name: "Northwind Audio",
            email: "orders@northwind.example.com",
            created_at: now,
            updated_at: now,
        })
        .await?;
    Ok(())
}

#[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}

#[halogen::resource(model = suppliers::Supplier, policy = suppliers::SupplierPolicy, record_title_attribute = suppliers::Supplier::name)]
impl halogen::ResourceHooks for SupplierResource {
    fn form(form: Form<suppliers::Supplier>) -> Form<suppliers::Supplier> {
        form.components([TextInput::new(suppliers::Supplier::name).required()])
    }

    fn table(table: Table<suppliers::Supplier>) -> Table<suppliers::Supplier> {
        table.columns([TextColumn::new(suppliers::Supplier::name)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<suppliers::ProductsRelationManager>()
    }
}

#[halogen::resource(model = suppliers::Supplier, policy = suppliers::SupplierPolicy, record_title_attribute = suppliers::Supplier::name)]
impl halogen::ResourceHooks for DeliveriesResource {
    fn form(form: Form<suppliers::Supplier>) -> Form<suppliers::Supplier> {
        form.components([TextInput::new(suppliers::Supplier::name).required()])
    }

    fn table(table: Table<suppliers::Supplier>) -> Table<suppliers::Supplier> {
        table.columns([TextColumn::new(suppliers::Supplier::name)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<store_details_about_a_link::ProductsRelationManager>()
    }
}

#[halogen::resource(model = suppliers::Supplier, policy = suppliers::SupplierPolicy, record_title_attribute = suppliers::Supplier::name)]
impl halogen::ResourceHooks for ManualsResource {
    fn form(form: Form<suppliers::Supplier>) -> Form<suppliers::Supplier> {
        form.components([TextInput::new(suppliers::Supplier::name).required()])
    }

    fn table(table: Table<suppliers::Supplier>) -> Table<suppliers::Supplier> {
        table.columns([TextColumn::new(suppliers::Supplier::name)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<take_a_file::ProductsRelationManager>()
    }
}

#[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name)]
impl halogen::ResourceHooks for BuyerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<list_through_another_relation::ItemsRelationManager>()
    }
}

#[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name)]
impl halogen::ResourceHooks for SlidingResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([TextInput::new(Customer::name).required()])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<create_in_a_slide_over::OrdersRelationManager>()
    }
}
