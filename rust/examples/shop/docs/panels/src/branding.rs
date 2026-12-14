//! The samples of docs/rust/panels/branding.md.

pub mod name_identify_panel {
    //#region panels/branding/1
    use halogen::{Colors, Panel, ThemeColor};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .brand_logo_collapsed("/logo-mark.svg")
            .favicon("/favicon.svg")
            .touch_icon("/apple-touch-icon.png")
            .theme_color(ThemeColor::new("#f8f9fb").dark("#0d0e11"))
            .manifest()
            .colors(Colors::new().primary("#3654d5"))
    }
    //#endregion panels/branding/1
}

pub mod choose_colors_fonts {
    //#region panels/branding/2
    use halogen::{Font, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .font(Font::new("Lexend").url("/fonts/lexend.css"))
            .mono_font(Font::new("IBM Plex Mono").url("/fonts/ibm-plex-mono.css"))
    }
    //#endregion panels/branding/2
}

pub mod choose_light_dark {
    //#region panels/branding/3
    use halogen::{Density, Panel, ThemeMode};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .default_theme_mode(ThemeMode::Dark)
            .density(Density::Compact)
    }
    //#endregion panels/branding/3
}
