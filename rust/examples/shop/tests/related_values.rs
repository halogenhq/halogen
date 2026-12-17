//! A plugin's field whose value names rows that belong to the record, as a media
//! collection names its files: an edit's check reads the record that the edit changes, a
//! test names the field by its path to upload for it, the View page shows the value in a
//! custom entry, and the edit page's version holds what the value versions alone.

use std::sync::atomic::{AtomicU64, Ordering};

use app::models::{Customer, CustomerPolicy, Order, User};
use app::policies::AdminPolicy;
use halogen::custom::{CustomEntry, CustomField};
use halogen::entries::Infolist;
use halogen::form::{
    Change, Check, FileRules, Form, Read, RelatedValue, Save, TextInput,
};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{EntryName, FieldPath};
use halogen::{AssetModule, CustomElements, Panel};
use halogen_react::React;
use laravel::db::{self, col, values};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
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
}

fn customers() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
            .resource::<ContactResource>()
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
async fn opened(app: &Application, staff: &User, customer: i64) -> Value {
    app.halogen()
        .edit::<ContactResource>(customer)
        .acting_as(staff)
        .await
        .assert_halogen()
        .prop("record.version")
        .cloned()
        .expect("the edit page's record has a version")
}

#[laravel::test(app = customers)]
async fn the_edit_pages_version_holds_what_a_related_value_versions(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let edit = app.halogen().edit_url::<ContactResource>(customer.id);
    let save = |name: &str, version: Value| {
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
