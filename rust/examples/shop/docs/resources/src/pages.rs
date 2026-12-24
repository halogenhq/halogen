//! The samples of docs/resources/listing-records.md.

pub mod offer_header_actions {
    //#region resources/pages/1
    use halogen::action::{Actions, ResourceAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;
    use laravel::time::{Dates, ToSpan};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }

        fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
            actions.add_resource_action::<CancelUnpaidOrders>()
        }
    }

    /// Cancels the orders whose payment hasn't cleared in two weeks.
    #[derive(Action)]
    pub struct CancelUnpaidOrders;

    impl ResourceAction<OrderResource> for CancelUnpaidOrders {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Cancel unpaid orders")
                .icon(Icon::CircleX)
                .requires_confirmation()
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin cancels unpaid orders.")
            })
        }

        async fn handle(user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let cutoff = laravel::now().minus(14.days());
            let unpaid = OrderResource::scoped_query(user)?
                .filter(
                    Order::status.eq(OrderStatus::Pending) & Order::placed_at.lt(cutoff),
                )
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
    //#endregion resources/pages/1

    //#region resources/listing-records/transfers
    fn transfers(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.add_import().add_export()
    }
    //#endregion resources/listing-records/transfers

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod put_widgets_above_list {
    //#region resources/pages/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::{WidgetPage, Widgets};

    use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek};
    use crate::models::{Order, OrderPolicy, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }

        fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<OrdersByStatus>(|widget| widget.on(WidgetPage::Index))
        }

        fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets.add_with::<RevenuePerWeek>(|widget| widget.on(WidgetPage::Index))
        }
    }
    //#endregion resources/pages/2
}

pub mod split_list_tabs {
    //#region resources/pages/3
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Tab, Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((TextColumn::new(Order::number).searchable(),))
                .tabs([
                    Tab::new("all"),
                    Tab::new("pending")
                        .icon(Icon::Clock)
                        .filter(Order::status, OrderStatus::Pending),
                    Tab::new("shipped")
                        .icon(Icon::Truck)
                        .filter(Order::status, OrderStatus::Shipped),
                ])
        }
    }
    //#endregion resources/pages/3

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod explain_empty_list {
    use crate::models::{Order, OrderPolicy};
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    #[halogen::resource(model = Order, policy = OrderPolicy, record_title_attribute = Order::number)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            let table = table.columns((TextColumn::new(Order::number),));
            //#region resources/pages/4
            table
                .empty_state_heading("No orders yet")
                .empty_state_description("Orders show here once a customer checks out.")
                .empty_state_icon(Icon::ShoppingCart)
            //#endregion resources/pages/4
        }
    }
}

pub mod set_heading_width {
    use crate::models::{Order, OrderPolicy};
    use halogen::Width;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    //#region resources/pages/5
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        max_content_width = Width::Full,
        record_title_attribute = Order::number
    )]
    //#endregion resources/pages/5
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required(),))
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
}

pub mod add_actions_columns_every {
    //#region resources/pages/6
    use std::collections::BTreeMap;

    use halogen::action::PanelRecordAction;
    use halogen::json::Value;
    use halogen::{
        Action, ActionDefinition, ActionResult, Icon, Notification, Panel, PanelColumn,
        RecordAbility, ResourceIdentity,
    };
    use halogen_react::React;

    use crate::models::{ActivityEntry, Role, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resources_with(|resource, additions| {
                // An order's items list under their order, which is what an admin looks at.
                if resource.parent_model().is_some() {
                    return additions;
                }
                let additions = additions.add_record_action::<FlagForAdmin>();
                // The log keys its entries by ID, as a customer's URL does.
                if resource.slug() != "customers" {
                    return additions;
                }
                additions.add_column(
                    PanelColumn::new("changes", changes)
                        .label("Changes")
                        .placeholder("0")
                        .toggleable()
                        .toggled_hidden_by_default(),
                )
            })
    }

    /// How many changes the activity log holds for each listed customer.
    async fn changes(
        slug: &str,
        keys: &[String],
        _user: Option<&User>,
    ) -> laravel::Result<BTreeMap<String, Value>> {
        let entries = ActivityEntry::query()
            .filter(
                ActivityEntry::resource.eq(slug) & ActivityEntry::record_key.is_in(keys),
            )
            .get()
            .await?;
        let mut counts: BTreeMap<String, u64> = BTreeMap::new();
        for key in entries.into_iter().filter_map(|entry| entry.record_key) {
            *counts.entry(key).or_default() += 1;
        }
        Ok(counts
            .into_iter()
            .map(|(key, count)| (key, Value::from(count)))
            .collect())
    }

