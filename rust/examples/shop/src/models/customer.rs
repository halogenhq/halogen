use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{
    Faker, HasMany, HasManyThrough, IntoCreate, create, factory, model,
};
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};

use crate::models::{Order, OrderItem, OrderStatus, User};

//#region resources/enums/descriptions
/// An email that the shop sends to the customers who asked for it.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    laravel::Enum,
    halogen::HasLabel,
    halogen::HasIcon,
    halogen::HasDescription,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum Newsletter {
    #[icon(Sparkles)]
    #[description("The products added to the catalog each week.")]
    NewArrivals,
    #[icon(BadgePercent)]
    #[description("Sales and coupons, a few times a month.")]
    Offers,
    #[icon(PackageCheck)]
    #[description("A product the customer looked at is in stock again.")]
    BackInStock,
}
//#endregion resources/enums/descriptions

/// An address that a customer ships to, one of the list on their record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Address {
    /// What the customer calls it, such as "Home" or "Office".
    pub label: String,
    pub street: String,
    pub city: String,
    #[serde(default)]
    pub postal_code: Option<String>,
    pub country: String,
    /// Where an order ships unless the customer picks another.
    #[serde(default)]
    pub primary: bool,
}

//#region resources/enums/labels
/// A way the shop may contact a customer about their orders, which the customer agreed
/// to.
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    halogen::HasLabel,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum ContactChannel {
    #[icon(Mail)]
    Email,
    #[label("SMS")]
    #[icon(MessageSquare)]
    Sms,
    #[icon(Phone)]
    Phone,
}
//#endregion resources/enums/labels

/// Someone who buys from the shop.
#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub country: String,
    /// The state, province or territory, for the countries whose addresses name one.
    pub region: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// When an admin deleted the customer, who stays in the trash, with their orders,
    /// until restored.
    pub deleted_at: Option<Timestamp>,
    /// The day the shop sends the customer a birthday coupon.
    pub birthday: Option<civil::Date>,
    /// The emails the customer asked for.
    pub newsletters: Option<Json<Vec<Newsletter>>>,
    /// The percentage off every order, for a loyal customer.
    #[default]
    pub discount: i32,
    /// The team's labels for the customer, such as "wholesale".
    pub tags: Option<Json<Vec<String>>>,
    pub addresses: Option<Json<Vec<Address>>>,
    /// How the customer agreed to be contacted about their orders.
    pub contact_channels: Option<Json<Vec<ContactChannel>>>,

    #[has_many]
    pub orders: HasMany<Order>,
    //#region tables/relationship-columns/open-orders
    /// The orders that still wait to leave the warehouse.
    #[has_many(filter = Order::status.is_in([OrderStatus::Pending, OrderStatus::Processing]))]
    pub open_orders: HasMany<Order>,
    //#endregion tables/relationship-columns/open-orders
    /// What the customer bought: the items of their orders.
    #[has_many_through(Customer::orders, Order::items)]
    pub items: HasManyThrough<OrderItem>,
}

/// The whole team looks after the customers, and only an admin deletes one, restores one
/// from the trash or deletes one for good.
pub struct CustomerPolicy;

#[policy]
impl CustomerPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _customer: &Customer) -> bool {
        true
    }

    pub fn delete(user: &User, _customer: &Customer) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes a customer.")
        }
    }

    pub fn restore(user: &User, _customer: &Customer) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin restores a customer.")
        }
    }

    pub fn force_delete(user: &User, _customer: &Customer) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin deletes a customer for good.")
        }
    }
}

#[factory(Customer)]
pub struct CustomerFactory;

impl CustomerFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
        create!(Customer {
            name: fake.name(),
            email: fake.unique().email(),
            country: "United States",
        })
    }
}
