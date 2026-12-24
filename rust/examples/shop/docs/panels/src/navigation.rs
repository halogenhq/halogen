//! The samples of docs/panels/navigation.md.

pub mod declare_navigation_groups {
    //#region panels/navigation/1
    use halogen::{Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::admin::resources::{
        CategoryResource, CustomerResource, OrderResource, ProductResource,
    };
    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog)
                    .icon(Icon::Store)
                    .collapsible(),
            ])
            .resource::<OrderResource>()
            .resource::<CustomerResource>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
    }
    //#endregion panels/navigation/1
}

pub mod add_application_links {
    use halogen::{Icon, NavigationItem, Panel, ResourcePage};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::admin::resources::OrderResource;
    use crate::models::{OrderPolicy, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/2
            .resource::<OrderResource>()
            .navigation_item(
                NavigationItem::new("New order")
                    .url_with(|_user: &User| OrderResource::url(ResourcePage::Create))
                    .icon(Icon::CirclePlus)
                    .group(Department::Sales)
                    .sort(0)
                    .visible_for(OrderPolicy::create),
            )
            .navigation_item(
                NavigationItem::new("Storefront")
                    .url("https://shop.example.com")
                    .open_url_in_new_tab()
                    .icon(Icon::ExternalLink),
            )
        //#endregion panels/navigation/2
    }
}

pub mod show_count_beside_item {
    //#region panels/navigation/3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Badge, Color, Icon};

    use crate::admin::Department;
    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        navigation_icon = Icon::ShoppingCart,
        navigation_group = Department::Sales,
        navigation_sort = 1,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }

        async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
            let pending = OrderResource::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Pending))
                .count()
                .await?;
            Ok((pending > 0).then(|| {
                Badge::new(pending)
                    .color(Color::Warning)
                    .tooltip("Pending orders")
            }))
        }
    }
    //#endregion panels/navigation/3
}

pub mod nest_item_under_another {
    //#region panels/navigation/4
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::admin::resources::ProductResource;
    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        navigation_group = Department::Catalog,
        navigation_parent_item = ProductResource,
        navigation_icon = Icon::FolderTree,
        navigation_active_icon = Icon::FolderOpen,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
        // …
    }
    //#endregion panels/navigation/4
}

pub mod nest_item_under_another_2 {
    use halogen::{NavigationItem, Panel};
    use halogen_react::React;

    use crate::admin::resources::{CategoryResource, ProductResource};
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/5
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
            .navigation_item(
                NavigationItem::resource::<CategoryResource>()
                    .parent_item::<ProductResource>(),
            )
        //#endregion panels/navigation/5
    }
}

pub mod build_navigation_each_user {
    use halogen::{Icon, NavigationGroup, NavigationItem, Panel};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::admin::dashboard::ShopDashboard;
    use crate::admin::resources::{
        CategoryResource, CustomerResource, OrderResource, ProductResource,
    };
    use crate::models::{Role, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/6
            .dashboard::<ShopDashboard>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
            .navigation_with(|builder, user: &User| {
                let builder = builder.items([NavigationItem::page::<ShopDashboard>()]);
                match user.role {
                    Role::Admin => builder
                        .group(
                            NavigationGroup::new(Department::Sales)
                                .icon(Icon::ShoppingCart),
                            [
                                NavigationItem::resource::<OrderResource>(),
                                NavigationItem::resource::<CustomerResource>(),
                            ],
                        )
                        .group(
                            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
                            [
                                NavigationItem::resource::<ProductResource>(),
                                NavigationItem::resource::<CategoryResource>(),
                            ],
                        ),
                    Role::Staff => builder.items([
                        NavigationItem::resource::<OrderResource>(),
                        NavigationItem::resource::<CustomerResource>(),
                        NavigationItem::resource::<ProductResource>(),
                    ]),
                }
            })
        //#endregion panels/navigation/6
    }
}

