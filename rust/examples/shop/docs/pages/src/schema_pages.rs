//! The samples of docs/rust/pages/schema-pages.md.

pub mod write_settings_page {
    //#region pages/schema-pages/1
    use halogen::form::{Form, Section, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use laravel::auth::Access;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    /// What the Settings page edits of the store's settings.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((
                Section::new("Store").aside().schema((
                    TextInput::new(StoreSettings::store_name)
                        .required()
                        .max_length(100),
                    TextInput::new(StoreSettings::support_email)
                        .email()
                        .required(),
                )),
                Section::new("Shipping").aside().schema((TextInput::new(
                    StoreSettings::free_shipping_threshold,
                )
                .label("Free shipping from")
                .prefix("$")
                .min_value(0.0)
                .helper_text("Leave it empty when shipping is never free."),)),
            ))
        }

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                free_shipping_threshold: setting.free_shipping_threshold,
            }))
        }

        /// The whole team reads the settings, and an admin changes them.
        async fn authorize_submit(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the store's settings.")
            })
        }

        async fn submit(
            _user: &User,
            settings: StoreSettings,
        ) -> laravel::Result<ActionResult> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .support_email(settings.support_email)
                .free_shipping_threshold(settings.free_shipping_threshold)
                .await?;
            Ok(ActionResult::none())
        }
    }
    //#endregion pages/schema-pages/1
}

pub mod gateway_key_column {
    //#region pages/schema-pages/gateway-key-column
    use laravel::crypt::Encrypted;
    use laravel::model::model;
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

    /// The store's settings: the one row that the Settings page edits.
    #[model]
    pub struct Setting {
        pub id: i64,
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
        /// The key that the store takes payments with, which the database stores encrypted.
        #[serde(skip)]
        pub payment_gateway_key: Option<Encrypted<String>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }
    //#endregion pages/schema-pages/gateway-key-column

    use laravel::model::create;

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
}

pub mod read_save_through_store {
    use super::gateway_key_column::Setting;

    //#region pages/schema-pages/settings-store
    use halogen::form::{Form, Secret, TextInput};
    use halogen::{Icon, Input, PageStore};
    use laravel::auth::Access;
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// What the Settings page edits of the store's settings.
    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub payment_gateway_key: Option<Secret>,
    }

    /// Where the Settings page reads the store's settings and saves them.
    pub struct SettingsStore;

    impl PageStore<User> for SettingsStore {
        type Data = StoreSettings;

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                payment_gateway_key: setting
                    .payment_gateway_key
                    .map(|key| Secret::new(key.into_inner())),
            }))
        }

        async fn version(_user: &User) -> laravel::Result<Option<String>> {
            let setting = Setting::query().lock_for_update().first().await?;
            Ok(setting.map(|setting| setting.updated_at.to_string()))
        }

        async fn save(_user: &User, settings: StoreSettings) -> laravel::Result<()> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .support_email(settings.support_email)
                .payment_gateway_key(
                    settings
                        .payment_gateway_key
                        .map(|key| key.expose().to_owned()),
                )
                .await?;
            Ok(())
        }
    }

    #[halogen::page(
        policy = AdminPolicy::view_panel,
        store = SettingsStore,
        navigation_icon = Icon::Settings
    )]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((
                TextInput::new(StoreSettings::store_name)
                    .required()
                    .max_length(100),
                TextInput::new(StoreSettings::support_email)
                    .email()
                    .required(),
                TextInput::new(StoreSettings::payment_gateway_key)
                    .label("Payment gateway key")
                    .helper_text("Leave it blank to keep the current key."),
            ))
        }

        /// The whole team reads the settings, and an admin changes them.
        async fn authorize_submit(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the store's settings.")
            })
        }
    }
    //#endregion pages/schema-pages/settings-store
}