    /// Asks the shop's admins to look at a record that seems wrong, from any list.
    #[derive(Action)]
    pub struct FlagForAdmin;

    impl PanelRecordAction<User> for FlagForAdmin {
        type Input = ();

        const ABILITY: RecordAbility = RecordAbility::View;

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition.label("Flag for an admin").icon(Icon::Flag)
        }

        async fn handle(
            user: &User,
            resource: &dyn ResourceIdentity<User>,
            key: &str,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            let admins = User::query()
                .filter(User::role.eq(Role::Admin))
                .get()
                .await?;
            for admin in &admins {
                Notification::new(format!(
                    "{} flagged {} {key}",
                    user.name,
                    resource.slug()
                ))
                .send_to_database(admin)
                .await?;
            }
            Ok(ActionResult::success("The admins will take a look."))
        }
    }
    //#endregion resources/pages/6

    use halogen::action::{PanelBulkAction, PanelResourceAction};

    //#region resources/listing-records/placements
    fn review(panel: Panel<User>) -> Panel<User> {
        panel.resources_with(|_, additions| {
            additions
                .add_header_action::<RequestReview>()
                .add_record_header_action::<FlagForAdmin>()
                .add_bulk_action::<FlagSelection>()
        })
    }

    #[derive(Action)]
    struct RequestReview;

    impl PanelResourceAction<User> for RequestReview {
        type Input = ();

        fn definition(action: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            action.label("Request review")
        }

        async fn handle(
            user: &User,
            resource: &dyn ResourceIdentity<User>,
            _: (),
        ) -> laravel::Result<ActionResult> {
            let message =
                format!("{} asked you to review {}", user.name, resource.slug());
            for admin in User::query()
                .filter(User::role.eq(Role::Admin))
                .get()
                .await?
            {
                Notification::new(message.clone())
                    .send_to_database(&admin)
                    .await?;
            }
            Ok(ActionResult::success("Review requested."))
        }
    }

    #[derive(Action)]
    struct FlagSelection;

    impl PanelBulkAction<User> for FlagSelection {
        type Input = ();
        const ABILITY: RecordAbility = RecordAbility::View;

        fn definition(action: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            action
                .atomic()
                .success_notification_title("Records flagged")
                .failure_notification_title("Could not flag the selection")
        }

        async fn handle(
            user: &User,
            resource: &dyn ResourceIdentity<User>,
            key: &str,
            _: &(),
        ) -> laravel::Result<bool> {
            FlagForAdmin::handle(user, resource, key, ()).await?;
            Ok(true)
        }
    }
    //#endregion resources/listing-records/placements
}

pub mod filter_every_list {
    //#region resources/pages/tagged-filter
    use halogen::{Panel, PanelFilter};
    use halogen_react::React;
    use laravel::db::{self, Builder};

    use crate::models::{Tag, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resources_with(|resource, additions| match resource.slug() {
                "products" => additions.add_filter(
                    PanelFilter::new("tagged", tagged)
                        .label("Tagged")
                        .placeholder("Choose tags")
                        .always_visible()
                        .multiple()
                        .search_results_with(tags_matching)
                        .option_labels_with(tag_labels),
                ),
                _ => additions,
            })
    }

    /// The products of the chosen tags, from the `product_tag` join table.
    fn tagged(_slug: &str, tags: &[String], _user: Option<&User>) -> Builder {
        db::table("product_tag")
            .select(["product_id"])
            .filter(db::col("tag_id").is_in(ids(tags)))
    }

    /// The first 50 tags whose name holds `search`, by name.
    async fn tags_matching(search: String) -> laravel::Result<Vec<(i64, String)>> {
        let tags = Tag::query()
            .filter(Tag::name.contains(search))
            .order_by(Tag::name.asc())
            .limit(50)
            .get()
            .await?;
        Ok(tags.into_iter().map(|tag| (tag.id, tag.name)).collect())
    }

    /// The chosen tags that still exist.
    async fn tag_labels(keys: Vec<String>) -> laravel::Result<Vec<(i64, String)>> {
        let tags = Tag::query().filter(Tag::id.is_in(ids(&keys))).get().await?;
        Ok(tags.into_iter().map(|tag| (tag.id, tag.name)).collect())
    }

