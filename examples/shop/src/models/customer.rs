use laravel::auth::{Access, policy};
use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Order, User};

/// A way the shop may contact a customer about their orders, which the customer agreed to.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasIcon, halogen::HasOptions,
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

/// Someone who buys from the shop.
#[model]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub country: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// How the customer agreed to be contacted about their orders.
    pub contact_channels: Option<Json<Vec<ContactChannel>>>,

    #[has_many]
    pub orders: HasMany<Order>,
}

halogen::columns!(Customer);

/// The whole team looks after the customers, and only an admin deletes one.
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
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes a customer."),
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
