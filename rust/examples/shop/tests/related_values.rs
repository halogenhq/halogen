//! A plugin's field whose value names rows that belong to the record, as a media
//! collection names its files: an edit's check reads the record that the edit changes, a
//! test names the field by its path to upload for it, the View page shows the value in a
//! custom entry, and the edit page's version holds what the value versions alone. A
//! checkbox list over a value offers its options for each record and user, and its save
//! keeps to them in the record's transaction. A supplier's stores go through a create, an
//! edit, a conflict, an undo and an import, each with its change in the write's event.

use std::sync::atomic::{AtomicU64, Ordering};

use app::models::{
    AccessToken, Customer, CustomerPolicy, DatabaseNotification, Order, Product, Store,
    Supplier, Tag, User,
};
use app::policies::AdminPolicy;
use halogen::action::Actions;
use halogen::ai::Scope;
use halogen::api::{Api, ApiAccess};
use halogen::custom::{CustomEntry, CustomField};
use halogen::entries::Infolist;
use halogen::events::{RecordCreated, RecordUpdated};
use halogen::form::{
    Change, Check, CheckboxList, FileRules, Form, Offer, Read, RelatedOption,
    RelatedOptions, RelatedValue, Save, TextInput, Toggle, Upload,
};
use halogen::import::{ImportAction, ImportColumn};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{
    EntryName, FieldPath, ImportMapping, ImportOutcome, assert_write_event,
};
use halogen::{
    Action, ActionDefinition, ActionResult, AssetModule, CustomElements, Input, Panel,
    Status,
};
use halogen_react::React;
use laravel::auth::Access;
use laravel::db::{self, Json, col, values};
use laravel::event;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::stream::TryStreamExt;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The field of the order that a customer pins, by its key.
struct OrderPicker;

impl CustomField for OrderPicker {
    const COMPONENT: &'static str = "OrderPicker";
    type Props = ();
    type Value = i64;
}

/// The View page's card of the order that a customer pins.
struct PinnedOrderCard;

impl CustomEntry for PinnedOrderCard {
    const COMPONENT: &'static str = "PinnedOrderCard";
    type Props = ();
    type Value = i64;
}

/// The order that a customer pins, which a plugin's table would hold: one of their own,
/// their first until they pin another.
struct PinnedOrder;

impl RelatedValue<Customer> for PinnedOrder {
    type Value = Option<i64>;

    async fn load(
        &self,
        customers: &[&Customer],
        _read: &Read,
    ) -> laravel::Result<Vec<Option<i64>>> {
        let mut pinned = Vec::with_capacity(customers.len());
        for customer in customers {
            let first = Order::query()
                .filter(Order::customer_id.eq(customer.id))
                .order_by(Order::id.asc())
                .first()
                .await?;
            pinned.push(first.map(|order| order.id));
        }
        Ok(pinned)
    }

    async fn check(
        &self,
        customer: Option<&Customer>,
        order: &Option<i64>,
        check: &Check<'_>,
    ) -> laravel::Result<()> {
        let Some(order) = *order else {
            return Ok(());
        };
        let theirs = match customer {
            Some(customer) => Order::query()
                .find(order)
                .await?
                .is_some_and(|order| order.customer_id == customer.id),
            None => false,
        };
        if theirs {
            return Ok(());
        }
        Err(InvalidInput::new()
            .with(check.field(), "Pin one of the customer's own orders.")
            .into())
    }

    async fn save(
        &self,
        _customer: &Customer,
        _order: Option<i64>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}

/// The field of a customer's scanned receipts, which it uploads.
struct ReceiptsInput;

impl CustomField for ReceiptsInput {
    const COMPONENT: &'static str = "ReceiptsInput";
    type Props = ();
    type Value = Vec<String>;
}

/// A customer's scanned receipts, each named in the value by its upload's token.
struct Receipts;

impl RelatedValue<Customer> for Receipts {
    type Value = Vec<String>;

    async fn load(
        &self,
        customers: &[&Customer],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        Ok(vec![Vec::new(); customers.len()])
    }

