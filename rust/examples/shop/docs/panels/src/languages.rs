//! The samples of docs/panels/languages.md.

pub mod load_interface_catalog {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/1
            .translations(
                "es",
                r#"{
                    "resources.created": "Creado.",
                    "auth.throttled.one": "Reinténtalo en :count segundo.",
                    "auth.throttled.other": "Reinténtalo en :count segundos."
                }"#,
            )
            .locale("es")
        //#endregion panels/languages/1
    }
}

pub mod set_reading_direction {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/3
            .translations("ar", r#"{ "layout.direction": "rtl" }"#)
            .locale("ar")
        //#endregion panels/languages/3
    }
}

pub mod reword_english_messages {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/4
            .translations("en", r#"{ "resources.created": "Saved to the shop." }"#)
        //#endregion panels/languages/4
    }
}

pub mod select_requests_language {
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::Request;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/6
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
        //#endregion panels/languages/6
    }
}

pub mod offer_choice_languages {
    use halogen::Panel;
    use halogen::i18n::chosen_locale;
    use halogen_react::React;
    use laravel::http::Request;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/7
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
        //#endregion panels/languages/7
    }
}

pub mod translate_own_texts {
    use crate::models::Product;
    use halogen::table::{Table, TextColumn};
    pub fn table(table: Table<Product>) -> Table<Product> {
        //#region panels/languages/9
        table.columns((TextColumn::new(Product::stock).label("In stock"),))
        //#endregion panels/languages/9
    }
}

pub mod read_texts {
    //#region panels/languages/10
    use laravel::lang;

    use crate::models::Product;

    /// "1 unit left" or "3 units left" in English, "Queda 1 unidad" or "Quedan 3 unidades" in
    /// Spanish.
    pub fn low_stock(units: i64) -> String {
        lang::choice!(units, ":count unit left", ":count units left")
    }

    pub fn sku(product: &Product) -> String {
        lang::get!("SKU :code", code = product.sku)
    }
    //#endregion panels/languages/10
}

pub mod name_columns {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// What the team calls the products' columns in Spanish, which their fields, columns, filters and validation
    /// messages read.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/12
            .translations(
                "es",
                r#"{
                    "validation.attributes.name": "nombre",
                    "validation.attributes.price": "precio",
                    "validation.attributes.stock": "existencias"
                }"#,
            )
            .locale("es")
        //#endregion panels/languages/12
    }
}

pub mod set_panels_time_zone {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/time-zones-1
            .timezone("America/New_York")
        //#endregion panels/languages/time-zones-1
    }
}

pub mod respect_user_preference {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/time-zones-2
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
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/time-zones-6
            .formatting_locale("es-ES")
        //#endregion panels/languages/time-zones-6
    }
}

pub mod follow_browser_format {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::Request;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/browser-format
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
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/vietnamese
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
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/languages/preferred-locale
            .preferred_locale_with(|user: &User| user.locale.clone())
        //#endregion panels/languages/preferred-locale
    }
}

pub mod fill_placeholders {
    //#region panels/languages/label-with
    use halogen::i18n::Label;

    use crate::models::Product;

    pub fn labels(product: &Product, units: u64) -> [Label; 2] {
        [
            Label::with("SKU :code", &[("code", &product.sku)]),
            Label::count(units, ":count unit left", ":count units left", &[]),
        ]
    }
    //#endregion panels/languages/label-with
}
