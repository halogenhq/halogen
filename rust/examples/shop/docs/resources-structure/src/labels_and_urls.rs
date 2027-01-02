//! The samples of docs/resources/labels-and-urls.md.

pub mod set_record_labels {
    //#region resources/labels-and-urls/1
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;

    use crate::models::User;

    #[halogen::resource(
        model = User,
        policy = TeamPolicy,
        slug = "team",
        model_label = "team member",
        plural_model_label = "team",
        navigation_label = "Team",
        navigation_icon = Icon::UserCog,
        record_title_attribute = User::name
    )]
    impl halogen::ResourceHooks for TeamResource {
        fn form(form: Form<User>) -> Form<User> {
            form.components([TextInput::new(User::name).required().max_length(255)])
        }

        fn table(table: Table<User>) -> Table<User> {
            table.columns([TextColumn::new(User::name).sortable().searchable()])
        }
    }

    /// Only an admin manages the team.
    pub struct TeamPolicy;

    #[policy]
    impl TeamPolicy {
        pub fn view_any(user: &User) -> bool {
            user.is_admin()
        }

        pub fn create(user: &User) -> bool {
            user.is_admin()
        }

        pub fn update(user: &User, _member: &User) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, member: &User) -> bool {
            user.is_admin() && user.id != member.id
        }
    }
    //#endregion resources/labels-and-urls/1
}

pub mod arrange_navigation {
    //#region resources/labels-and-urls/3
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
        navigation_icon = Icon::FolderTree,
        navigation_active_icon = Icon::FolderOpen,
        navigation_group = Department::Catalog,
        navigation_parent_item = ProductResource,
        navigation_sort = 2,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components([TextInput::new(Category::name).required()])
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns([TextColumn::new(Category::name)])
        }
        // …
    }
    //#endregion resources/labels-and-urls/3
}

pub mod show_badge_item {
    //#region resources/labels-and-urls/4
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Badge, Color};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// The orders paid for and waiting to be packed, when there are any.
        async fn navigation_badge(user: &User, _: &()) -> laravel::Result<Option<Badge>> {
            let waiting = Self::scoped_query(user)?
                .filter(Order::status.eq(OrderStatus::Processing))
                .count()
                .await?;
            Ok((waiting > 0).then(|| Badge::new(waiting).color(Color::Warning)))
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion resources/labels-and-urls/4
}

pub mod name_individual_records {
    //#region resources/labels-and-urls/5
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn query(query: Builder<Order>, _user: Option<&User>, _: &()) -> Builder<Order> {
            query.with(Order::customer)
        }

        fn record_title(order: &Order) -> String {
            match order.customer.try_loaded() {
                Some(customer) => {
                    format!("Order #{} for {}", order.number, customer.name)
                }
                None => format!("Order #{}", order.number),
            }
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion resources/labels-and-urls/5
}

pub mod word_page_headings {
    //#region resources/labels-and-urls/6
    use halogen::RecordLessPage;
    use halogen::form::{Form, Operation, TextInput};
    use halogen::schema::PageHeading;
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        /// The list says when the team ships.
        async fn page_heading(
            page: RecordLessPage,
            _user: &User,
            _: &(),
        ) -> laravel::Result<PageHeading> {
            Ok(match page {
                RecordLessPage::Index => PageHeading {
                    subheading: Some("Paid orders ship within two working days.".into()),
                    ..PageHeading::default()
                },
                _ => PageHeading::default(),
            })
        }

        /// A shipped order's edit page says it has left.
        async fn record_heading(
            operation: Operation,
            order: &Order,
            _user: &User,
            _: &(),
        ) -> laravel::Result<PageHeading> {
            Ok(match operation {
                Operation::Edit if order.status == OrderStatus::Shipped => PageHeading {
                    subheading: Some(
                        "This order has shipped: a change reaches the customer's receipt only.".into(),
                    ),
                    ..PageHeading::default()
                },
                _ => PageHeading::default(),
            })
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
    //#endregion resources/labels-and-urls/6
}

pub mod register_configured_resource {
    //#region resources/labels-and-urls/7
    use halogen::ResourceConfiguration;
    use halogen::form::{Form, TextInput};
    use halogen::i18n::Label;
    use halogen::table::{SelectFilter, Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// The lists of orders: every order, and the packing queue, the orders paid for and
    /// waiting to be packed, which no order starts in.
    #[derive(Default)]
    pub enum OrderList {
        #[default]
        All,
        Packing,
    }

    impl ResourceConfiguration for OrderList {
        fn slug(&self) -> Option<&str> {
            match self {
                Self::All => None,
                Self::Packing => Some("packing-queue"),
            }
        }

        fn plural_model_label(&self) -> Option<Label> {
            match self {
                Self::All => None,
                Self::Packing => Some("orders to pack".into()),
            }
        }

        fn navigation_label(&self) -> Option<Label> {
            match self {
                Self::All => None,
                Self::Packing => Some("Packing queue".into()),
            }
        }

        fn has_create_page(&self) -> bool {
            matches!(self, Self::All)
        }
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        configuration = OrderList,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn query(
            query: Builder<Order>,
            _user: Option<&User>,
            list: &OrderList,
        ) -> Builder<Order> {
            match list {
                OrderList::All => query,
                OrderList::Packing => {
                    query.filter(Order::status.eq(OrderStatus::Processing))
                }
            }
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number).required().max_length(20)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).sortable().searchable()])
        }