    async fn check(
        &self,
        _customer: Option<&Customer>,
        tokens: &Vec<String>,
        check: &Check<'_>,
    ) -> laravel::Result<()> {
        let mut invalid = InvalidInput::new();
        for (place, token) in tokens.iter().enumerate() {
            if check.upload(token).await?.is_none() {
                invalid.add(
                    format!("{}.{place}", check.field()),
                    "Upload the receipt again.",
                );
            }
        }
        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid.into())
        }
    }

    async fn save(
        &self,
        _customer: &Customer,
        tokens: Vec<String>,
        save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        for token in &tokens {
            save.upload(token).await?;
        }
        Ok(None)
    }
}

/// The field of a customer's phone card, which a plugin draws.
struct PhoneCardField;

impl CustomField for PhoneCardField {
    const COMPONENT: &'static str = "PhoneCard";
    type Props = ();
    type Value = Value;
}

static SIGNATURES: AtomicU64 = AtomicU64::new(0);

/// A customer's phone with a link to call it, which each read signs again, as a media
/// collection's URLs are.
struct PhoneCards;

impl RelatedValue<Customer> for PhoneCards {
    type Value = Value;

    async fn load(
        &self,
        customers: &[&Customer],
        _read: &Read,
    ) -> laravel::Result<Vec<Value>> {
        Ok(customers
            .iter()
            .map(|customer| {
                let signature = SIGNATURES.fetch_add(1, Ordering::Relaxed);
                json!({
                    "phone": customer.phone,
                    "link": format!("/phones/{}?signature={signature}", customer.id),
                })
            })
            .collect())
    }

    fn version(&self, card: &Value) -> Value {
        card["phone"].clone()
    }

    async fn save(
        &self,
        _customer: &Customer,
        _card: Value,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        Ok(None)
    }
}

#[halogen::resource(model = Customer, policy = CustomerPolicy, user = User, slug = "cardholders")]
impl halogen::ResourceHooks for ContactResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required(),
            PhoneCardField::related("phone_card", (), PhoneCards),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

#[halogen::resource(model = Customer, policy = CustomerPolicy, user = User)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required(),
            OrderPicker::related("pinned_order", (), PinnedOrder),
            ReceiptsInput::related("receipts", (), Receipts)
                .uploads(FileRules::new().image()),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }

    fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
        infolist.components((PinnedOrderCard::related::<PinnedOrder, _>(
            "pinned_order",
            (),
        ),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<FileReceipts>()
    }

    fn api() -> ApiAccess<Self> {
        ApiAccess::read().action::<FileReceipts>()
    }
}

/// Files the receipts that the modal of a customer's action uploads, unless the month is
/// closed.
#[derive(Action)]
struct FileReceipts;

#[derive(Input, Serialize, Deserialize)]
struct FileReceiptsInput {
    receipts: Json<Vec<String>>,
    closed: bool,
}

impl Action for FileReceipts {
    type Model = Customer;
    type User = User;
    type Input = FileReceiptsInput;

    fn definition(
        definition: ActionDefinition<Customer, FileReceiptsInput>,
    ) -> ActionDefinition<Customer, FileReceiptsInput> {
        definition.schema((
            ActionReceiptsInput::new(FileReceiptsInput::receipts, ())
                .uploads(FileRules::new().image())
                .required(),
            Toggle::new(FileReceiptsInput::closed),
        ))
    }

    async fn authorize(_user: &User, _customer: &Customer) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        customer: &mut Customer,
        _user: &User,
        input: FileReceiptsInput,
    ) -> laravel::Result<ActionResult> {
        for token in &input.receipts.0 {
            let receipt = Upload::take(token).await?;
            storage::disk("local")?
                .write_stream(
                    &format!("receipts/{}/{}", customer.id, receipt.name()),
                    receipt.read().await?.stream,
                )
                .await?;
        }
        if input.closed {
            return Err(InvalidInput::new()
                .with("closed", "Open the month first.")
                .into());
        }
        Ok(ActionResult::success("Receipts filed."))
    }
}

/// The field of the receipts that an action files.
struct ActionReceiptsInput;

impl CustomField for ActionReceiptsInput {
    const COMPONENT: &'static str = "ReceiptsInput";
    type Props = ();
    type Value = Json<Vec<String>>;
}

/// A product's labels, the slugs of its tags in the catalog's `product_tag` rows, which a
/// plugin's table would hold: only an admin puts a product on sale.
struct Labels;

