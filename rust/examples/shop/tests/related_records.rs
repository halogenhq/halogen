//! A form that edits a related record in a layout: an order with its customer, which it
//! belongs to, and a buyer with the one order that they have.

use app::models::{self, Customer, CustomerPolicy, Order, OrderPolicy, User};
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen::form::{DateTimePicker, Fieldset, Form, Group, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::auth::policy;
use laravel::model::{HasOne, create, model};
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).required().unique(),
            TextInput::new(Order::total).required(),
            TextInput::new(Order::shipping_country).required(),
            DateTimePicker::new(Order::placed_at).required(),
            Group::belongs_to(Order::customer).schema(|customer: Form<Customer>| {
                customer.columns(2).components((
                    TextInput::new(Customer::name).required(),
                    TextInput::new(Customer::email).email().required().unique(),
                    TextInput::new(Customer::phone).tel(),
                    TextInput::new(Customer::country).required(),
                ))
            }),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }
}

#[halogen::resource(model = Customer, policy = CustomerPolicy)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

#[halogen::resource(model = Customer, policy = SeenCustomerPolicy)]
impl halogen::ResourceHooks for SeenCustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

#[halogen::resource(model = Customer, policy = UnseenCustomerPolicy)]
impl halogen::ResourceHooks for UnseenCustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }
}

/// Customers whom nobody changes.
struct SeenCustomerPolicy;

#[policy]
impl SeenCustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _customer: &Customer) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        false
    }

    pub fn delete(_user: &User, _customer: &Customer) -> bool {
        false
    }
}

/// Customers whom nobody sees.
struct UnseenCustomerPolicy;

#[policy]
impl UnseenCustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn view(_user: &User, _customer: &Customer) -> bool {
        false
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        false
    }

    pub fn delete(_user: &User, _customer: &Customer) -> bool {
        false
    }
}

/// A customer with the one order that a `#[has_one]` relates.
#[model(table = "customers")]
pub struct Buyer {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_one(foreign_key = "customer_id")]
    pub purchase: HasOne<Option<Purchase>>,
}

#[model(table = "orders")]
pub struct Purchase {
    pub id: i64,
    pub customer_id: i64,
    pub number: String,
    pub total: Decimal,
    pub shipping_country: String,
    pub placed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

struct BuyerPolicy;

#[policy]
impl BuyerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        false
    }

    pub fn update(_user: &User, _buyer: &Buyer) -> bool {
        true
    }

    pub fn delete(_user: &User, _buyer: &Buyer) -> bool {
        false
    }
}

struct PurchasePolicy;

#[policy]
impl PurchasePolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _purchase: &Purchase) -> bool {
        true
    }

    pub fn delete(_user: &User, _purchase: &Purchase) -> bool {
        false
    }
}

#[halogen::resource(model = Buyer, policy = BuyerPolicy)]
impl halogen::ResourceHooks for BuyerResource {
    fn form(form: Form<Buyer>) -> Form<Buyer> {
        form.components((
            TextInput::new(Buyer::name).required(),
            Fieldset::has_one(Buyer::purchase)
                .label("First order")
                .schema(|purchase: Form<Purchase>| {
                    purchase.components((
                        TextInput::new(Purchase::number).required().unique(),
                        TextInput::new(Purchase::total).required(),
                        TextInput::new(Purchase::shipping_country).required(),
                        DateTimePicker::new(Purchase::placed_at).required(),
                    ))
                }),
        ))
    }

    fn table(table: Table<Buyer>) -> Table<Buyer> {
        table.columns((TextColumn::new(Buyer::name),))
    }
}

#[halogen::resource(model = Purchase, policy = PurchasePolicy)]
impl halogen::ResourceHooks for PurchaseResource {
    fn form(form: Form<Purchase>) -> Form<Purchase> {
        form.components((TextInput::new(Purchase::number).required(),))
    }

    fn table(table: Table<Purchase>) -> Table<Purchase> {
        table.columns((TextColumn::new(Purchase::number),))
    }
}

fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}

fn orders() -> Application {
    app::testing::create_with(
        panel()
            .resource::<OrderResource>()
            .resource::<CustomerResource>(),
    )
}

fn orders_of_seen_customers() -> Application {
    app::testing::create_with(
        panel()
            .resource::<OrderResource>()
            .resource::<SeenCustomerResource>(),
    )
}

