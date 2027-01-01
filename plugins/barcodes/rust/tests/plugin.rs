//! The Barcodes plugin conforms to the panel's plugin contract, and in an application of its own a product's code is
//! checked as it is saved, opens its product from the Scan button for those who may view it, and prints on labels for
//! the user who chose the products. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use std::collections::{BTreeMap, BTreeSet};

use halogen::action::BulkActions;
use halogen::entries::Infolist;
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::schema::Status;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{assert_custom_props, assert_plugin_conforms, plugin_app};
use halogen::{Panel, any_user};
use halogen_barcodes::{Barcode, BarcodeFormat, BarcodeLabels, Barcodes, LabelSize, Labels, PrintLabels};
use halogen_react::React;
use laravel::Application;
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde::Serialize;
use serde_json::{Value, json};

laravel::db::migrations!(fn tables = "tests/migrations");

#[model]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub barcode: Option<String>,
    pub sku: String,
    pub stock: i32,
}

/// Ada sees the secret products too.
#[derive(Clone, Debug, Serialize)]
pub struct Member {
    pub id: i64,
}

impl Authenticatable for Member {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

const ADA: Member = Member { id: 1 };
const BAO: Member = Member { id: 2 };

pub struct ProductPolicy;

impl ProductPolicy {
    pub fn view_any(_user: &Member) -> bool {
        true
    }

    pub fn view(user: &Member, product: &Product) -> bool {
        product.name != "Secret" || user.id == ADA.id
    }

    pub fn create(_user: &Member) -> bool {
        true
    }

    pub fn update(_user: &Member, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &Member, _product: &Product) -> bool {
        true
    }

    pub fn use_barcodes(user: &Member) -> bool {
        user.id == ADA.id
    }
}

fn barcode() -> Barcode<Product, Option<String>> {
    Barcode::new(Product::barcode).format(BarcodeFormat::Ean13)
}

#[derive(halogen::Action)]
pub struct PrintProductLabels;

impl BarcodeLabels for PrintProductLabels {
    type Model = Product;
    type User = Member;

    fn labels() -> Labels<Product> {
        Labels::new(barcode())
            .text_with(|product: &Product| product.name.clone())
            .copies_with(|product: &Product| product.stock)
            .sizes([LabelSize::avery_l7160(), LabelSize::roll(62, 29)])
    }

    async fn authorize(user: &Member, product: &Product) -> laravel::Result<Access> {
        Ok(Access::from(ProductPolicy::view(user, product)))
    }
}

#[derive(halogen::Action)]
pub struct PrintShelfLabels;

impl BarcodeLabels for PrintShelfLabels {
    type Model = Product;
    type User = Member;

    fn labels() -> Labels<Product> {
        Labels::new(Barcode::new(Product::sku))
    }

    fn label() -> Label {
        "Print shelf labels".into()
    }

    async fn authorize(user: &Member, product: &Product) -> laravel::Result<Access> {
        Ok(Access::from(ProductPolicy::view(user, product)))
    }
}

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    user = Member,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            Barcode::new(Product::barcode)
                .format(BarcodeFormat::Ean13)
                .input()
                .unique(),
            TextInput::new(Product::sku).required(),
            TextInput::new(Product::stock),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name), barcode().column("code")))
    }

    fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
        infolist.components((
            barcode().entry("code"),
            Barcode::computed(|product: &Product| format!("https://shop.example.com/products/{}", product.id))
                .format(BarcodeFormat::QrCode)
                .label("Link")
                .without_text()
                .entry("link"),
        ))
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add_collection::<PrintLabels<PrintProductLabels>>()
            .add_collection::<PrintLabels<PrintShelfLabels>>()
    }
}

fn panel(plugin: Barcodes) -> Panel<Member> {
    Panel::new(any_user::<Member>)
        .renderer::<React>()
        .plugin_with(plugin)
        .resource::<ProductResource>()
}