impl RelatedValue<Product> for Labels {
    type Value = Vec<String>;

    const OPTIONS: bool = true;

    async fn load(
        &self,
        products: &[&Product],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        let mut labels = Vec::with_capacity(products.len());
        for product in products {
            let tags = product
                .tags()
                .query()
                .order_by(Tag::slug.asc())
                .get()
                .await?;
            labels.push(tags.into_iter().map(|tag| tag.slug).collect());
        }
        Ok(labels)
    }

    async fn options(
        &self,
        _product: Option<&Product>,
        offer: &Offer<'_>,
    ) -> laravel::Result<RelatedOptions> {
        let admin = offer.user::<User>().is_some_and(User::is_admin);
        let tags = Tag::query().order_by(Tag::name.asc()).get().await?;
        let labels = tags.into_iter().map(|tag| {
            let label = RelatedOption::new(&tag.slug, tag.name).description(&tag.slug);
            if tag.slug == "sale" && !admin {
                label.disabled()
            } else {
                label
            }
        });
        Ok(RelatedOptions::new().group("Tags", labels))
    }

    async fn save(
        &self,
        product: &Product,
        labels: Vec<String>,
        _save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let tags = Tag::query()
            .filter(Tag::slug.is_in(labels.clone()))
            .get()
            .await?;
        product
            .tags()
            .sync(tags.iter().map(|tag| tag.id).collect::<Vec<_>>())
            .await?;
        // A save that a later part of the record's write refuses, as a fragile label is.
        if labels.iter().any(|label| label == "fragile") {
            return Err(InvalidInput::new()
                .with("labels", "Pack it before labelling it fragile.")
                .into());
        }
        Ok(None)
    }
}

/// Everyone on the team labels the products.
pub struct LabellingPolicy;

impl LabellingPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _product: &Product) -> bool {
        true
    }

    pub fn delete(_user: &User, _product: &Product) -> bool {
        false
    }
}

#[halogen::resource(
    model = Product,
    policy = LabellingPolicy,
    user = User,
    slug = "labelled-products"
)]
impl halogen::ResourceHooks for LabelledProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            CheckboxList::related("labels", Labels).searchable(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name),))
    }
}

/// The field of the stores that a supplier delivers to, by their slugs.
struct StoresInput;

impl CustomField for StoresInput {
    const COMPONENT: &'static str = "StoresInput";
    type Props = ();
    type Value = Vec<String>;
}

/// The stores that a supplier delivers to, by their slugs, in the `store_supplier` rows,
/// which a plugin's table would hold. An import's cell names them, one after another.
struct Deliveries;

impl RelatedValue<Supplier> for Deliveries {
    type Value = Vec<String>;

    const IMPORTS: bool = true;

    async fn load(
        &self,
        suppliers: &[&Supplier],
        _read: &Read,
    ) -> laravel::Result<Vec<Vec<String>>> {
        let mut deliveries = Vec::with_capacity(suppliers.len());
        for supplier in suppliers {
            deliveries.push(delivered(supplier).await?);
        }
        Ok(deliveries)
    }

    async fn check(
        &self,
        _supplier: Option<&Supplier>,
        slugs: &Vec<String>,
        check: &Check<'_>,
    ) -> laravel::Result<()> {
        let mut invalid = InvalidInput::new();
        for (place, slug) in slugs.iter().enumerate() {
            if Store::query()
                .filter(Store::slug.eq(slug))
                .first()
                .await?
                .is_none()
            {
                invalid.add(
                    format!("{}.{place}", check.field()),
                    "Pick one of the stores.",
                );
            }
        }
        if invalid.is_empty() {
            Ok(())
        } else {
            Err(invalid.into())
        }
    }

    async fn save(
        &self,
        supplier: &Supplier,
        slugs: Vec<String>,
        save: &Save<'_>,
    ) -> laravel::Result<Option<Change>> {
        let old = if save.created() {
            None
        } else {
            Some(delivered(supplier).await?)
        };
        let stores = Store::query()
            .filter(Store::slug.is_in(slugs))
            .get()
            .await?;
        supplier
            .stores()
            .sync(stores.iter().map(|store| store.id).collect::<Vec<_>>())
            .await?;
        let new = delivered(supplier).await?;
        if old.as_ref() == Some(&new) {
            return Ok(None);
        }
        Change::new(old, new).map(Some)
    }