    fn ids(keys: &[String]) -> Vec<i64> {
        keys.iter().filter_map(|key| key.parse().ok()).collect()
    }
    //#endregion resources/pages/tagged-filter

    //#region resources/listing-records/fixed-tags
    fn featured_tags() -> PanelFilter<User> {
        PanelFilter::new("tagged", tagged).options([(1, "Wireless"), (4, "Gift idea")])
    }
    //#endregion resources/listing-records/fixed-tags
}

pub mod choose_destination {
    //#region resources/creating-records/form
    use halogen::action::{Actions, ResourceUrlAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{ResourcePage, Width};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name,
        without_sticky_form_actions
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn create_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add_resource_url(
                ResourceUrlAction::new("All customers")
                    .url_with(|_| Self::url(ResourcePage::Index)),
            )
        }

        fn form(form: Form<Customer>) -> Form<Customer> {
            form.max_width(Width::Large).components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
                .columns((TextColumn::new(Customer::name).searchable(),))
                .without_create_another()
        }
    }
    //#endregion resources/creating-records/form
}

pub mod choose_save_destinations {
    use halogen::ResourcePage;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Notification, Status};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        //#region resources/pages/create-page-1
        fn create_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
            ResourcePage::Index
        }
        //#endregion resources/pages/create-page-1

        //#region resources/creating-records/notification
        fn created_notification(customer: &Customer) -> Option<Notification> {
            Some(Self::welcome(&customer.name))
        }
        //#endregion resources/creating-records/notification
        //#region resources/pages/edit-page-1
        fn edit_page_redirect(_customer: &Customer) -> ResourcePage<'_, i64> {
            ResourcePage::Index
        }

        //#endregion resources/pages/edit-page-1
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
    impl CustomerResource {
        //#region resources/creating-records/welcome
        pub fn welcome(name: &str) -> Notification {
            Notification::new("Customer created")
                .status(Status::Success)
                .body(name.to_owned())
        }
        //#endregion resources/creating-records/welcome
    }
}

pub mod choose_save_destinations_2 {
    use crate::models::User;
    use crate::policies::AdminPolicy;
    use halogen::{Panel, RedirectPage};
    use halogen_react::React;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/pages/edit-page-2
            .resource_create_page_redirect(RedirectPage::View)
            .resource_edit_page_redirect(RedirectPage::Index)
        //#endregion resources/pages/edit-page-2
    }
}

pub mod word_save_confirmation {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Notification, Status};

    use crate::models::{Product, ProductPolicy, ProductStatus};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        //#region resources/pages/edit-page-3
        fn saved_notification(product: &Product) -> Option<Notification> {
            Some(saved(
                &product.name,
                product.status == ProductStatus::Active,
            ))
        }
        //#endregion resources/pages/edit-page-3

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#region resources/editing-records/message
    pub fn saved(name: &str, active: bool) -> Notification {
        let body = if active {
            format!("{name} is live in the store.")
        } else {
            name.to_owned()
        };
        Notification::new("Product saved")
            .status(Status::Success)
            .body(body)
    }
    //#endregion resources/editing-records/message
}

pub mod narrow_short_form {
    use halogen::Width;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    //#region resources/editing-records/unchecked
    #[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name, without_version_check)]
    //#endregion resources/editing-records/unchecked
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            //#region resources/pages/edit-page-4
            form.max_width(Width::FourExtraLarge).components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
            //#endregion resources/pages/edit-page-4
        }
        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
}

pub mod add_header_actions {
    //#region resources/pages/edit-page-5
    use halogen::action::{Actions, DeleteAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }

        fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<CancelOrder>().add::<DeleteAction>()
        }
    }

    /// Cancels an order that hasn't shipped.
    #[derive(Action)]
    pub struct CancelOrder;

    impl Action<OrderResource> for CancelOrder {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Order, ()>,
        ) -> ActionDefinition<Order, ()> {
            definition.icon(Icon::CircleX).requires_confirmation()
        }

        async fn authorize(_user: &User, order: &Order) -> laravel::Result<Access> {
            Ok(if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("Only a pending or processing order is cancelled.")
            })
        }

        async fn handle(
            order: &mut Order,
            _user: &User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            order.update().status(OrderStatus::Cancelled).await?;
            Ok(ActionResult::success(format!(
                "Order #{} cancelled.",
                order.number
            )))
        }
    }
    //#endregion resources/pages/edit-page-5

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod lock_records_form {
    //#region resources/pages/edit-page-6
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        async fn form_locked(order: &Order, _user: &User) -> Option<String> {
            let reason = match order.status {
                OrderStatus::Delivered => "This order was delivered, so it can't change.",
                OrderStatus::Cancelled => "This order was cancelled, so it can't change.",
                _ => return None,
            };
            Some(reason.to_owned())
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/pages/edit-page-6
}

pub mod save_one_section_own {
    //#region resources/pages/edit-page-7
    use halogen::action::SaveSectionAction;
    use halogen::form::{Form, RichEditor, Section, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                Section::new("Details").schema((
                    TextInput::new(Product::name).required().max_length(255),
                    RichEditor::new(Product::description),
                )),
                Section::new("Pricing & inventory")
                    .columns(2)
                    .footer_actions([SaveSectionAction])
                    .schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0),
                        TextInput::new(Product::stock).min_value(0).suffix("units"),
                    )),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion resources/pages/edit-page-7

    pub fn form(form: halogen::form::Form<Product>) -> halogen::form::Form<Product> {
        <ProductResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod build_read_only_summary {
    //#region resources/pages/view-page-1
    use halogen::entries::{Infolist, RepeatableEntry, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasOptions};

    use crate::models::{Customer, Order, OrderItem, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
            infolist.columns(2).components((
                TextEntry::relationship(Order::customer, Customer::name)
                    .label("Customer"),
                TextEntry::new(Order::status)
                    .badge()
                    .labels(OrderStatus::options())
                    .colors(OrderStatus::colors()),
                TextEntry::new(Order::total).money("USD"),
                TextEntry::new(Order::placed_at).label("Placed").date_time(),
                TextEntry::new(Order::shipping_country).label("Ships to"),
                TextEntry::new(Order::shipped_at)
                    .date_time()
                    .placeholder("Not shipped yet"),
                RepeatableEntry::relationship(Order::items)
                    .label("Items")
                    .grid(2)
                    .schema((
                        TextEntry::new(OrderItem::quantity),
                        TextEntry::new(OrderItem::unit_price)
                            .label("Each")
                            .money("USD"),
                    ))
                    .column_span_full(),
                TextEntry::new(Order::notes)
                    .placeholder("No notes")
                    .column_span_full(),
            ))
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/pages/view-page-1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod separate_reading_editing {
    //#region resources/pages/view-page-2
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn view(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(user: &User, order: &Order) -> bool {
            user.is_admin() || order.status.is_open()
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }
    }
    //#endregion resources/pages/view-page-2
}

pub mod separate_reading_editing_2 {
    use crate::models::User;
    use laravel::auth::policy;
    pub struct OrderPolicy;
    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }
        pub fn view(_user: &User, _order: &Order) -> bool {
            true
        }
        pub fn create(_user: &User) -> bool {
            true
        }
        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }
        pub fn delete(_user: &User, _order: &Order) -> bool {
            true
        }
    }
    //#region resources/pages/view-page-3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::Order;

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion resources/pages/view-page-3

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod place_record_operations_header {
    //#region resources/pages/view-page-4
    use halogen::Icon;
    use halogen::action::{Actions, EditAction, UrlAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn view_header_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add_url(packing_slip()).add::<EditAction>()
        }

        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).required().max_length(20),))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }

    /// The order's packing slip, which the store's site renders for printing.
    pub fn packing_slip() -> UrlAction<Order> {
        UrlAction::new("Packing slip")
            .icon(Icon::Printer)
            .url_with(|order: &Order| format!("/orders/{}/packing-slip", order.number))
            .open_url_in_new_tab()
    }
    //#endregion resources/pages/view-page-4

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod read_without_leaving_list {
    //#region resources/pages/view-page-5
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required().max_length(255),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name).searchable(),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add_with::<ViewAction>(|definition| definition.in_modal())
                    .add::<EditAction>()
                    .add::<DeleteAction>(),
            )
        }
    }
    //#endregion resources/pages/view-page-5
}

pub mod customers_without_neighbours {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    //#region resources/pages/view-page-without-record-navigation
    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        without_record_navigation,
        record_title_attribute = Customer::name
    )]
    //#endregion resources/pages/view-page-without-record-navigation
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((TextInput::new(Customer::name).required().max_length(255),))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }
}