fn opens_products() -> Barcodes {
    Barcodes::default()
        .opens::<ProductResource>(Product::barcode)
        .opens::<ProductResource>(Product::sku)
}

fn create() -> Application {
    application(panel(opens_products()))
}

fn create_for_ada() -> Application {
    application(panel(opens_products().visible_for(ProductPolicy::use_barcodes)))
}

fn create_with_camera() -> Application {
    application(panel(opens_products().camera()))
}

fn create_without_products() -> Application {
    application(
        Panel::new(any_user::<Member>)
            .renderer::<React>()
            .plugin_with(opens_products()),
    )
}

fn application(panel: Panel<Member>) -> Application {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel).with_migrations(tables());
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

async fn product(name: &str, barcode: Option<&str>, stock: i32) -> laravel::Result<Product> {
    Product::create()
        .name(name)
        .barcode(barcode.map(str::to_owned))
        .sku(name.to_lowercase())
        .stock(stock)
        .await
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Member, React>(Barcodes::default());
}

#[test]
fn the_elements_get_the_props_that_they_read() {
    let panel = panel(opens_products());
    assert_custom_props(
        &panel,
        "BarcodesInput",
        include_str!("../resources/js/halogen/barcodes-input.schema.json"),
    );
    assert_custom_props(
        &panel,
        "BarcodesImage",
        include_str!("../resources/js/halogen/barcodes-image.schema.json"),
    );
}

#[laravel::test(app = create)]
async fn a_page_shows_the_code_or_none(app: Application) -> laravel::Result<()> {
    let pen = product("Pen", Some("4006381333931"), 1).await?;
    let ink = product("Ink", None, 1).await?;
    for (id, code) in [(pen.id, json!("4006381333931")), (ink.id, json!(null))] {
        app.get(format!("/admin/products/{id}"))
            .acting_as(&ADA)
            .await
            .assert_ok()
            .assert_halogen()
            .equals("record.code", code)
            .equals("record.link", format!("https://shop.example.com/products/{id}"));
    }
    app.get("/admin/products")
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .assert_render_hook_props(
            "BarcodesScan",
            include_str!("../resources/js/halogen/barcodes-scan.schema.json"),
        )
        .await;
    Ok(())
}

#[laravel::test(app = create)]
async fn a_save_checks_the_code(app: Application) -> laravel::Result<()> {
    product("Pen", Some("4006381333931"), 1).await?;
    let save = async |barcode: Option<&str>| {
        app.post("/admin/products")
            .json(json!({ "name": "Ink", "barcode": barcode, "sku": "ink", "stock": 1 }))
            .acting_as(&ADA)
            .await
    };
    for refused in ["4006381333932", "4006381333931", "40063"] {
        save(Some(refused)).await.assert_invalid(&["barcode"]);
    }
    save(Some("5901234123457")).await.assert_redirect();
    save(None).await.assert_redirect();
    assert_eq!(Product::query().filter(Product::name.eq("Ink")).count().await?, 2);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_scan_answers_the_records_that_the_user_may_view(app: Application) -> laravel::Result<()> {
    let pen = product("Pen", Some("4006381333931"), 1).await?;
    product("Secret", Some("5901234123457"), 1).await?;
    product("Tin", Some("0036000291452"), 1).await?;
    let scan = async |user: &Member, code: &str| -> Value {
        let response = app
            .post("/admin/barcodes/scan")
            .json(json!({ "code": code }))
            .acting_as(user)
            .await;
        response.assert_ok();
        response.json()["records"].clone()
    };
    for (user, code, title) in [
        (&BAO, " 4006381333931 ", Some("Pen")),
        (&BAO, "pen", Some("Pen")),
        (&BAO, "PEN", None),
        (&BAO, "036000291452", Some("Tin")),
        (&BAO, "5901234123457", None),
        (&ADA, "5901234123457", Some("Secret")),
        (&BAO, "", None),
        (&BAO, "9".repeat(3000).as_str(), None),
    ] {
        let records = scan(user, code).await;
        let titles: Vec<&str> = records
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|record| record["title"].as_str())
            .collect();
        assert_eq!(titles, Vec::from_iter(title), "{code:.20} for user {}", user.id);
    }
    let found = scan(&BAO, "pen").await;
    assert_eq!(found[0]["label"], "product");
    let url = found[0]["url"].as_str().unwrap_or_default();
    assert!(url.ends_with(&format!("/admin/products/{}/edit", pen.id)), "{url}");
    Ok(())
}