    async fn import(
        &self,
        cell: &str,
        _check: &Check<'_>,
    ) -> laravel::Result<Vec<String>> {
        Ok(cell.split(", ").map(str::to_owned).collect())
    }
}

/// The slugs of the stores that the supplier delivers to, in their order.
async fn delivered(supplier: &Supplier) -> laravel::Result<Vec<String>> {
    let stores = supplier
        .stores()
        .query()
        .order_by(Store::slug.asc())
        .get()
        .await?;
    Ok(stores.into_iter().map(|store| store.slug).collect())
}

/// Everyone on the team keeps the suppliers.
pub struct DeliveryPolicy;

impl DeliveryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _supplier: &Supplier) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _supplier: &Supplier) -> bool {
        true
    }

    pub fn delete(_user: &User, _supplier: &Supplier) -> bool {
        false
    }
}

#[halogen::resource(model = Supplier, policy = DeliveryPolicy, user = User, slug = "deliveries")]
impl halogen::ResourceHooks for DeliveryResource {
    fn form(form: Form<Supplier>) -> Form<Supplier> {
        form.components((
            TextInput::new(Supplier::name).required(),
            TextInput::new(Supplier::email).required(),
            StoresInput::related("stores", (), Deliveries),
        ))
    }

    fn table(table: Table<Supplier>) -> Table<Supplier> {
        table.columns((TextColumn::new(Supplier::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<Rebrand>()
    }

    fn import(action: ImportAction<Supplier>) -> ImportAction<Supplier> {
        action.columns([
            ImportColumn::new(Supplier::name),
            ImportColumn::new(Supplier::email),
            ImportColumn::related_value("stores"),
        ])
    }
}

/// Puts "Ltd" after the supplier's name, which the toast's "Undo" takes back.
#[derive(Action)]
struct Rebrand;

impl Action for Rebrand {
    type Model = Supplier;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Supplier, ()>,
    ) -> ActionDefinition<Supplier, ()> {
        definition.undoable()
    }

    async fn authorize(_user: &User, _supplier: &Supplier) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        supplier: &mut Supplier,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let name = format!("{} Ltd", supplier.name);
        supplier.update().name(name).await?;
        Ok(ActionResult::success("Rebranded."))
    }
}

fn customers() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
            .resource::<ContactResource>()
            .resource::<LabelledProductResource>()
            .resource::<DeliveryResource>()
            .access_tokens::<AccessToken>()
            .api(Api::new())
            .database_notifications::<DatabaseNotification>()
            .asset_module(
                AssetModule::embedded(
                    CustomElements,
                    "fixtures",
                    laravel::embed!("tests/fixtures/elements"),
                    "elements.js",
                )
                .components([
                    "OrderPicker",
                    "ReceiptsInput",
                    "PinnedOrderCard",
                    "PhoneCard",
                    "StoresInput",
                ]),
            ),
    )
}

#[laravel::test(app = customers)]
async fn an_edits_check_reads_the_record_that_the_edit_changes(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let theirs = Order::factory().create().await?;
    let pinning = |order: i64| json!({ "name": "Ada", "pinned_order": order });

    app.halogen()
        .update_raw::<CustomerResource>(order.customer_id, pinning(theirs.id))
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[(
            "pinned_order",
            "Pin one of the customer's own orders.",
        )]);
    app.halogen()
        .update_raw::<CustomerResource>(order.customer_id, pinning(theirs.id))
        .precognitive()
        .acting_as(&staff)
        .await
        .assert_header("precognition", "true")
        .assert_status(422)
        .assert_invalid(&["pinned_order"]);
    app.halogen()
        .update_raw::<CustomerResource>(order.customer_id, pinning(order.id))
        .precognitive()
        .acting_as(&staff)
        .await
        .assert_successful_precognition();
    app.halogen()
        .update_raw::<CustomerResource>(order.customer_id, pinning(order.id))
        .acting_as(&staff)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test(app = customers)]
