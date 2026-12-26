//! The samples of docs/customization/themes.md.

pub mod layer_theme_crate {
    mod acme_halogen_soft_theme {
        use halogen::Theme;
        use laravel::embed::Embedded;

        pub struct Soft;

        impl Theme for Soft {
            const ID: &'static str = "acme-halogen-soft-theme";
            const CONTRACT: u32 = 3;
            const ASSETS: Embedded = laravel::embed!("../../public");
        }
    }
    use halogen::{Colors, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/themes/2
            .theme_preset::<acme_halogen_soft_theme::Soft>()
            .colors(Colors::new().primary("#1447e6"))
        //#endregion extending/themes/2
    }
}

pub mod load_own_stylesheet {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/themes/own
            .stylesheet("/brand/theme.css")
        //#endregion extending/themes/own
    }
}

pub mod compile_custom_theme {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/themes/4
            .theme("/build/halogen/theme.css")
        //#endregion extending/themes/4
    }
}

pub mod write_theme_crate {
    // The theme crate's `dist/`, which Shop keeps in `themes/soft`.
    const FILES: laravel::embed::Embedded = laravel::embed!("../../themes/soft");
    //#region extending/themes/7
    use halogen::{Colors, Density, Theme};
    use laravel::embed::Embedded;

    /// The Soft theme: `.theme_preset::<acme_halogen_soft_theme::Soft>()`.
    pub struct Soft;

    impl Theme for Soft {
        const ID: &'static str = "acme-halogen-soft-theme";
        const CONTRACT: u32 = 3;
        const ASSETS: Embedded = FILES;
        const DENSITY: Option<Density> = Some(Density::Compact);

        fn colors() -> Colors {
            Colors::new().primary("#7c3aed")
        }
    }
    //#endregion extending/themes/7
}
