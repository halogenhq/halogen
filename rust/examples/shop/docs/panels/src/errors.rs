//! The samples of docs/rust/panels/errors.md.

pub mod choose_feedback_failed_status {
    //#region panels/errors/1
    use halogen::Panel;
    use halogen_react::React;
    use laravel::http::StatusCode;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .error_notification(
                StatusCode::PAYLOAD_TOO_LARGE,
                "Too large to save",
                "Each product photo must be under 8 MB. Resize it and try again.",
            )
    }
    //#endregion panels/errors/1
}

pub mod customize_failed_visits {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        //#region panels/errors/3
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .translations(
                "en",
                r#"{
                "errors.descriptions.forbidden": "Ask an admin for access to this page."
            }"#,
            )
        //#endregion panels/errors/3
    }
}