async fn a_related_values_field_takes_its_uploads_by_its_path(
    app: Application,
) -> laravel::Result<()> {
    let _local = storage::fake("local")?;
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let receipts = FieldPath::related_value("receipts");

    app.halogen()
        .edit::<CustomerResource>(customer.id)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<CustomerResource>()
        .assert_form_field_exists(receipts.clone())
        .assert_form_field_exists(FieldPath::related_value("pinned_order"));
    let uploaded = app
        .halogen()
        .edit_upload::<CustomerResource>(
            customer.id,
            receipts,
            Attachment::fake_image("receipt.png", 64, 48),
        )
        .acting_as(&staff)
        .await;
    let token = uploaded.assert_upload_token();

    let saving = |token: &str| json!({ "name": "Ada", "receipts": [token] });
    app.halogen()
        .update_raw::<CustomerResource>(customer.id, saving("another session's"))
        .acting_as(&staff)
        .with_cookies_from(&uploaded)
        .await
        .assert_unprocessable()
        .assert_invalid(&["receipts.0"]);
    app.halogen()
        .update_raw::<CustomerResource>(customer.id, saving(&token))
        .acting_as(&staff)
        .with_cookies_from(&uploaded)
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test(app = customers)]
async fn an_action_takes_the_files_of_its_modals_custom_field(
    app: Application,
) -> laravel::Result<()> {
    let local = storage::fake("local")?;
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let uploaded = app
        .halogen()
        .action_upload::<CustomerResource, FileReceipts>(
            customer.id,
            FileReceiptsInput::receipts,
            Attachment::fake_image("receipt.png", 64, 48),
        )
        .acting_as(&staff)
        .await;
    let filing = |token: &str, closed: bool| {
        app.halogen()
            .call_action::<CustomerResource, FileReceipts>(
                customer.id,
                FileReceiptsInput {
                    receipts: Json(vec![token.to_owned()]),
                    closed,
                },
            )
            .acting_as(&staff)
            .with_cookies_from(&uploaded)
    };

    filing("another session's", false)
        .await
        .assert_unprocessable()
        .assert_invalid(&["receipts"]);
    filing(&uploaded.assert_upload_token(), true)
        .await
        .assert_unprocessable()
        .assert_invalid(&["closed"]);
    let waiting: Vec<String> = local.all_files("halogen-tmp").try_collect().await?;
    assert_eq!(waiting.len(), 1, "a run that fails leaves the upload");

    filing(&uploaded.assert_upload_token(), false)
        .await
        .assert_redirect();
    let waiting: Vec<String> = local.all_files("halogen-tmp").try_collect().await?;
    assert!(waiting.is_empty(), "the run took the upload: {waiting:?}");
    local
        .assert_exists(&format!("receipts/{}/receipt.png", customer.id))
        .await;
    Ok(())
}

#[laravel::test(app = customers)]
async fn no_program_runs_an_action_whose_custom_field_requires_a_file(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let customer = Customer::factory().create().await?;
    for input in [
        json!({}),
        json!({ "receipts": ["a token"], "closed": false }),
    ] {
        app.halogen()
            .api(&admin)
            .scopes([Scope::Actions])
            .action::<FileReceipts>(json!({
                "selection": { "keys": [customer.id.to_string()] },
                "input": input,
            }))
            .await
            .assert_problem_status(406);
    }
    Ok(())
}

#[laravel::test(app = customers)]
async fn a_custom_entry_shows_what_a_related_values_field_loads(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .show::<CustomerResource>(order.customer_id)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .resource::<CustomerResource>()
        .assert_infolist_entry_exists(EntryName::related_value("pinned_order"))
        .assert_infolist_entry_state(EntryName::related_value("pinned_order"), order.id);
    Ok(())
}

/// The version that the contact's edit page opens with.
async fn opened(app: &Application, staff: &User, customer: i64) -> String {
    app.halogen()
        .edit::<ContactResource>(customer)
        .acting_as(staff)
        .await
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the edit page's record has a version")
}

