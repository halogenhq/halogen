use laravel::db::seeder;
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::str::Str;
use laravel::time::ToSpan;

use super::ago;
use crate::models::{Customer, Order, OrderItem, OrderStatus, Product, ProductStatus};

/// The customers, oldest first: a name and the country their orders ship to.
const CUSTOMERS: [(&str, &str); 60] = [
    ("Mia Mitchell", "Australia"),
    ("Ethan Carter", "United States"),
    ("Poppy Turner", "United Kingdom"),
    ("Oliver Shaw", "United Kingdom"),
    ("Isabela Souza", "Brazil"),
    ("Sofia Russo", "Italy"),
    ("Aarav Gupta", "India"),
    ("Álvaro García", "Spain"),
    ("Hugo Fontaine", "France"),
    ("Lena Fischer", "Germany"),
    ("Noah Williams", "Canada"),
    ("Yuki Tanaka", "Japan"),
    ("Chloé Martin", "France"),
    ("Lucas Silva", "Brazil"),
    ("Emma Johansson", "Sweden"),
    ("Liam O'Brien", "Ireland"),
    ("Mei Lin", "Singapore"),
    ("Jonas Becker", "Germany"),
    ("Ava Thompson", "United States"),
    ("Mateo López", "Mexico"),
    ("Freya Nielsen", "Denmark"),
    ("Ravi Patel", "India"),
    ("Grace Kim", "South Korea"),
    ("Daniel Novak", "Czechia"),
    ("Amelia Brown", "Australia"),
    ("Lars Berg", "Norway"),
    ("Zoe Anderson", "Canada"),
    ("Marco Bianchi", "Italy"),
    ("Hana Sato", "Japan"),
    ("Jack Wilson", "New Zealand"),
    ("Elena Popescu", "Romania"),
    ("Sebastian Wagner", "Austria"),
    ("Nora Hansen", "Norway"),
    ("Diego Fernández", "Argentina"),
    ("Charlotte Davies", "United Kingdom"),
    ("Minh Nguyen", "Vietnam"),
    ("Anna Kowalska", "Poland"),
    ("James Miller", "United States"),
    ("Sara Lindqvist", "Sweden"),
    ("Tomás Costa", "Portugal"),
    ("Layla Hassan", "United Arab Emirates"),
    ("Finn de Vries", "Netherlands"),
    ("Ruby Clarke", "Australia"),
    ("Kenji Watanabe", "Japan"),
    ("Isla Murray", "United Kingdom"),
    ("Matteo Romano", "Italy"),
    ("Priya Sharma", "India"),
    ("Leo Dubois", "Belgium"),
    ("Harper Moore", "United States"),
    ("Aisha Okafor", "Nigeria"),
    ("Felix Weber", "Switzerland"),
    ("Valentina Rossi", "Italy"),
    ("Samuel Cohen", "Israel"),
    ("Ingrid Larsen", "Denmark"),
    ("Arjun Mehta", "India"),
    ("Clara Schmidt", "Germany"),
    ("Benjamin Lee", "Canada"),
    ("Lucía Martínez", "Spain"),
    ("Theo Walker", "United Kingdom"),
    ("Maya Rosen", "United States"),
];

/// The orders the seed places, over the last six months.
const ORDERS: usize = 320;

/// How many days back the first order and the first customer go.
const ORDER_DAYS: f64 = 180.0;
const CUSTOMER_DAYS: f64 = 400.0;

/// The customers and their orders. Both grow over time, more of them each week than the
/// week before, so the dashboard's figures rise against the month before. An order's
/// status follows its age: the last two days' are pending, the two before processing, the
/// rest of the week's shipped and older ones delivered, with one in seventeen cancelled.
#[seeder]
pub async fn sales() -> laravel::Result<()> {
    Customer::insert(
        CUSTOMERS
            .iter()
            .enumerate()
            .map(|(index, (name, country))| {
                let joined = ago(minutes_ago(index, CUSTOMERS.len(), CUSTOMER_DAYS));
                row!(Customer {
                    name: *name,
                    email: email(name),
                    country: *country,
                    created_at: joined,
                    updated_at: joined,
                })
            }),
    )
    .await?;
    let customers = Customer::query().order_by(Customer::id.asc()).get().await?;
    let products = Product::query()
        .filter(Product::status.ne(ProductStatus::Draft))
        .order_by(Product::id.asc())
        .get()
        .await?;

    let mut orders = Vec::with_capacity(ORDERS);
    let mut lines = Vec::with_capacity(ORDERS);
    for index in 0..ORDERS {
        let minutes = minutes_ago(index, ORDERS, ORDER_DAYS);
        let placed = ago(minutes);
        let status = status(index, minutes / MINUTES_PER_DAY);
        // Each order's customer had joined before it, so the older orders go to the older
        // customers.
        let joined = customers
            .iter()
            .filter(|customer| customer.created_at < placed)
            .count()
            .max(1);
        let customer = &customers[(index * 37 + 11) % joined];
        let items = order_items(index, &products);
        let total = items
            .iter()
            .fold(Decimal::from(0), |total, (product, quantity)| {
                total + &product.price * Decimal::from(*quantity)
            });
        orders.push(row!(Order {
            customer_id: customer.id,
            number: (10_001 + index).to_string(),
            status,
            total,
            shipping_country: customer.country.as_str(),
            placed_at: placed,
            shipped_at: matches!(status, OrderStatus::Shipped | OrderStatus::Delivered)
                .then(|| placed + 26.hours()),
            created_at: placed,
            updated_at: placed,
        }));
        lines.push((items, placed));
    }
    Order::insert(orders).await?;

    let orders = Order::query().order_by(Order::id.asc()).get().await?;
    OrderItem::insert(
        orders
            .iter()
            .zip(&lines)
            .flat_map(|(order, (items, placed))| {
                items.iter().map(move |(product, quantity)| {
                    row!(OrderItem {
                        order_id: order.id,
                        product_id: product.id,
                        quantity: *quantity,
                        unit_price: product.price.clone(),
                        created_at: *placed,
                        updated_at: *placed,
                    })
                })
            }),
    )
    .await?;

    Ok(())
}

const MINUTES_PER_DAY: i64 = 24 * 60;

/// How many minutes before the seed the `index`th of `count` records falls, spread over
/// `span` days, in order, with more of them in each day than in the one before.
fn minutes_ago(index: usize, count: usize, span: f64) -> i64 {
    let share = (index as f64 + 0.5) / count as f64;
    (span * (1.0 - share.sqrt()) * MINUTES_PER_DAY as f64) as i64
}

fn status(index: usize, days: i64) -> OrderStatus {
    match days {
        _ if index % 17 == 5 => OrderStatus::Cancelled,
        0..=1 => OrderStatus::Pending,
        2..=3 => OrderStatus::Processing,
        4..=7 => OrderStatus::Shipped,
        _ => OrderStatus::Delivered,
    }
}

/// One to three of the products, each once or twice.
fn order_items(index: usize, products: &[Product]) -> Vec<(&Product, i32)> {
    let lines =
        1 + usize::from(index.is_multiple_of(3)) + usize::from(index.is_multiple_of(7));
    (0..lines)
        .map(|line| {
            let product = &products[(index * 7 + line * 5) % products.len()];
            let quantity = if (index + line).is_multiple_of(5) {
                2
            } else {
                1
            };
            (product, quantity)
        })
        .collect()
}

/// The customer's address, from their name, as `mia.mitchell@example.com`.
fn email(name: &str) -> String {
    format!("{}@example.com", name.slug().replace('-', "."))
}
