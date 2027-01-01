//! The Documents plugin conforms to the panel's plugin contract, and in a shop of its own it opens an order's invoice
//! over the page, keeps the file that the first opening makes, makes another version, emails it, joins the documents of
//! a selection and deletes what its retention passed. Spatie's fake records what would be printed. The tests run on
//! SQLite, or on the database that `DATABASE_URL` names.

use halogen::action::{Actions, BulkActions, DeleteAction};
use halogen::events::{ActionChange, ActionRan, BulkActionRan};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, assert_plugin_conforms, assert_write_event, plugin_app};
use halogen::{Cluster, Panel, Status, any_user};
use halogen_documents::spatie_pdf::testing::{FakeDriver, PdfFake};
use halogen_documents::spatie_pdf::{PdfBuilder, PdfFactory};
use halogen_documents::testing::{assert_document_kept, assert_document_sent};
use halogen_documents::{
    CheckUser, Document, DocumentDefinition, DocumentResource, DocumentSend, Documents, DocumentsUser, EmailDocument,
    EmailDocuments, EmailInput, EmailKeptDocument, EmailKeptInput, KeptDocument, KeyInput, OpenDocument, OpenDocuments,
    OpenKeptDocument, RemakeDocument, keep, kept_files, remake,
};
use halogen_react::React;
use laravel::Application;
use laravel::auth::{Access, Authenticatable};
use laravel::hash::PasswordHash;
use laravel::mail::{self, Attachment, Message};
use laravel::model::model;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use laravel::{event, lang, storage};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

laravel::db::migrations!(fn migrations = "tests/database/migrations");

/// An order of the shop, which prints as an invoice.
#[model]
pub struct Order {
    pub id: i64,
    pub number: String,
    pub customer: String,
    pub email: Option<String>,
    pub locale: Option<String>,
    pub total: i64,
}

/// A member of the staff: the first manages the documents, the second sees them, and the third works on orders alone.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Member {
    id: i64,
    name: String,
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

impl DocumentsUser for Member {
    fn can_view_documents(&self) -> bool {
        self.id <= 2
    }

    fn can_manage_documents(&self) -> bool {
        self.id == 1
    }
}

fn member(id: i64, name: &str) -> Member {
    Member {
        id,
        name: name.to_owned(),
    }
}

fn ada() -> Member {
    member(1, "Ada")
}

fn bao() -> Member {
    member(2, "Bao")
}

fn cam() -> Member {
    member(3, "Cam")
}

struct OrderPolicy;

impl OrderPolicy {
    fn view_any(_user: &Member) -> bool {
        true
    }

    fn view(_user: &Member, order: &Order) -> bool {
        !order.number.starts_with("SECRET")
    }

    fn create(_user: &Member) -> bool {
        true
    }

    fn update(_user: &Member, _order: &Order) -> bool {
        true
    }

    fn delete(_user: &Member, _order: &Order) -> bool {
        true
    }
}

struct Invoice;

impl Document for Invoice {
    const ID: &'static str = "invoice";
    type Model = Order;
    type User = Member;

    fn definition(document: DocumentDefinition<Order>) -> DocumentDefinition<Order> {
        document
            .label("Invoice")
            .plural_label("Invoices")
            .view("documents.invoice")
            .file_name_with(|order, _key| format!("Invoice {}", order.number))
            .locale_with(|order| order.locale.clone())
            .kept()
            .retention(365.days())
            .recipient_with(|order| order.email.clone())
            .mail_with(|order, invoice: Attachment| {
                Ok(Message::new()
                    .subject(format!("Invoice {}", order.number))
                    .text("It is attached.")
                    .attach(invoice))
            })
    }

    async fn authorize(user: &Member, order: &Order) -> laravel::Result<Access> {
        Ok(Access::from(OrderPolicy::view(user, order)))
    }

    async fn authorize_changes(user: &Member, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::from(user.id != cam().id))
    }

    async fn data(order: &Order, _key: &str) -> laravel::Result<Value> {
        let title = if lang::locale() == "vi" {
            "Hóa đơn"
        } else {
            "Invoice"
        };
        Ok(json!({
            "title": title,
            "number": order.number,
            "customer": order.customer,
            "total": order.total,
        }))
    }
}

/// An invoice that someone else makes again while it prints.
struct RivalInvoice;

impl Document for RivalInvoice {
    const ID: &'static str = Invoice::ID;
    type Model = Order;
    type User = Member;