#[laravel::test(app = customers)]
async fn the_edit_pages_version_holds_what_a_related_value_versions(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let edit = app.halogen().edit_url::<ContactResource>(customer.id);
    let save = |name: &str, version: String| {
        FormData::new().set(Customer::name, name).version(version)
    };

    // The save reads the card again, with a link that it signs again.
    let version = opened(&app, &staff, customer.id).await;
    app.halogen()
        .update::<ContactResource>(customer.id, save("Ada", version))
        .acting_as(&staff)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .missing_flash("conflict");

    let version = opened(&app, &staff, customer.id).await;
    db::table("customers")
        .filter(col("id").eq(customer.id))
        .update(values! { phone: "+1 555 0100" })
        .await?;
    app.halogen()
        .update::<ContactResource>(customer.id, save("Bea", version))
        .acting_as(&staff)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.phone_card.phone", "+1 555 0100");
    assert_eq!(Customer::find_or_fail(customer.id).await?.name, "Ada");
    Ok(())
}

/// The slugs of the product's tags, as its rows hold them.
async fn held(product: &Product) -> laravel::Result<Vec<String>> {
    let tags = product
        .tags()
        .query()
        .order_by(Tag::slug.asc())
        .get()
        .await?;
    Ok(tags.into_iter().map(|tag| tag.slug).collect())
}

/// The product and the tags that label it: a gift, on sale.
async fn labelled() -> laravel::Result<Product> {
    for (name, slug) in [
        ("Gift", "gift"),
        ("On sale", "sale"),
        ("Fragile", "fragile"),
    ] {
        create!(Tag::factory() { name: name, slug: slug }).await?;
    }
    let product =
        create!(Product::factory() { name: "Aria Wireless Headphones" }).await?;
    let sale = Tag::query()
        .filter(Tag::slug.eq("sale"))
        .first_or_fail()
        .await?;
    product.tags().attach([sale.id]).await?;
    Ok(product)
}

#[laravel::test(app = customers)]
async fn a_related_checkbox_lists_options_are_the_records_for_its_user(
    app: Application,
) -> laravel::Result<()> {
    let (admin, staff) = (
        User::factory().create().await?,
        User::factory().staff().create().await?,
    );
    let product = labelled().await?;
    let options = |user: &User| {
        app.get(format!(
            "/admin/labelled-products/fields/labels/options?record={}",
            product.slug
        ))
        .acting_as(user)
    };
    let tag = |slug: &str, name: &str| json!({ "value": slug, "label": name, "description": slug });
    options(&staff).await.assert_ok().assert_exact_json(json!({
        "optionGroups": [{ "label": "Tags", "options": [
            tag("fragile", "Fragile"),
            tag("gift", "Gift"),
            tag("sale", "On sale"),
        ] }],
        "disabledOptions": ["sale"],
    }));
    options(&admin)
        .await
        .assert_ok()
        .assert_json_missing_path("disabledOptions");
    app.get("/admin/labelled-products/fields/labels/options?record=gone")
        .acting_as(&staff)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = customers)]
async fn a_related_checkbox_lists_save_keeps_to_its_options_in_the_records_transaction(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let product = labelled().await?;
    let save = |labels: &[&str]| {
        app.halogen()
            .update_raw::<LabelledProductResource>(
                &product.slug,
                json!({ "name": "Aria Headphones", "labels": labels }),
            )
            .acting_as(&staff)
    };

    // On sale stays, though the staff member may not put a product on sale.
    save(&["sale", "gift"]).await.assert_redirect();
    assert_eq!(held(&product).await?, ["gift", "sale"]);
    save(&["gift", "unknown"])
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("labels", "The selected labels is invalid.")]);
    // Leaving a disabled label out reaches the value's save, which drops it.
    save(&["gift"]).await.assert_redirect();
    assert_eq!(held(&product).await?, ["gift"]);
    save(&["gift", "sale"])
        .await
        .assert_unprocessable()
        .assert_invalid(&["labels"]);
    save(&["gift", "fragile"])
        .await
        .assert_unprocessable()
        .assert_invalid_messages(&[("labels", "Pack it before labelling it fragile.")]);
    assert_eq!(
        held(&product).await?,
        ["gift"],
        "the refused save wrote no row"
    );
    assert_eq!(
        Product::find_or_fail(product.id).await?.name,
        "Aria Headphones",
        "nor the record"
    );
    Ok(())
}

/// The stores that the deliveries' stale saves and imports name: Hanoi, Saigon and Da Nang.
async fn stores() -> laravel::Result<()> {
    for (name, slug) in [
        ("Hanoi", "hanoi"),
        ("Saigon", "saigon"),
        ("Da Nang", "danang"),
    ] {
        create!(Store::factory() { name: name, slug: slug }).await?;
    }
    Ok(())
}