fn orders_of_unseen_customers() -> Application {
    app::testing::create_with(
        panel()
            .resource::<OrderResource>()
            .resource::<UnseenCustomerResource>(),
    )
}

fn buyers() -> Application {
    app::testing::create_with(
        panel()
            .resource::<BuyerResource>()
            .resource::<PurchaseResource>(),
    )
}

fn values_of(customer: &Customer) -> FormData<Customer> {
    FormData::new()
        .set(Customer::id, customer.id)
        .set(Customer::name, &customer.name)
        .set(Customer::email, &customer.email)
        .set(Customer::phone, customer.phone.clone())
        .set(Customer::country, &customer.country)
}

fn new_order(number: &str) -> FormData<Order> {
    FormData::new()
        .set(Order::number, number)
        .set(Order::total, Decimal::from(20))
        .set(Order::shipping_country, "Japan")
        .set(Order::placed_at, Timestamp::UNIX_EPOCH)
}

#[laravel::test(app = orders)]
async fn an_orders_save_writes_its_customer_too(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let customer = Customer::find_or_fail(order.customer_id).await?;
    let taken = Customer::factory().create().await?;
    let opened = app
        .halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals("record.customer.email", customer.email.as_str())
        .resource::<OrderResource>();

    for email in ["", "not an email", &taken.email] {
        let values = values_of(&customer).set(Customer::email, email);
        app.halogen()
            .update::<OrderResource>(
                &order.number,
                opened.submitted().set_related(Order::customer, values),
            )
            .acting_as(&staff)
            .await
            .assert_unprocessable()
            .assert_invalid(&["customer.email"]);
    }

    // The customer's own email isn't taken.
    let values =
        values_of(&customer).set(Customer::phone, Some("+1 555 0100".to_owned()));
    app.halogen()
        .update::<OrderResource>(
            &order.number,
            opened.submitted().set_related(Order::customer, values),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();
    let after = Customer::find_or_fail(customer.id).await?;
    assert_eq!(after.phone.as_deref(), Some("+1 555 0100"));
    assert_eq!(after.email, customer.email);
    assert_eq!(
        Order::find_or_fail(order.id).await?.customer_id,
        customer.id
    );
    Ok(())
}

#[laravel::test(app = orders)]
async fn a_create_makes_the_customer_before_their_order(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;

    app.halogen()
        .store::<OrderResource>(new_order("40500"))
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["customer"]);
    let nobody = FormData::new().set(Customer::name, "");
    app.halogen()
        .store::<OrderResource>(new_order("40500").set_related(Order::customer, nobody))
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["customer.name", "customer.email"]);
    app.assert_database_missing("orders", json!({ "number": "40500" }))
        .await;

    let ada = FormData::new()
        .set(Customer::name, "Ada")
        .set(Customer::email, "ada@example.com")
        .set(Customer::country, "Japan");
    app.halogen()
        .store::<OrderResource>(new_order("40500").set_related(Order::customer, ada))
        .acting_as(&staff)
        .await
        .assert_redirect();
    let ada = Customer::query()
        .filter(Customer::email.eq("ada@example.com"))
        .first_or_fail()
        .await?;
    app.assert_database_has(
        "orders",
        json!({ "number": "40500", "customer_id": ada.id }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = orders_of_seen_customers)]
