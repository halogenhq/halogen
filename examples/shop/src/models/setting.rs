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
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(Setting);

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