pub mod assign_members {
    //#region panels/navigation/clusters-2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Icon, Panel};
    use halogen_react::React;

    use crate::admin::clusters::CatalogCluster;
    use crate::models::{Category, CategoryPolicy, Product, ProductPolicy, User};
    use crate::policies::AdminPolicy;

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        cluster = CatalogCluster,
        navigation_icon = Icon::Package,
        navigation_sort = 1,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name),))
        }
        // …
    }

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        cluster = CatalogCluster,
        navigation_icon = Icon::FolderTree,
        navigation_sort = 2,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }

    fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
    }
    //#endregion panels/navigation/clusters-2
}

pub mod add_custom_page_dashboard {
    //#region panels/navigation/clusters-3
    use std::future::Future;

    use halogen::PanelPage;
    use halogen::cluster::ClusterInfo;
    use halogen::custom::CustomPage;
    use halogen::i18n::Label;
    use laravel::auth::{Ability, Access};

    use crate::admin::clusters::CatalogCluster;
    use crate::models::{ProductPolicy, User};

    /// The count that the team walks the shelves with.
    pub struct StockCountPage;

    impl PanelPage for StockCountPage {
        type User = User;
        const SLUG: &'static str = "stock-count";
        const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<CatalogCluster>());

        fn title() -> Label {
            "Stock count".into()
        }
    }

    impl CustomPage for StockCountPage {
        type Props = ();
        type Query = ();

        const COMPONENT: &'static str = "StockCount";

        fn authorize(
            user: &User,
        ) -> impl Future<Output = laravel::Result<Access>> + Send {
            Ability::check(ProductPolicy::view_any, Some(user), ())
        }

        async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
            Ok(())
        }
    }
    //#endregion panels/navigation/clusters-3
}

pub mod place_plugin {
    use halogen::form::Form;

    use crate::models::ProductPolicy;

    #[halogen::page(policy = ProductPolicy::view_any)]
    impl halogen::Page for LowStockPage {
        fn components(form: Form<()>) -> Form<()> {
            form
        }
    }

    //#region panels/navigation/clusters-4
    use halogen::{Cluster, Panel, Placement, Plugin};

    use crate::models::User;

    /// Lists the products that run low, in the cluster that the application chooses.
    #[derive(Default)]
    pub struct LowStock {
        placement: Placement,
    }

    impl LowStock {
        pub fn cluster<C: Cluster>(mut self) -> Self {
            self.placement = self.placement.cluster::<C>();
            self
        }
    }

    impl Plugin<User> for LowStock {
        const ID: &'static str = "low-stock";
        const SCHEMA: u32 = 1;
        type Config = ();

        fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
            panel.page_with::<LowStockPage>(|page| page.placement(&self.placement))
        }
    }
    //#endregion panels/navigation/clusters-4
}

pub mod choose_plugin_cluster {
    use super::place_plugin::LowStock;
    use crate::admin::clusters::CatalogCluster;
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/plugin-cluster
            .plugin_with(LowStock::default().cluster::<CatalogCluster>())
        //#endregion panels/navigation/plugin-cluster
    }
}

pub mod order_sub_navigation {
    use halogen::{Panel, SubNavigationPosition};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/clusters-5
            .sub_navigation_position(SubNavigationPosition::Top)
        //#endregion panels/navigation/clusters-5
    }
}

pub mod show_counts_cluster {
    use halogen::{Badge, Color, NavigationItem, Panel};
    use halogen_react::React;

    use crate::admin::clusters::CatalogCluster;
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/clusters-6
            .resource::<ProductResource>()
            .navigation_item(NavigationItem::cluster::<CatalogCluster>().badge_with(
                |user: User| async move {
                    let low = ProductResource::scoped_query(&user)?
                        .filter(Product::stock.le(5))
                        .count()
                        .await?;
                    Ok((low > 0).then(|| {
                        Badge::new(low)
                            .color(Color::Danger)
                            .tooltip("Products low on stock")
                    }))
                },
            ))
        //#endregion panels/navigation/clusters-6
    }
}