/// What the page's only input of a code gets as its `camera`.
fn camera_of_the_input(page: &TestResponse) -> Option<Value> {
    fn find(value: &Value) -> Option<&Value> {
        match value {
            Value::Object(members) => members.get("camera").or_else(|| members.values().find_map(find)),
            Value::Array(items) => items.iter().find_map(find),
            _ => None,
        }
    }
    page.assert_halogen().prop("resource").and_then(find).cloned()
}

#[laravel::test(app = create)]
async fn a_panel_has_no_camera_unless_it_asks(app: Application) -> laravel::Result<()> {
    let page = app.get("/admin/products/create").acting_as(&ADA).await;
    page.assert_ok();
    let policy = page.header("content-security-policy").unwrap_or_default();
    assert!(!policy.contains("'wasm-unsafe-eval'"), "{policy}");
    assert_eq!(camera_of_the_input(&page), Some(Value::Null));
    Ok(())
}

#[laravel::test(app = create_with_camera)]
async fn the_camera_reaches_the_input_and_the_scan_button(app: Application) -> laravel::Result<()> {
    let page = app.get("/admin/products/create").acting_as(&ADA).await;
    page.assert_ok();
    let policy = page.header("content-security-policy").unwrap_or_default();
    let scripts = policy
        .split(';')
        .find(|directive| directive.trim_start().starts_with("script-src "));
    assert!(
        scripts.is_some_and(|sources| sources.contains("'wasm-unsafe-eval'")),
        "{policy}"
    );
    let labels = camera_of_the_input(&page).unwrap_or_default();
    assert_eq!(labels["use"], "Use the camera");
    let scan = page
        .assert_halogen()
        .assert_render_hook_props(
            "BarcodesScan",
            include_str!("../resources/js/halogen/barcodes-scan.schema.json"),
        )
        .await;
    assert_eq!(scan["camera"], labels);
    Ok(())
}

#[laravel::test(app = create_for_ada)]
async fn an_ability_hides_the_scan_button_and_the_page(app: Application) -> laravel::Result<()> {
    let scan = async |user: &Member| {
        app.post("/admin/barcodes/scan")
            .json(json!({ "code": "1" }))
            .acting_as(user)
            .await
    };
    scan(&ADA).await.assert_ok();
    scan(&BAO).await.assert_forbidden();
    app.get("/admin/products")
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen()
        .missing("panel.renderHooks");
    Ok(())
}

#[laravel::test(app = create)]
async fn the_action_opens_the_labels_of_the_user_who_chose_the_records(app: Application) -> laravel::Result<()> {
    let pen = product("Pen", Some("4006381333931"), 3).await?;
    let ink = product("Ink", None, 1).await?;
    let nib = product("Nib", Some("4006381333932"), 1).await?;

    let response = app
        .halogen()
        .call_bulk_collection_action::<ProductResource, PrintLabels<PrintProductLabels>>([pen.id, ink.id, nib.id], ())
        .acting_as(&ADA)
        .await;
    response.assert_redirect();
    let location = response.header("location").unwrap_or_default();
    let path = location.find("/admin/barcodes?labels=").map(|at| &location[at..]);
    let Some(path) = path else {
        panic!("the action leads to {location}");
    };
    app.get(path)
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("props.format", "ean_13")
        .equals("props.hasText", true)
        .equals("props.hasQuantities", true)
        .equals(
            "props.labels",
            json!([{ "code": "4006381333931", "text": "Pen", "quantity": 3 }]),
        )
        .equals("props.skipped", 2)
        .equals("props.mostLabels", 2000)
        .equals("props.sizes.1.name", "62 × 29 mm")
        .equals("props.sizes.1.paperWidth", 62.0)
        .equals("props.words.print", "Print");

    app.get(path).acting_as(&BAO).await.assert_not_found();
    for other in [
        "/admin/barcodes?labels=other".to_owned(),
        format!("/admin/barcodes?labels={}", "a".repeat(40)),
        "/admin/barcodes".to_owned(),
    ] {
        app.get(other).acting_as(&ADA).await.assert_not_found();
    }
    Ok(())
}