/// The version that the supplier's edit page opens with.
async fn opened_delivery(app: &Application, staff: &User, supplier: i64) -> String {
    app.halogen()
        .edit::<DeliveryResource>(supplier)
        .acting_as(staff)
        .await
        .assert_halogen()
        .prop("record.$version")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .expect("the edit page's record has a version")
}

#[laravel::test(app = customers)]
async fn a_related_value_goes_through_every_write_of_its_record(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    stores().await?;
    // The undo collects a run's changes from its own event, which runs its listeners.
    let events = event::fake()
        .only::<RecordCreated>()
        .only::<RecordUpdated>();

    app.halogen()
        .store_raw::<DeliveryResource>(json!({
            "name": "Acme Parts",
            "email": "parts@example.com",
            "stores": ["saigon", "hanoi"],
        }))
        .acting_as(&staff)
        .await
        .assert_redirect();
    let supplier = Supplier::query()
        .filter(Supplier::email.eq("parts@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(delivered(&supplier).await?, ["hanoi", "saigon"]);
    assert_write_event::<RecordCreated>(&events, |event| {
        event.changes.iter().any(|change| {
            change.field == "stores"
                && change.old == Value::Null
                && change.new == json!(["hanoi", "saigon"])
        })
    });

    let edit = app.halogen().edit_url::<DeliveryResource>(supplier.id);
    let save = |stores: &[&str]| {
        json!({
            "name": "Acme Parts",
            "email": "parts@example.com",
            "stores": stores,
        })
    };
    let version = opened_delivery(&app, &staff, supplier.id).await;
    app.halogen()
        .versions([(supplier.id, version.as_str())])
        .update_raw::<DeliveryResource>(supplier.id, save(&["danang"]))
        .acting_as(&staff)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .missing_flash("conflict");
    assert_eq!(delivered(&supplier).await?, ["danang"]);
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.changes.iter().any(|change| {
            change.field == "stores"
                && change.old == json!(["hanoi", "saigon"])
                && change.new == json!(["danang"])
        })
    });

    // The page opened before that save holds the stores that it overtook.
    app.halogen()
        .versions([(supplier.id, version)])
        .update_raw::<DeliveryResource>(supplier.id, save(&["hanoi"]))
        .acting_as(&staff)
        .from(&edit)
        .follow_redirects()
        .await
        .assert_halogen()
        .flash("conflict.theirs.stores", json!(["danang"]));
    assert_eq!(delivered(&supplier).await?, ["danang"]);

    // An undo of a run that changed the name alone puts the name back, and keeps the stores.
    let undo = app
        .halogen()
        .call_action::<DeliveryResource, Rebrand>(supplier.id, ())
        .acting_as(&staff)
        .from("/admin/deliveries")
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    app.halogen::<User>()
        .undo(&undo)
        .acting_as(&staff)
        .from("/admin/deliveries")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "Change undone");
    assert_eq!(
        Supplier::find_or_fail(supplier.id).await?.name,
        "Acme Parts"
    );
    assert_eq!(delivered(&supplier).await?, ["danang"]);

    let imported = app
        .halogen()
        .import_row::<DeliveryResource>(
            &staff,
            [
                ("Name", "Mekong Freight"),
                ("Email", "freight@example.com"),
                ("Stores", "danang, saigon"),
            ],
            ImportMapping::new(),
        )
        .await?;
    assert_eq!(imported, ImportOutcome::Imported);
    let freight = Supplier::query()
        .filter(Supplier::email.eq("freight@example.com"))
        .first_or_fail()
        .await?;
    assert_eq!(delivered(&freight).await?, ["danang", "saigon"]);
    let refused = app
        .halogen()
        .import_row::<DeliveryResource>(
            &staff,
            [
                ("Name", "Delta Goods"),
                ("Email", "delta@example.com"),
                ("Stores", "hue"),
            ],
            ImportMapping::new(),
        )
        .await?;
    assert_eq!(
        refused,
        ImportOutcome::Failed("Pick one of the stores.".into())
    );
    Ok(())
}
