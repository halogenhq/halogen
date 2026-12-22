//! The samples of docs/panels/languages.md.

pub mod load_interface_catalog {
    //#region panels/languages/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations(
                "es",
                r#"{
                    "resources.created": "Creado.",
                    "auth.throttled.one": "Reinténtalo en :count segundo.",
                    "auth.throttled.other": "Reinténtalo en :count segundos."
                }"#,
            )
            .locale("es")
    }
    //#endregion panels/languages/1
}

pub mod set_reading_direction {
    //#region panels/languages/3
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations("ar", r#"{ "layout.direction": "rtl" }"#)
            .locale("ar")
    }
    //#endregion panels/languages/3
}

pub mod reword_english_messages {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/languages/4
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations("en", r#"{ "resources.created": "Saved to the shop." }"#)
        //#endregion panels/languages/4
    }
}

pub mod select_requests_language {
    //#region panels/languages/6
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::Request;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations("es", r#"{ "resources.created": "Creado." }"#)
            .locale_with(|request: &Request, user: Option<&User>| {
                if let Some(locale) = user.and_then(|user| user.locale.clone()) {
                    return Some(locale);
                }
                let language = request
                    .header("accept-language")?
                    .split([',', ';'])
                    .next()?;
                Some(language.trim().to_owned())
            })
    }
    //#endregion panels/languages/6
}

pub mod offer_choice_languages {
    //#region panels/languages/7
    use halogen::Panel;
    use halogen::i18n::chosen_locale;
    use halogen_react::React;
    use laravel::http::Request;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations("es", r#"{ "resources.created": "Creado." }"#)
            .locales(["en", "es"])
            // The user's saved choice, or else the one this browser keeps.
            .locale_with(|request: &Request, user: Option<&User>| {
                user.and_then(|user| user.locale.clone())
                    .or_else(|| chosen_locale(request))
            })
            .on_locale_changed(|user: &User, locale| {
                Box::pin(async move {
                    User::query()
                        .filter(User::id.eq(user.id))
                        .update()
                        .locale(locale.to_owned())
                        .await?;
                    Ok(())
                })
            })
    }
    //#endregion panels/languages/7
}

pub mod label_own_fields_catalog {
    //#region panels/languages/9
    use halogen::i18n::Catalog;
    use halogen::table::{Table, TextColumn};

    use crate::models::Product;

    /// The words that Shop's pages show beside Halogen's messages.
    #[derive(Clone, Copy, Catalog)]
    #[catalog(
        en = r#"{
            "in_stock": "In stock",
            "low_stock.one": ":count unit left",
            "low_stock.other": ":count units left"
        }"#,
        es = r#"{
            "in_stock": "En existencias",
            "low_stock.one": "Queda :count unidad",
            "low_stock.other": "Quedan :count unidades"
        }"#
    )]
    pub enum ShopText {
        #[key("in_stock")]
        Stock,
        LowStock,
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::stock).label(ShopText::Stock),))
    }
    //#endregion panels/languages/9
}

pub mod label_own_fields_catalog_2 {
    use halogen::i18n::Catalog;
    #[derive(Clone, Copy, Catalog)]
    #[catalog(
        en = r#"{ "low_stock.one": ":count unit left", "low_stock.other": ":count units left" }"#,
        es = r#"{ "low_stock.one": "Queda :count unidad", "low_stock.other": "Quedan :count unidades" }"#
    )]
    pub enum ShopText {
        LowStock,
    }
    //#region panels/languages/10
    /// "1 unit left" or "3 units left" in English, "Queda 1 unidad" or "Quedan 3 unidades" in
    /// Spanish.
    pub fn low_stock(units: u64) -> String {
        ShopText::LowStock.message_count(units, &[])
    }
    //#endregion panels/languages/10
}

pub mod register_every_used_catalog {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::i18n::Catalog;
    use halogen_react::React;
    #[derive(Clone, Copy, Catalog)]
    #[catalog(
        en = r#"{ "in_stock": "In stock" }"#,
        es = r#"{ "in_stock": "En existencias" }"#
    )]
    pub enum ShopText {
        #[key("in_stock")]
        Stock,
    }
    pub fn panel() -> Panel<User> {
        //#region panels/languages/11
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations("es", r#"{ "resources.created": "Creado." }"#)
            .catalog::<ShopText>()
        //#endregion panels/languages/11
    }
}

