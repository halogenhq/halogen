use laravel::db::Json;
use laravel::model::{create, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// The store's settings: the one row that the panel's settings page edits.
#[model]
pub struct Setting {
    pub id: i64,
    /// The name on the storefront and on the customers' emails.
    pub store_name: String,
    /// Where customers write to, and the sender of the store's emails.
    pub support_email: String,
    /// The order total from which shipping is free, or none when shipping is never free.
    pub free_shipping_threshold: Option<Decimal>,
    /// When the support team answers, as days and hours in the order of the week, such as
    /// `("Monday to Friday", "9:00 to 18:00")`.
    #[default]
    pub support_hours: Json<Vec<(String, String)>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Setting {
    /// The store's settings, made with their defaults the first time they're read.
    pub async fn current() -> laravel::Result<Setting> {
        match Setting::query().order_by(Setting::id.asc()).first().await? {
            Some(setting) => Ok(setting),
            None => {
                create!(Setting {
                    store_name: "Shop",
                    support_email: "support@example.com",
                })
                .await
            }
        }
    }
}
