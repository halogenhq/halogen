use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// The publication's settings: the one row that the Settings page edits.
#[model]
pub struct Setting {
    pub id: i64,
    pub site_name: String,
    pub tagline: Option<String>,
    /// Where readers write to the newsroom, and the sender of the magazine's mail.
    pub contact_email: String,
    /// Whether a new post opens for comments.
    #[default]
    pub comments_enabled_by_default: bool,
    /// The publisher's JSON-LD, which the website embeds in every page.
    pub structured_data: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

halogen::columns!(Setting);

impl Setting {
    /// The publication's settings: the table's only row.
    pub async fn current() -> laravel::Result<Setting> {
        Setting::query().order_by(Setting::id.asc()).first_or_fail().await
    }
}

#[factory(Setting)]
pub struct SettingFactory;

impl SettingFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Setting> {
        create!(Setting {
            site_name: "The Forge",
            contact_email: "newsroom@example.com",
        })
    }
}