pub mod choose_related_records_check {
    //#region pages/schema-pages/2
    use halogen::form::{Form, Select, TextInput};
    use halogen::{ActionResult, Icon, Input};
    use laravel::model::create;
    use laravel::numeric::Decimal;
    use laravel::str::Str;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, Product, ProductPolicy, User};

    /// A product that arrives at the warehouse.
    #[derive(Input, Serialize, Deserialize)]
    pub struct Arrival {
        pub name: String,
        pub sku: String,
        pub category_id: i64,
        pub price: Decimal,
    }

    #[halogen::page(policy = ProductPolicy::create, navigation_icon = Icon::PackagePlus)]
    impl halogen::Page for ReceiveStockPage {
        fn components(form: Form<Arrival>) -> Form<Arrival> {
            form.components((
                TextInput::new(Arrival::name).required().max_length(255),
                TextInput::new(Arrival::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique_in(Product::sku),
                Select::relationship(Arrival::category_id, Category::name).required(),
                TextInput::new(Arrival::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
            ))
        }

        async fn submit(_user: &User, arrival: Arrival) -> laravel::Result<ActionResult> {
            create!(Product {
                category_id: arrival.category_id,
                slug: arrival.name.slug(),
                name: arrival.name,
                sku: arrival.sku,
                price: arrival.price,
            })
            .await?;
            Ok(ActionResult::success("Product received."))
        }
    }
    //#endregion pages/schema-pages/2
}

pub mod show_table_under_form {
    //#region pages/schema-pages/4
    use halogen::form::Form;
    use halogen::table::SortDirection;
    use halogen::widgets::TableWidget;
    use halogen::{Icon, PageTable};

    use crate::admin::Department;
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, User};

    #[halogen::page(
        policy = ProductPolicy::view_any,
        navigation_icon = Icon::PackageMinus,
        navigation_group = Department::Catalog
    )]
    impl halogen::Page for LowStockPage {
        fn components(form: Form<()>) -> Form<()> {
            form
        }

        fn table() -> Option<PageTable<User>> {
            Some(PageTable::resource(
                TableWidget::<ProductResource>::new()
                    .columns((Product::name, Product::sku, Product::stock))
                    .query_with(|query| query.filter(Product::stock.lt(10)))
                    .default_sort(Product::stock, SortDirection::Asc),
            ))
        }
    }
    //#endregion pages/schema-pages/4
}

pub mod add_actions_widgets_header {
    //#region pages/schema-pages/6
    use halogen::action::{PageAction, PageActions};
    use halogen::form::{Form, Section, TextInput};
    use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
    use laravel::auth::Access;
    use laravel::cache;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::User;
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((Section::new("Store")
                .schema((TextInput::new(StoreSettings::store_name).required(),)),))
        }

        fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
            actions.add::<ClearCache>()
        }
    }

    /// Clears every value in the store's cache, so that the next requests read afresh.
    #[derive(Action)]
    pub struct ClearCache;

    impl PageAction<SettingsPage> for ClearCache {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Clear the cache")
                .icon(Icon::RefreshCw)
                .requires_confirmation()
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin clears the cache.")
            })
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            cache::flush().await?;
            Ok(ActionResult::success("The cache was cleared."))
        }
    }
    //#endregion pages/schema-pages/6
}

pub mod check_settings_version {
    use halogen::form::{Form, TextInput};
    use halogen::{ActionResult, Input};
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
    }

    #[halogen::page(policy = AdminPolicy::view_panel)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((TextInput::new(StoreSettings::store_name).required(),))
        }

        //#region pages/schema-pages/settings-version
        async fn version(_user: &User) -> laravel::Result<Option<String>> {
            let setting = Setting::query().lock_for_update().first().await?;
            Ok(setting.map(|setting| setting.updated_at.to_string()))
        }
        //#endregion pages/schema-pages/settings-version

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let store_name = Setting::current().await?.store_name;
            Ok(Some(StoreSettings { store_name }))
        }

        async fn submit(
            _user: &User,
            settings: StoreSettings,
        ) -> laravel::Result<ActionResult> {
            Setting::current()
                .await?
                .update()
                .store_name(settings.store_name)
                .await?;
            Ok(ActionResult::none())
        }
    }
}

pub mod word_heading_button_user {
    use halogen::form::{Form, Section, TextInput};
    use halogen::{Icon, Input};
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::{Setting, User};
    use crate::policies::AdminPolicy;

    #[derive(Input, Serialize, Deserialize)]
    pub struct StoreSettings {
        pub store_name: String,
        pub support_email: String,
        pub free_shipping_threshold: Option<Decimal>,
    }

    #[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
    impl halogen::Page for SettingsPage {
        fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
            form.components((Section::new("Store")
                .schema((TextInput::new(StoreSettings::store_name).required(),)),))
        }

        async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
            let setting = Setting::current().await?;
            Ok(Some(StoreSettings {
                store_name: setting.store_name,
                support_email: setting.support_email,
                free_shipping_threshold: setting.free_shipping_threshold,
            }))
        }

        //#region pages/schema-pages/7
        fn heading(_user: &User, settings: Option<&StoreSettings>) -> String {
            match settings {
                Some(settings) => format!("{} settings", settings.store_name),
                None => "Settings".to_owned(),
            }
        }

        fn subheading(user: &User, _settings: Option<&StoreSettings>) -> Option<String> {
            (!user.is_admin()).then(|| "Ask an admin to change these.".to_owned())
        }

        fn submit_label(
            _user: &User,
            _settings: Option<&StoreSettings>,
        ) -> Option<String> {
            Some("Save the settings".to_owned())
        }
        //#endregion pages/schema-pages/7
    }
}