pub mod name_columns {
    //#region panels/languages/12
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// What the team calls the products' columns in Spanish, which their fields, columns, filters and validation
    /// messages read.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations(
                "es",
                r#"{
                    "validation.attributes.name": "nombre",
                    "validation.attributes.price": "precio",
                    "validation.attributes.stock": "existencias"
                }"#,
            )
            .locale("es")
    }
    //#endregion panels/languages/12
}

pub mod set_panels_time_zone {
    //#region panels/languages/time-zones-1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timezone("America/New_York")
    }
    //#endregion panels/languages/time-zones-1
}

pub mod respect_user_preference {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/languages/time-zones-2
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timezone("America/New_York")
            .timezone_with(|user: &User| user.timezone.clone())
        //#endregion panels/languages/time-zones-2
    }
}

pub mod override_one_control_column {
    //#region panels/languages/time-zones-3
    use halogen::form::DateTimePicker;

    use crate::models::Order;

    fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
        DateTimePicker::new(Order::placed_at)
            .timezone("America/New_York")
            .required()
    }
    //#endregion panels/languages/time-zones-3
}

pub mod override_one_control_column_2 {
    //#region panels/languages/time-zones-4
    use halogen::table::TextColumn;

    use crate::models::Order;

    pub fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
        TextColumn::new(Order::placed_at)
            .date_time()
            .timezone("America/New_York")
    }
    //#endregion panels/languages/time-zones-4
}

pub mod read_zone_application_code {
    //#region panels/languages/time-zones-5
    use halogen::i18n::timezone;

    use crate::models::Order;

    /// The local calendar day, with English weekday and month names.
    pub fn placed_on(order: &Order) -> String {
        order
            .placed_at
            .to_zoned_datetime(timezone())
            .strftime("%A %-d %B")
            .to_string()
    }
    //#endregion panels/languages/time-zones-5
}

pub mod write_numbers_readers_locale {
    //#region panels/languages/time-zones-6
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .formatting_locale("es-ES")
    }
    //#endregion panels/languages/time-zones-6
}

pub mod follow_browser_format {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::Request;
    pub fn panel() -> Panel<User> {
        //#region panels/languages/browser-format
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .formatting_locale_with(|request: &Request, _user: Option<&User>| {
                let format = request
                    .header("accept-language")?
                    .split([',', ';'])
                    .next()?;
                Some(format.trim().to_owned())
            })
        //#endregion panels/languages/browser-format
    }
}

pub mod write_numbers_readers_locale_2 {
    //#region panels/languages/time-zones-7
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::total).money("USD").required(),))
    }
    //#endregion panels/languages/time-zones-7
}

pub mod option_vietnamese {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/languages/vietnamese
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .locale("vi")
        //#endregion panels/languages/vietnamese
    }
}

pub mod option_preferred_locale {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/languages/preferred-locale
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .preferred_locale_with(|user: &User| user.locale.clone())
        //#endregion panels/languages/preferred-locale
    }
}

pub mod fill_placeholders {
    //#region panels/languages/catalog-label-with
    use halogen::i18n::{Catalog, Label};

    use crate::models::Product;

    #[derive(Clone, Copy, Catalog)]
    #[catalog(
        en = r#"{
            "sku": "SKU :code",
            "low_stock.one": ":count unit left",
            "low_stock.other": ":count units left"
        }"#,
        es = r#"{
            "sku": "Referencia :code",
            "low_stock.one": "Queda :count unidad",
            "low_stock.other": "Quedan :count unidades"
        }"#
    )]
    pub enum StockText {
        Sku,
        LowStock,
    }

    /// The labels that a page translates as it renders.
    pub fn labels(product: &Product) -> [Label; 2] {
        [
            Label::with(StockText::Sku, &[("code", &product.sku)]),
            Label::count(StockText::LowStock, 3, &[]),
        ]
    }
    //#endregion panels/languages/catalog-label-with

    //#region panels/languages/catalog-message-with
    pub fn sku(product: &Product) -> String {
        StockText::Sku.message_with(&[("code", &product.sku)])
    }
    //#endregion panels/languages/catalog-message-with
}

pub mod reword_plugin_catalog {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen::i18n::Catalog;
    use halogen_react::React;
    #[derive(Clone, Copy, Catalog)]
    #[catalog(en = r#"{ "reorder": "Reorder at" }"#)]
    pub enum StockAlertsText {
        Reorder,
    }
    pub fn panel() -> Panel<User> {
        //#region panels/languages/catalog-translations
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .catalog::<StockAlertsText>()
            .catalog_translations::<StockAlertsText>(
                "vi",
                r#"{ "reorder": "Nhập thêm khi còn" }"#,
            )
        //#endregion panels/languages/catalog-translations
    }
}
