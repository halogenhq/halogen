//! The samples of docs/rust/panels/layout.md.

pub mod cap_contents_width {
    //#region panels/layout/1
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
    //#endregion panels/layout/1
}

pub mod give_one_page_own {
    //#region panels/layout/2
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
    //#endregion panels/layout/2
}
