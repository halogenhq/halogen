use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, ToSpan, civil};
use serde::{Deserialize, Serialize};

use crate::models::{Customer, Product, User};

/// Where an order is on its way to the customer. Its label, color and icon are the same in the
/// list's tabs and badges, the form's buttons and the dashboard.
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
    halogen::HasColor,
    halogen::HasIcon,
    halogen::HasOptions,
)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Placed, and waiting for its payment to clear.
    #[color(Warning)]
    #[icon(Clock)]
    Pending,
    /// Paid, and being packed.
    #[color(Info)]
    #[icon(Package)]
    Processing,
    #[color(Primary)]
    #[icon(Truck)]
    Shipped,
    #[color(Success)]
    #[icon(PackageCheck)]
    Delivered,
    #[color(Danger)]
    #[icon(CircleX)]
    Cancelled,
}

impl OrderStatus {
    /// Whether the order still waits to leave the warehouse.
    pub fn is_open(self) -> bool {
        matches!(self, OrderStatus::Pending | OrderStatus::Processing)
    }
}

/// How an order reaches its customer.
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
pub enum ShippingMethod {
    #[icon(Truck)]
    #[description("3 to 5 business days.")]
    Standard,
    #[icon(Zap)]
    #[description("The next business day, for orders placed by 2 pm.")]
    Express,
    #[icon(Store)]
    #[description("The customer collects it from the shop's counter.")]
    Pickup,
}

/// A customer's order, found by its number in URLs, as in `/admin/orders/10263/edit`.
#[model(route_key = "number")]
pub struct Order {
    pub id: i64,
    pub customer_id: i64,
    pub number: String,
    #[default]
    pub status: OrderStatus,
    /// What the customer paid, shipping included.
    pub total: Decimal,
    /// The country the order ships to.
    pub shipping_country: String,
    pub notes: Option<String>,
    pub placed_at: Timestamp,
    pub shipped_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    /// Counts the order's saves, so that two of the team saving it within the same second conflict.
    #[default]
    pub lock_version: i64,
    #[default]
    pub shipping_method: ShippingMethod,
    /// Whether the order ships wrapped, without its prices on the packing slip.
    #[default]
    pub gift_wrap: bool,
    /// The time of day the customer asked the courier to come after.
    pub deliver_after: Option<civil::Time>,
    /// The member of the team who took the order by phone, or none for an order from the store.
    pub user_id: Option<i64>,

    #[belongs_to]
    pub customer: BelongsTo<Customer>,
    #[has_many]
    pub items: HasMany<OrderItem>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
}

halogen::columns!(Order);

/// A line of an order: a product, how many of it, and the price the customer paid for each.
#[model]
pub struct OrderItem {
    pub id: i64,
    pub order_id: i64,
    pub product_id: i64,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub order: BelongsTo<Order>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

halogen::columns!(OrderItem);

/// The whole team takes and ships orders, and only an admin deletes one.
pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _order: &Order) -> bool {
        true
    }

    pub fn delete(user: &User, _order: &Order) -> Access {
        match user.is_admin() {
            true => Access::allow(),
            false => Access::deny("Only an admin deletes an order."),
        }
    }

    /// Hands an order to the carrier, once it has been paid for or packed.
    pub fn ship(_user: &User, order: &Order) -> Access {
        match order.status.is_open() {
            true => Access::allow(),
            false => Access::deny("Only a pending or processing order ships."),
        }
    }
}

/// The whole team keeps an order's lines, as it keeps the order.
pub struct OrderItemPolicy;

#[policy]
impl OrderItemPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _item: &OrderItem) -> bool {
        true
    }

    pub fn delete(_user: &User, _item: &OrderItem) -> bool {
        true
    }
}

#[factory(Order)]
pub struct OrderFactory;

/// A pending order, placed in the last month.
impl OrderFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Order> {
        create!(Order {
            customer: Customer::factory(),
            number: fake.unique().number(10_000..=99_999).to_string(),
            total: fake.decimal(10..=900, 2),
            shipping_country: fake.country(),
            placed_at: fake.past(30.days()),
        })
    }
}

#[factory(OrderItem)]
pub struct OrderItemFactory;

/// One unit of a product, at its price, on a pending order.
impl OrderItemFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<OrderItem> {
        create!(OrderItem {
            order: Order::factory(),
            product: Product::factory(),
            quantity: 1,
            unit_price: fake.decimal(5..=500, 2),
        })
    }
}
