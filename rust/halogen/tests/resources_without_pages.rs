//! A resource without pages (P59 T59.2, S-IX-04), which declares no form and no table: it boots beside resources
//! with pages, serves none of its own, and its representation and its input are what the API's document describes.
//! What it reads and writes through the API is the HTTP case `api/resource-without-pages.json` and The Forge's
//! `tests/audience/deliveries.rs`.

use halogen::api::{Api, ApiAccess};
use halogen::form::{Form, FormData, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::assert_panel_boots;
use halogen::testing::prelude::*;
use halogen::{Input, Panel, any_user};
use laravel::model::{Fill, model};
use laravel::testing::prelude::*;
use laravel::validation::Validate;
use serde::{Deserialize, Serialize};

pub mod support;

use support::access_tokens::AccessTokens;
use support::renderer::Fixture;
use support::{EDITOR, User, boot_report};

/// A book of the catalog, whose pages the staff work on.
#[model]
pub struct Book {
    pub id: i64,
    pub title: String,
}

/// How many copies of a book the warehouse holds, which its script reports and no one types.
#[model]
pub struct StockCount {
    pub id: i64,
    pub isbn: String,
    pub copies: i64,
}

pub struct BookPolicy;

impl BookPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _book: &Book) -> bool {
        true
    }

    pub fn delete(_user: &User, _book: &Book) -> bool {
        false
    }
}

pub struct StockPolicy;

impl StockPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _count: &StockCount) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _count: &StockCount) -> bool {
        true
    }

    pub fn delete(_user: &User, _count: &StockCount) -> bool {
        false
    }
}

#[halogen::resource(model = Book, policy = BookPolicy, user = User)]
impl halogen::ResourceHooks for BookResource {
    fn form(form: Form<Book>) -> Form<Book> {
        form.components((TextInput::new(Book::title).required(),))
    }

    fn table(table: Table<Book>) -> Table<Book> {
        table.columns((TextColumn::new(Book::title),))
    }
}

/// What a script reads of a count.
#[derive(Serialize, schemars::JsonSchema)]
pub struct StockLevel {
    isbn: String,
    copies: i64,
}

impl From<&StockCount> for StockLevel {
    fn from(count: &StockCount) -> Self {
        Self {
            isbn: count.isbn.clone(),
            copies: count.copies,
        }
    }
}

/// What the warehouse's script reports of a count.
#[derive(Input, Serialize, Deserialize, Validate, Fill, Clone)]
#[fills(StockCount)]
pub struct CountedStock {
    #[validate(required, max_length(20))]
    isbn: String,
    #[validate(required, min_value(0))]
    copies: i64,
}

#[halogen::resource(
    model = StockCount,
    policy = StockPolicy,
    user = User,
    representation = StockLevel,
    input = CountedStock,
    without_version_check,
)]
impl halogen::ResourceHooks for StockCountResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().update()
    }
}

/// A count that the warehouse's script reads alone, which takes no input.
#[halogen::resource(model = StockCount, policy = StockPolicy, user = User, slug = "stock-levels", representation = StockLevel)]
impl halogen::ResourceHooks for StockLevelResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read()
    }
}

/// The same reads, which open a create that nothing could write.
#[halogen::resource(model = StockCount, policy = StockPolicy, user = User, slug = "stock-orders", representation = StockLevel)]
impl halogen::ResourceHooks for StockOrderResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create()
    }
}

impl From<CountedStock> for FormData<StockCount> {
    fn from(counted: CountedStock) -> Self {
        Self::new()
            .set(StockCount::isbn, counted.isbn)
            .set(StockCount::copies, counted.copies)
    }
}

/// A report that the API's access turns into the values of a form that the resource doesn't have.
#[halogen::resource(
    model = StockCount,
    policy = StockPolicy,
    user = User,
    slug = "stock-reports",
    representation = StockLevel,
)]
impl halogen::ResourceHooks for StockReportResource {
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().create().input::<CountedStock>()
    }
}