pub mod remove_trails_panel {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/breadcrumbs-1
            .without_breadcrumbs()
        //#endregion panels/navigation/breadcrumbs-1
    }
}

pub mod add_links_actions {
    //#region panels/navigation/user-menu-1
    use halogen::action::PanelAction;
    use halogen::{Action, ActionDefinition, ActionResult, Color, Icon, MenuItem, Panel};
    use halogen_react::React;
    use laravel::auth::Access;
    use laravel::time::ToSpan;

    use crate::models::{Order, OrderStatus, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .user_menu_items([
                MenuItem::new("Storefront")
                    .url("https://shop.example.com")
                    .open_url_in_new_tab()
                    .icon(Icon::Store),
                MenuItem::new("Help center")
                    .url("https://help.shop.example.com")
                    .open_url_in_new_tab()
                    .icon(Icon::LifeBuoy),
            ])
            .user_menu_items([MenuItem::action::<CancelUnpaidOrders>()])
    }

    /// Cancels the orders still waiting for their payment a week after they were placed.
    #[derive(Action)]
    pub struct CancelUnpaidOrders;

    impl PanelAction<User> for CancelUnpaidOrders {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Cancel unpaid orders")
                .icon(Icon::CircleX)
                .color(Color::Danger)
                .requires_confirmation()
                .modal_description("Orders pending for more than 7 days are cancelled.")
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin cancels orders.")
            })
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let unpaid = Order::query()
                .filter(Order::status.eq(OrderStatus::Pending))
                .filter(Order::placed_at.lt(laravel::now() - 7.days()))
                .get()
                .await?;
            let count = unpaid.len();
            for mut order in unpaid {
                order.update().status(OrderStatus::Cancelled).await?;
            }
            Ok(ActionResult::success(format!(
                "Cancelled {count} unpaid orders."
            )))
        }
    }
    //#endregion panels/navigation/user-menu-1
}

pub mod offer_panels_languages {
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/user-menu-2
            .translations("es", r#"{ "resources.created": "Creado." }"#)
            .locales(["en", "es"])
        //#endregion panels/navigation/user-menu-2
    }
}

pub mod choose_displayed_identity {
    use halogen::{HasLabel, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/user-menu-3
            .user_name_with(|user: &User| {
                format!("{} ({})", user.name, user.role.label())
            })
            .user_avatar_with(|user: &User| Some(format!("/avatars/{}.png", user.id)))
        //#endregion panels/navigation/user-menu-3
    }
}

pub mod option_collapsed_group {
    use crate::admin::Department;
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Icon, NavigationGroup, Panel};
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/collapsed-group
            .navigation_groups([NavigationGroup::new(Department::Catalog)
                .icon(Icon::Store)
                .collapsed()])
        //#endregion panels/navigation/collapsed-group
    }
}

pub mod option_top_navigation {
    use crate::admin::resources::OrderResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/top-navigation
            .resource::<OrderResource>()
            .top_navigation()
        //#endregion panels/navigation/top-navigation
    }
}

pub mod option_without_topbar {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/without-topbar
            .without_topbar()
        //#endregion panels/navigation/without-topbar
    }
}

pub mod option_without_navigation {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/without-navigation
            .without_navigation()
        //#endregion panels/navigation/without-navigation
    }
}

pub mod option_user_menu_position {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Panel, UserMenuPosition};
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/user-menu-position
            .user_menu_position(UserMenuPosition::Sidebar)
        //#endregion panels/navigation/user-menu-position
    }
}

pub mod option_without_user_menu {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::Panel;
    use halogen_react::React;
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region panels/navigation/without-user-menu
            .without_user_menu()
        //#endregion panels/navigation/without-user-menu
    }
}