        fn configured_table(table: Table<Order>, list: &OrderList) -> Table<Order> {
            let table = Self::table(table);
            match list {
                OrderList::All => {
                    table.filters([SelectFilter::new(Order::status).enum_options()])
                }
                OrderList::Packing => table,
            }
        }
    }
    //#endregion resources/labels-and-urls/7
}

pub mod register_configured_resource_2 {
    use super::register_configured_resource::{OrderList, OrderResource};
    //#region resources/labels-and-urls/8
    use halogen::{Panel, ResourcePage};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<OrderResource>()
            .configured_resource(OrderResource::with_configuration(OrderList::Packing))
    }

    /// The URL of the packing queue's list, at `packing-queue` under the panel's path.
    pub fn packing_queue() -> laravel::Result<String> {
        OrderResource::configured_url(&OrderList::Packing, ResourcePage::Index)
    }

    pub fn queue_in<P: halogen::PanelId>() -> laravel::Result<String> {
        OrderResource::configured_url_in::<P>(&OrderList::Packing, ResourcePage::Index)
    }
    //#endregion resources/labels-and-urls/8
}

pub mod link_record_pages {
    //#region resources/labels-and-urls/linking-1
    use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// `notification` about `order`, with a link to the order.
    pub fn about_order(
        notification: Notification,
        order: &Order,
    ) -> laravel::Result<Notification> {
        let url = OrderResource::url(ResourcePage::Edit(&order.number))?;
        Ok(notification
            .body(format!("Order #{}", order.number))
            .status(Status::Info)
            .icon(Icon::ShoppingCart)
            .actions([NotificationAction::new("Open the order")
                .url(url)
                .mark_as_read()]))
    }
    //#endregion resources/labels-and-urls/linking-1
}

pub mod retain_panel_tenant_context {
    //#region resources/labels-and-urls/linking-3
    use halogen::ResourcePage;

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// The order in the warehouse's panel, whose ID type is `Warehouse`.
    pub fn in_the_warehouse(order: &Order) -> laravel::Result<String> {
        OrderResource::url_in::<Warehouse>(ResourcePage::Edit(&order.number))
    }

    pub fn warehouse_links(order: &Order) -> laravel::Result<[String; 3]> {
        Ok([
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)?,
            OrderResource::url_in::<Warehouse>(ResourcePage::Create)?,
            OrderResource::url_in::<Warehouse>(ResourcePage::View(&order.number))?,
        ])
    }
    //#endregion resources/labels-and-urls/linking-3
    #[derive(Debug, Default)]
    pub struct Warehouse;
    impl halogen::PanelId for Warehouse {
        const ID: &'static str = "warehouse";
    }
}

pub mod open_action_modal {
    //#region resources/labels-and-urls/linking-4
    use crate::admin::actions::MarkAsShipped;
    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    /// Open the shipping action for this order.
    pub fn ship_link(order: &Order) -> laravel::Result<String> {
        OrderResource::action_url::<MarkAsShipped>(&order.number)
    }
    //#endregion resources/labels-and-urls/linking-4
}

pub mod prefill_creation {
    //#region resources/labels-and-urls/linking-5
    use crate::admin::resources::OrderResource;
    use crate::models::{Customer, Order};

    /// The order form, with `customer` chosen.
    pub fn new_order_for(customer: &Customer) -> laravel::Result<String> {
        OrderResource::create_url_with(|data| {
            data.insert(Order::customer_id, customer.id)
        })
    }
    //#endregion resources/labels-and-urls/linking-5
}

pub mod link_filtered_list {
    //#region resources/labels-and-urls/filtered-list
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::ListUrl;

    use crate::admin::resources::ProductResource;
    use crate::models::Category;

    pub fn table(table: Table<Category>) -> Table<Category> {
        table.columns((
            TextColumn::new(Category::name).sortable().searchable(),
            TextColumn::count(Category::products)
                .label("Products")
                .url_with(|category: &Category| {
                    ListUrl::<ProductResource>::new()
                        .filter_named("category", category.id.to_string().as_str())
                        .url()
                        .ok()
                }),
        ))
    }
    //#endregion resources/labels-and-urls/filtered-list
}

pub mod middleware_stack {
    //#region resources/labels-and-urls/routes-1
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_providers(|providers| {
            providers.add(crate::admin::panel());
        })
    }
    //#endregion resources/labels-and-urls/routes-1
}

pub mod resources_routes {
    //#region resources/labels-and-urls/routes-2
    use halogen::ResourcePage;

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    pub fn edit_order(order: &Order) -> laravel::Result<String> {
        OrderResource::url(ResourcePage::Edit(&order.number))
    }

    pub fn order_links(order: &Order) -> laravel::Result<[String; 3]> {
        Ok([
            OrderResource::url(ResourcePage::Index)?,
            OrderResource::url(ResourcePage::Create)?,
            OrderResource::url(ResourcePage::View(&order.number))?,
        ])
    }
    //#endregion resources/labels-and-urls/routes-2
}

pub mod hidden {
    use crate::models::{Order, OrderPolicy};
    use halogen::table::{Table, TextColumn};

    //#region resources/labels-and-urls/hidden
    #[halogen::resource(model = Order, policy = OrderPolicy, navigation = false)]
    //#endregion resources/labels-and-urls/hidden
    impl halogen::ResourceHooks for OrderResource {
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }
    }
}
