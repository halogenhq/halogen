//! The samples of docs/panels/appearance.md.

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
            .theme_color(ThemeColor::new("#fafaf9").dark("#10110f"))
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

pub mod mark_environment {
    //#region panels/branding/environment
    use halogen::{Color, EnvironmentIndicator, Panel};
    use halogen_react::React;
    use laravel::config::app::Environment;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .environment_indicator_with(|environment| match environment {
                Environment::Local => None,
                Environment::Production => {
                    Some(EnvironmentIndicator::new("Live").color(Color::Danger))
                }
                _ => Some(EnvironmentIndicator::of(environment)),
            })
    }
    //#endregion panels/branding/environment
}

pub mod colors {
    //#region panels/branding/colors-1
    use halogen::{Colors, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .colors(
                Colors::new()
                    .primary("#3654d5")
                    .success("oklch(0.58 0.15 150)"),
            )
    }
    //#endregion panels/branding/colors-1
}

pub mod primary {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Colors, Panel};
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            //#region panels/branding/colors-3
            .colors(Colors::new().primary("#3654d5"))
        //#endregion panels/branding/colors-3
    }
}

pub mod register {
    //#region panels/branding/colors-4
    use halogen::{Colors, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
    }
    //#endregion panels/branding/colors-4
}

pub mod register_2 {
    //#region panels/branding/colors-5
    use halogen::Color;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    const TEAL: Color = Color::custom("teal");

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).true_color(TEAL),))
    }
    //#endregion panels/branding/colors-5
}

pub mod icons {
    //#region panels/branding/icons-1
    use halogen::{Icon, IconAlias, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            .icons([
                (IconAlias::DashboardNavigationItem, Icon::ChartNoAxesColumn),
                (IconAlias::TablesSearchField, Icon::TextSearch),
            ])
    }
    //#endregion panels/branding/icons-1
}

pub mod custom_shapes {
    //#region panels/branding/icons-2
    use halogen::{Icon, IconAlias, IconSet, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    const SHOP_MARK: Icon = Icon::custom("shop-icons-mark");

    pub struct ShopIcons;

    impl IconSet for ShopIcons {
        const ID: &'static str = "shop-icons";
        const DRAWINGS: &'static str = include_str!("icons.json");
        const ICONS: &'static [(IconAlias, Icon)] =
            &[(IconAlias::DashboardNavigationItem, SHOP_MARK)];
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .icon_set::<ShopIcons>()
    }
    //#endregion panels/branding/icons-2
}

pub mod cap_contents_width {
    //#region panels/branding/layout-1
    use halogen::{Panel, ScreenSize, Sidebar, Width};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .max_content_width(Width::SixExtraLarge)
            .simple_page_max_content_width(Width::Medium)
            .sidebar(Sidebar::new().width("18rem").breakpoint(ScreenSize::Md))
    }
    //#endregion panels/branding/layout-1
}

pub mod give_one_page_own {
    //#region panels/branding/layout-2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Icon, Width};

    use crate::admin::Department;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        navigation_icon = Icon::ShoppingCart,
        navigation_group = Department::Sales,
        max_content_width = Width::Full,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
        // …
    }
    //#endregion panels/branding/layout-2
}
