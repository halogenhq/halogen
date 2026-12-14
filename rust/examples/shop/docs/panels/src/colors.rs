//! The samples of docs/rust/panels/colors.md.

pub mod usage {
    //#region panels/colors/1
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
    //#endregion panels/colors/1
}

pub mod primary {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Colors, Panel};
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            //#region panels/colors/3
            .colors(Colors::new().primary("#3654d5"))
        //#endregion panels/colors/3
    }
}

pub mod register {
    //#region panels/colors/4
    use halogen::{Colors, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .colors(Colors::new().primary("#3654d5").register("teal", "#0d9488"))
    }
    //#endregion panels/colors/4
}

pub mod register_2 {
    //#region panels/colors/5
    use halogen::Color;
    use halogen::table::{IconColumn, Table};

    use crate::models::Product;

    const TEAL: Color = Color::custom("teal");

    pub fn table(table: Table<Product>) -> Table<Product> {
        table.columns((IconColumn::new(Product::featured).true_color(TEAL),))
    }
    //#endregion panels/colors/5
}