#[laravel::test(app = create)]
async fn a_table_prints_two_kinds_of_labels(app: Application) -> laravel::Result<()> {
    let pen = product("Pen", Some("4006381333931"), 3).await?;
    let response = app
        .halogen()
        .call_bulk_collection_action::<ProductResource, PrintLabels<PrintShelfLabels>>([pen.id], ())
        .acting_as(&ADA)
        .await;
    let location = response.header("location").unwrap_or_default();
    let path = &location[location.find("/admin/").unwrap_or_default()..];
    app.get(path)
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("props.labels", json!([{ "code": "pen", "text": null, "quantity": 1 }]));
    Ok(())
}

#[laravel::test(app = create)]
async fn records_without_a_code_that_fits_open_nothing(app: Application) -> laravel::Result<()> {
    let ink = product("Ink", None, 1).await?;
    app.halogen()
        .call_bulk_collection_action::<ProductResource, PrintLabels<PrintProductLabels>>([ink.id], ())
        .acting_as(&ADA)
        .from("/admin/products")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "None of these records has a code that fits.");
    Ok(())
}

#[laravel::test(app = create_without_products)]
#[should_panic(expected = "whose model no resource of the panel `admin` lists")]
async fn the_boot_fails_without_the_resource(_app: Application) {
    unreachable!("the application boots before the test");
}

#[test]
#[should_panic(expected = "the labels have no size")]
fn labels_need_a_size() {
    let _ = Labels::new(barcode()).sizes([]);
}

#[test]
#[should_panic(expected = "needs a label and a paper of some size")]
fn a_label_has_a_height() {
    let _ = Labels::new(barcode()).sizes([LabelSize::roll(62, 0)]);
}

#[test]
#[should_panic(expected = "the label size `Wide` doesn't fit on its paper of 210 by 297 mm")]
fn a_sheet_fits_on_its_paper() {
    let _ = Labels::new(barcode()).sizes([LabelSize {
        name: "Wide".into(),
        columns: 4,
        ..LabelSize::avery_l7160()
    }]);
}

#[test]
fn the_words_are_in_vietnamese() {
    let words: BTreeMap<String, String> = serde_json::from_str(include_str!("../lang/vi.json")).unwrap();
    let source: String = [
        include_str!("../src/barcode.rs"),
        include_str!("../src/camera.rs"),
        include_str!("../src/format.rs"),
        include_str!("../src/labels.rs"),
        include_str!("../src/scan.rs"),
    ]
    .iter()
    .flat_map(|file| file.split("#[cfg(test)]").next().unwrap_or_default().lines())
    .filter(|line| !line.trim_start().starts_with("//"))
    .collect();
    // Each literal, with what stands before and after it.
    let pieces: Vec<&str> = source.split('"').map(str::trim).collect();
    let texts: BTreeSet<&str> = (1..pieces.len())
        .step_by(2)
        .filter(|&at| {
            pieces[at - 1].ends_with("lang::get!(")
                || pieces[at - 1].ends_with("label(")
                || pieces.get(at + 1).is_some_and(|after| after.starts_with(".into()"))
                || pieces[at].contains(":attribute")
        })
        .map(|at| pieces[at])
        .collect();
    assert_eq!(texts, words.keys().map(String::as_str).collect());
}