    fn definition(document: DocumentDefinition<Order>) -> DocumentDefinition<Order> {
        document.view("documents.invoice").kept()
    }

    async fn authorize(user: &Member, order: &Order) -> laravel::Result<Access> {
        Invoice::authorize(user, order).await
    }

    async fn data(order: &Order, key: &str) -> laravel::Result<Value> {
        remake::<Invoice>(order, key).await?;
        Invoice::data(order, key).await
    }
}

/// A customer's statement of a month, which each opening makes again.
struct Statement;

impl Document for Statement {
    const ID: &'static str = "statement";
    type Model = Order;
    type User = Member;

    fn definition(document: DocumentDefinition<Order>) -> DocumentDefinition<Order> {
        document
            .plural_label("Statements")
            .view("documents.statement")
            .keys_with("Month", || {
                [("2026-12", "December 2026"), ("2026-11", "November 2026")]
                    .map(|(key, name)| (key.to_owned(), name.to_owned()))
                    .to_vec()
            })
    }

    async fn authorize(user: &Member, order: &Order) -> laravel::Result<Access> {
        Ok(Access::from(OrderPolicy::view(user, order)))
    }

    async fn data(order: &Order, key: &str) -> laravel::Result<Value> {
        Ok(json!({ "customer": order.customer, "month": key }))
    }
}

#[halogen::resource(model = Order, policy = OrderPolicy, user = Member, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
            .add::<OpenDocument<Invoice>>()
            .add::<EmailDocument<Invoice>>()
            .add::<RemakeDocument<Invoice>>()
            .add::<OpenDocument<Statement>>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions
            .add_collection::<OpenDocuments<Invoice>>()
            .add::<EmailDocuments<Invoice>>()
            .add_collection::<OpenDocuments<Statement>>()
    }
}

fn documents(fake: &PdfFake) -> Documents {
    Documents::default()
        .document::<Invoice>()
        .document::<Statement>()
        .pdf(PdfFactory::new(PdfBuilder::new(FakeDriver).fake(fake)))
}

fn create() -> Application {
    let fake = PdfFake::default();
    let panel = Panel::new(any_user::<Member>)
        .renderer::<React>()
        .plugin_with(documents(&fake))
        .resource::<OrderResource>();
    // The views of the test are the application's.
    let app = plugin_app(concat!(env!("CARGO_MANIFEST_DIR"), "/tests"), panel)
        .with_migrations(migrations())
        .with_services(|app| {
            app.instance(fake);
        });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
    .create()
}

async fn order(number: &str, customer: &str) -> laravel::Result<Order> {
    Order::create()
        .number(number.to_owned())
        .customer(customer.to_owned())
        .email(Some(format!("{}@example.com", customer.to_lowercase())))
        .total(1_500_000)
        .await
}

// What the activity log holds of an email.
fn emailed(to: &str) -> ActionChange {
    ActionChange::new("recipient", "Email address", Value::Null, to)
}

fn file(page: &AssertableHalogenPage) -> Value {
    page.page().flash.get("file").expect("the file").clone()
}

async fn open(app: &Application, order: &Order) -> AssertableHalogenPage {
    let panel = app.halogen::<Member>();
    panel
        .call_action::<OrderResource, OpenDocument<Invoice>>(order.id, KeyInput::default())
        .acting_as(&ada())
        .from(&panel.index_url::<OrderResource>())
        .follow_redirects()
        .await
        .assert_halogen()
}

struct Shop;

impl Cluster for Shop {
    const SLUG: &'static str = "shop";

    fn title() -> halogen::i18n::Label {
        "Shop".into()
    }
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Member, React>(documents(&PdfFake::default()));
    assert_plugin_conforms::<Member, React>(Documents::default().navigation_group("Administration"));
    assert_plugin_conforms::<Member, React>(Documents::default().cluster::<Shop>());
    assert_plugin_conforms::<CheckUser, React>(Documents::default());
}

#[test]
#[should_panic(expected = "two documents have the ID `invoice`")]
fn two_documents_never_share_an_id() {
    let _ = Documents::default().document::<Invoice>().document::<Invoice>();
}

