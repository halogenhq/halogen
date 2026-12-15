//! The samples of docs/rust/panels/navigation.md.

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
    //#region panels/navigation/2
    use halogen::{Icon, NavigationItem, Panel, ResourcePage};
    use halogen_react::React;

    use crate::admin::Department;
    use crate::admin::resources::OrderResource;
    use crate::models::{OrderPolicy, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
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
    }
    //#endregion panels/navigation/2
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
    //#region panels/navigation/5
    use halogen::{NavigationItem, Panel};
    use halogen_react::React;

    use crate::admin::resources::{CategoryResource, ProductResource};
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
            .navigation_item(
                NavigationItem::resource::<CategoryResource>()
                    .parent_item::<ProductResource>(),
            )
    }
    //#endregion panels/navigation/5
}

pub mod build_navigation_each_user {
    //#region panels/navigation/6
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
    }
    //#endregion panels/navigation/6
}
