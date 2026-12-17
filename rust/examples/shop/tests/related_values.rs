//! A plugin's field whose value names rows that belong to the record, as a media
//! collection names its files: an edit's check reads the record that the edit changes.

use app::models::{Customer, CustomerPolicy, Order, User};
use app::policies::AdminPolicy;
use halogen::custom::CustomField;
use halogen::form::{Change, Check, Form, Read, RelatedValue, Save, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{AssetModule, CustomElements, Panel};
use halogen_react::React;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;
use serde_json::json;

/// The field of the order that a customer pins, by its key.
struct OrderPicker;

impl CustomField for OrderPicker {
    const COMPONENT: &'static str = "OrderPicker";
    type Props = ();
    type Value = i64;
}

/// The order that a customer pins, which a plugin's table would hold: one of their own.
struct PinnedOrder;

impl RelatedValue<Customer> for PinnedOrder {
    type Value = Option<i64>;

    async fn load(
        &self,
        customers: &[&Customer],
        _read: &Read,
    ) -> laravel::Result<Vec<Option<i64>>> {
        Ok(vec![None; customers.len()])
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

#[halogen::resource(model = Customer, policy = CustomerPolicy, user = User)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required(),
            OrderPicker::related("pinned_order", (), PinnedOrder),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

fn customers() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
            .asset_module(
                AssetModule::new(CustomElements, "/build/fixtures/elements.js")
                    .components(["OrderPicker"]),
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
