//! The samples of docs/rust/panels/time-zones.md.

pub mod set_panels_time_zone {
    //#region panels/time-zones/1
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timezone("America/New_York")
    }
    //#endregion panels/time-zones/1
}

pub mod respect_user_preference {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/time-zones/2
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .timezone("America/New_York")
            .timezone_with(|user: &User| user.timezone.clone())
        //#endregion panels/time-zones/2
    }
}

pub mod override_one_control_column {
    //#region panels/time-zones/3
    use halogen::form::DateTimePicker;

    use crate::models::Order;

    fn placed_at() -> DateTimePicker<Order, laravel::time::Timestamp> {
        DateTimePicker::new(Order::placed_at)
            .timezone("America/New_York")
            .required()
    }
    //#endregion panels/time-zones/3
}

pub mod override_one_control_column_2 {
    //#region panels/time-zones/4
    use halogen::table::TextColumn;

    use crate::models::Order;

    fn placed() -> TextColumn<Order, laravel::time::Timestamp> {
        TextColumn::new(Order::placed_at)
            .date_time()
            .timezone("America/New_York")
    }
    //#endregion panels/time-zones/4
}

pub mod read_zone_application_code {
    //#region panels/time-zones/5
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
    //#endregion panels/time-zones/5
}

pub mod write_numbers_readers_locale {
    //#region panels/time-zones/6
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .formatting_locale("es-ES")
            .formatting_locale_with(
                |_request: &laravel::http::Request, user: Option<&User>| {
                    user.and_then(|user| user.locale.clone())
                },
            )
    }
    //#endregion panels/time-zones/6
}

pub mod write_numbers_readers_locale_2 {
    //#region panels/time-zones/7
    use halogen::form::{Form, TextInput};

    use crate::models::Order;

    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::total).money("USD").required(),))
    }
    //#endregion panels/time-zones/7
}