async fn a_customer_whom_the_user_may_not_change_is_read_only(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let customer = Customer::find_or_fail(order.customer_id).await?;
    let opened = app
        .halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals("record.customer.email", customer.email.as_str())
        .resource::<OrderResource>();
    opened.assert_form_field_read_only(FieldPath::related(
        Order::customer,
        Customer::email,
    ));

    let values = values_of(&customer).set(Customer::email, "someone@example.com");
    app.halogen()
        .update::<OrderResource>(
            &order.number,
            opened
                .submitted()
                .set(Order::shipping_country, "Japan")
                .set_related(Order::customer, values),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();
    assert_eq!(
        Order::find_or_fail(order.id).await?.shipping_country,
        "Japan"
    );
    assert_eq!(
        Customer::find_or_fail(customer.id).await?.email,
        customer.email
    );
    Ok(())
}

#[laravel::test(app = orders_of_unseen_customers)]
async fn a_customer_whom_the_user_may_not_view_is_left_out(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    let opened = app
        .halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .missing("record.customer")
        .resource::<OrderResource>();
    opened
        .assert_form_field_exists(Order::number)
        .assert_form_field_does_not_exist(FieldPath::relationship(Order::customer));
    app.halogen()
        .update::<OrderResource>(
            &order.number,
            opened.submitted().set(Order::shipping_country, "Japan"),
        )
        .acting_as(&staff)
        .await
        .assert_redirect();

    // Every order has a customer, so a user who may make none can't make an order either.
    app.halogen()
        .create::<OrderResource>()
        .acting_as(&staff)
        .await
        .assert_forbidden();
    app.halogen()
        .store::<OrderResource>(new_order("40501"))
        .acting_as(&staff)
        .from("/admin/orders/create")
        .await
        .assert_redirect_to("/admin/orders/create");
    app.assert_database_missing("orders", json!({ "number": "40501" }))
        .await;
    Ok(())
}

#[laravel::test(app = orders_of_unseen_customers)]
async fn a_customer_whom_the_user_may_not_view_leaves_the_view_page_too(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    app.halogen()
        .show::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_halogen()
        .equals("record.number", order.number.as_str())
        .missing("record.customer");
    Ok(())
}

#[laravel::test(app = orders)]
async fn a_save_over_a_customer_whom_the_order_no_longer_has_writes_neither(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    // The page's version holds the customer, and the values name them where a save is over
    // any version.
    for versioned in [true, false] {
        let mut order = Order::factory().create().await?;
        let customer = Customer::find_or_fail(order.customer_id).await?;
        let other = Customer::factory().create().await?;
        let edit = app
            .halogen::<User>()
            .edit_url::<OrderResource>(&order.number);
        let opened = app
            .halogen()
            .edit::<OrderResource>(&order.number)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<OrderResource>();
        order.update().customer(&other).await?;

        let values = values_of(&customer).set(Customer::email, "someone@example.com");
        let input = if versioned {
            opened.submitted().set_related(Order::customer, values)
        } else {
            new_order(&order.number).set_related(Order::customer, values)
        };
        app.halogen()
            .update::<OrderResource>(&order.number, input)
            .acting_as(&staff)
            .from(&edit)
            .follow_redirects()
            .await
            .assert_halogen()
            .flash("conflict.theirs.customer.id", other.id);
        app.assert_database_missing(
            "customers",
            json!({ "email": "someone@example.com" }),
        )
        .await;
    }
    Ok(())
}

#[laravel::test(app = buyers)]
async fn a_has_ones_record_is_made_once_and_updated_after(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;

    for number in ["40600", "40601"] {
        let opened = app
            .halogen()
            .edit::<BuyerResource>(customer.id)
            .acting_as(&staff)
            .await
            .assert_halogen()
            .resource::<BuyerResource>();
        let purchase = FormData::new()
            .set(Purchase::number, number)
            .set(Purchase::total, Decimal::from(20))
            .set(Purchase::shipping_country, "Japan")
            .set(Purchase::placed_at, Timestamp::UNIX_EPOCH);
        app.halogen()
            .update::<BuyerResource>(
                customer.id,
                opened.submitted().set_related(Buyer::purchase, purchase),
            )
            .acting_as(&staff)
            .await
            .assert_redirect();
        let orders = Order::query()
            .filter(Order::customer_id.eq(customer.id))
            .get()
            .await?;
        assert_eq!(orders.len(), 1);
        assert_eq!(orders[0].number, number);
    }
    Ok(())
}

#[laravel::test(app = buyers)]
async fn a_has_ones_number_is_unique_among_the_orders(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let taken = create!(Order::factory() { number: "40700".to_owned() }).await?;
    let customer = Customer::factory().create().await?;
    let purchase = FormData::new()
        .set(Purchase::number, &taken.number)
        .set(Purchase::total, Decimal::from(20))
        .set(Purchase::shipping_country, "Japan")
        .set(Purchase::placed_at, Timestamp::UNIX_EPOCH);

    app.halogen()
        .update::<BuyerResource>(
            customer.id,
            FormData::new()
                .set(Buyer::name, &customer.name)
                .set_related(Buyer::purchase, purchase),
        )
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["purchase.number"]);
    Ok(())
}