#[laravel::test(app = create)]
async fn an_invoice_opens_over_the_page_and_stays_as_it_was_made(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let order = order("1001", "Linh").await?;

    let invoice = file(&open(&app, &order).await);
    assert_eq!(
        (invoice["name"].as_str(), invoice["viewer"].as_str()),
        (Some("Invoice 1001.pdf"), Some("pdf"))
    );
    app.get(invoice["url"].as_str().expect("its URL"))
        .acting_as(&ada())
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf");

    let first = assert_document_kept::<Invoice>(&order, "").await;
    assert_eq!((first.version, first.made_by.as_deref()), (1, Some("Ada")));
    open(&app, &order).await;
    assert_eq!(KeptDocument::query().count().await?, 1);

    let files = kept_files::<Order>(vec![order.id, 999]).await?;
    assert_eq!((files[&order.id].len(), files[&999].len()), (1, 0));
    Ok(())
}

#[laravel::test(app = create)]
async fn the_invoice_is_made_again_as_the_next_version_and_the_older_file_stays(
    app: Application,
) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let order = order("1001", "Linh").await?;
    keep::<Invoice>(&order, "").await?;
    let remake = || {
        app.halogen::<Member>()
            .call_action::<OrderResource, RemakeDocument<Invoice>>(order.id, KeyInput::default())
            .from("/admin/orders")
            .follow_redirects()
    };
    remake().acting_as(&cam()).await.assert_forbidden();
    remake()
        .acting_as(&ada())
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The document is made again.");
    assert_eq!(KeptDocument::query().count().await?, 2);
    assert_eq!(assert_document_kept::<Invoice>(&order, "").await.version, 2);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_invoice_that_two_users_make_again_at_once_gets_a_version_for_each(
    _app: Application,
) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let order = order("1001", "Linh").await?;
    keep::<Invoice>(&order, "").await?;
    assert_eq!(remake::<RivalInvoice>(&order, "").await?.version, 3);
    assert_eq!(KeptDocument::query().count().await?, 3);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_view_escapes_the_record_and_speaks_its_language(_app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let order = Order::create()
        .number("1001".to_owned())
        .customer("<script>alert(1)</script>".to_owned())
        .locale(Some("vi".to_owned()))
        .total(1_500_000)
        .await?;
    keep::<Invoice>(&order, "").await?;
    assert_eq!(lang::locale(), "en", "the request keeps its language");
    let fake = laravel::resolve::<PdfFake>().await?;
    fake.assert_view_is("documents.invoice");
    fake.assert_see(&["Hóa đơn 1001", "&lt;script&gt;"]);
    fake.assert_dont_see("<script>");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_statement_is_of_the_month_that_the_user_chose_and_is_kept_nowhere(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let order = order("1001", "Linh").await?;
    let panel = app.halogen::<Member>();
    let call = |key: &str| {
        panel
            .call_action::<OrderResource, OpenDocument<Statement>>(order.id, KeyInput { key: key.to_owned() })
            .acting_as(&ada())
            .from("/admin/orders")
    };
    let statement = file(&call("2026-11").follow_redirects().await.assert_halogen());
    assert_eq!(statement["name"], json!(format!("Statement {} 2026-11.pdf", order.id)));
    call("2025-01").await.assert_invalid(&["key"]);
    assert_eq!(KeptDocument::query().count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_documents_of_a_selection_open_in_one_file(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let orders = [order("1001", "Linh").await?, order("1002", "Minh").await?];
    let keys = orders.iter().map(|order| order.id).collect::<Vec<_>>();
    let page = app
        .halogen::<Member>()
        .call_bulk_collection_action::<OrderResource, OpenDocuments<Invoice>>(&keys, KeyInput::default())
        .acting_as(&ada())
        .from("/admin/orders")
        .follow_redirects()
        .await
        .assert_halogen();
    assert_eq!(file(&page)["name"], "Invoices.pdf");
    assert_eq!(KeptDocument::query().count().await?, 2);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_opens_no_document_of_a_record_that_they_may_not(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let secret = order("SECRET-1", "Linh").await?;
    app.halogen::<Member>()
        .call_action::<OrderResource, OpenDocument<Invoice>>(secret.id, KeyInput::default())
        .acting_as(&ada())
        .await
        .assert_forbidden();
    assert_eq!(KeptDocument::query().count().await?, 0);
    Ok(())
}

#[laravel::test(app = create)]
async fn an_email_carries_the_kept_invoice_and_is_remembered(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let emails = mail::fake();
    let events = event::fake().only::<ActionRan>();
    let order = order("1001", "Linh").await?;
    let input = EmailInput {
        key: String::new(),
        to: "accounts@example.com".to_owned(),
    };
    app.halogen::<Member>()
        .call_action::<OrderResource, EmailDocument<Invoice>>(order.id, input)
        .acting_as(&bao())
        .from("/admin/orders")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The email is on its way.");
    emails.assert_queued_to::<Message>("accounts@example.com");
    let send = assert_document_sent::<Invoice>(&order, "", "accounts@example.com").await;
    assert_eq!(send.sent_by.as_deref(), Some("Bao"));
    assert_write_event::<ActionRan>(&events, |event| {
        event.action_changes == [emailed("accounts@example.com")]
    });
    Ok(())
}

#[laravel::test(app = create)]
async fn a_selection_is_emailed_to_each_record_s_own_address(app: Application) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let emails = mail::fake();
    let events = event::fake().only::<BulkActionRan>();
    let linh = order("1001", "Linh").await?;
    let nobody = Order::create()
        .number("1002".to_owned())
        .customer("Walk-in".to_owned())
        .total(1)
        .await?;
    app.halogen::<Member>()
        .call_bulk_action::<OrderResource, EmailDocuments<Invoice>>([linh.id, nobody.id], KeyInput::default())
        .acting_as(&ada())
        .await
        .assert_redirect();
    emails.assert_queued_to::<Message>("linh@example.com");
    assert_eq!(DocumentSend::query().count().await?, 1);
    assert_write_event::<BulkActionRan>(&events, |event| event.action_changes == [emailed("linh@example.com")]);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_documents_page_lists_opens_emails_and_deletes_the_kept_files(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let emails = mail::fake();
    let order = order("1001", "Linh").await?;
    let invoice = keep::<Invoice>(&order, "").await?;
    let panel = app.halogen::<Member>();

    panel
        .index::<DocumentResource<Member>>()
        .acting_as(&cam())
        .await
        .assert_forbidden();
    panel
        .index::<DocumentResource<Member>>()
        .acting_as(&bao())
        .await
        .assert_halogen()
        .equals("records.total", 1)
        .equals("records.data.0.name", "Invoice 1001.pdf")
        .equals("records.data.0.label", "Invoice")
        .equals("records.data.0.record", "1001");
    for (range, total) in [("today", 1), ("yesterday", 0)] {
        let list = panel.index_url::<DocumentResource<Member>>();
        app.get(format!("{list}?filter[made_at]={range}"))
            .acting_as(&bao())
            .await
            .assert_halogen()
            .equals("records.total", total);
    }

    let opened = panel
        .call_action::<DocumentResource<Member>, OpenKeptDocument<Member>>(invoice.id, ())
        .acting_as(&bao())
        .from("/admin/generated-documents")
        .follow_redirects()
        .await
        .assert_halogen();
    assert_eq!(file(&opened)["name"], "Invoice 1001.pdf");

    let email = || {
        let input = EmailKeptInput {
            to: "accounts@example.com".to_owned(),
        };
        panel
            .call_action::<DocumentResource<Member>, EmailKeptDocument<Member>>(invoice.id, input)
            .from("/admin/generated-documents")
            .follow_redirects()
    };
    email().acting_as(&bao()).await.assert_forbidden();
    email()
        .acting_as(&ada())
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The email is on its way.");
    emails.assert_queued_to::<Message>("accounts@example.com");
    Order::query().filter(Order::id.eq(order.id)).delete().await?;
    email()
        .acting_as(&ada())
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The record no longer exists.");

    let delete = || panel.call_action::<DocumentResource<Member>, DeleteAction>(invoice.id, ());
    delete().acting_as(&bao()).await.assert_forbidden();
    delete().acting_as(&ada()).await.assert_redirect();
    assert_eq!(KeptDocument::query().count().await?, 0);
    assert!(!local.exists(&invoice.path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_prune_deletes_the_files_past_their_retention(app: Application) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let order = order("1001", "Linh").await?;
    let invoice = keep::<Invoice>(&order, "").await?;
    app.travel(364.days());
    app.command("halogen:prune").await.assert_successful();
    assert_eq!(KeptDocument::query().count().await?, 1);
    app.travel(2.days());
    app.command("halogen:prune").await.assert_successful();
    assert_eq!(KeptDocument::query().count().await?, 0);
    assert!(!local.exists(&invoice.path).await?);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_plugin_brings_its_vietnamese(app: Application) -> laravel::Result<()> {
    app.scope(async || {
        lang::set_locale("vi");
        assert_eq!(lang::get!("No documents"), "Chưa có tài liệu");
        Ok(())
    })
    .await
}