fn catalog() -> Panel<User> {
    Panel::new(any_user::<User>)
        .renderer::<Fixture>()
        .resource::<BookResource>()
        .resource::<StockCountResource>()
        .resource::<StockLevelResource>()
        .access_tokens::<AccessTokens>()
        .api(Api::new())
}

fn catalog_app() -> Application {
    support::create(catalog())
}

#[test]
fn a_resource_without_pages_boots_beside_those_with_pages() {
    assert_panel_boots(&catalog());
}

#[test]
fn a_resource_without_an_input_that_opens_a_write_fails_to_boot() {
    let report = boot_report(&catalog().resource::<StockOrderResource>());
    assert!(
        report.contains(
            "StockOrderResource's `api` opens creating or updating a record, which a resource without pages writes \
             from its `input = ..` alone"
        ),
        "{report}"
    );
}

#[test]
fn an_access_s_input_on_a_resource_without_pages_fails_to_boot() {
    let report = boot_report(&catalog().resource::<StockReportResource>());
    assert!(
        report.contains(
            "StockReportResource's `api` takes an input that fills a form, which a resource without pages has none of: \
             its own `input = ..` takes the write"
        ),
        "{report}"
    );
}

#[laravel::test(app = catalog_app)]
async fn a_resource_without_pages_serves_none_and_stays_out_of_the_navigation(app: Application) {
    for path in [
        "/admin/stock-counts",
        "/admin/stock-counts/create",
        "/admin/stock-counts/1",
        "/admin/stock-counts/1/edit",
    ] {
        app.get(path).acting_as(&EDITOR).await.assert_status(404);
    }
    app.get("/admin")
        .acting_as(&EDITOR)
        .await
        .assert_ok()
        .assert_see(r#""label":"Books""#)
        .assert_dont_see("stock-");
}

#[laravel::test(app = catalog_app)]
async fn the_api_s_document_describes_the_representation_and_the_input(app: Application) {
    let document = app.halogen::<User>().api(&EDITOR).openapi().await.json();
    let mut input = <CountedStock as Input>::json_schema().to_value();
    input.as_object_mut().expect("an object").remove("$schema");
    let written = &document["paths"]["/stock-counts"]["post"]["requestBody"]["content"]["application/json"]["schema"];
    assert_eq!(*written, input, "{document:#}");
    let update =
        &document["paths"]["/stock-counts/{key}"]["patch"]["requestBody"]["content"]["application/json"]["schema"];
    assert_eq!(*update, input, "an update takes the whole input");
    assert!(
        document.to_string().contains(r#""title":"StockLevel""#),
        "the records read as their representation: {document:#}"
    );
    assert!(document["paths"]["/stock-levels"]["post"].is_null(), "{document:#}");
    assert!(document["paths"]["/stock-levels"]["get"].is_object(), "{document:#}");
}

#[laravel::test(app = catalog_app)]
async fn the_api_s_document_names_no_version_of_a_resource_that_checks_none(app: Application) {
    let document = app.halogen::<User>().api(&EDITOR).openapi().await.json();
    let names = |path: &str, method: &str| -> Vec<String> {
        let operation = &document["paths"][path][method];
        let parameters = operation["parameters"].as_array().expect("the operation's parameters");
        let parameters = parameters.iter().filter_map(|parameter| parameter["name"].as_str());
        let answers = operation["responses"].as_object().expect("the operation's answers");
        parameters.map(str::to_owned).chain(answers.keys().cloned()).collect()
    };
    let has_tag = |path: &str| document["paths"][path]["get"]["responses"]["200"]["headers"]["ETag"].is_object();

    assert_eq!(
        names("/stock-counts/{key}", "get"),
        ["key", "200", "401", "403", "404", "429"]
    );
    assert_eq!(
        names("/stock-counts/{key}", "patch"),
        ["key", "200", "204", "401", "403", "404", "409", "422", "429"]
    );
    assert!(!has_tag("/stock-counts/{key}"));
    assert_eq!(
        names("/stock-levels/{key}", "get"),
        ["key", "If-None-Match", "200", "304", "401", "403", "404", "429"]
    );
    assert!(has_tag("/stock-levels/{key}"));
}
