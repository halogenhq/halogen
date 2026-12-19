//! The samples of docs/rust/resources/list-page.md.

pub mod offer_header_actions {
    //#region resources/list-page/1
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

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let cutoff = laravel::now().minus(14.days());
            let unpaid = Order::query()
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
    //#endregion resources/list-page/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod put_widgets_above_list {
    //#region resources/list-page/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::widgets::{WidgetPage, Widgets};

    use crate::admin::widgets::OrdersByStatus;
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
    }
    //#endregion resources/list-page/2
}

pub mod split_list_tabs {
    //#region resources/list-page/3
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
    //#endregion resources/list-page/3

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod explain_empty_list {
    use crate::models::{Order, OrderPolicy};
    use halogen::Icon;
    use halogen::form::Form;
    use halogen::table::{Table, TextColumn};
    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }
        fn table(table: Table<Order>) -> Table<Order> {
            let table = table.columns((TextColumn::new(Order::number),));
            //#region resources/list-page/4
            table
                .empty_state_heading("No orders yet")
                .empty_state_description("Orders show here once a customer checks out.")
                .empty_state_icon(Icon::ShoppingCart)
            //#endregion resources/list-page/4
        }
    }
}

pub mod set_heading_width {
    use crate::models::{Order, OrderPolicy};
    use halogen::Width;
    use halogen::form::Form;
    use halogen::table::{Table, TextColumn};
    //#region resources/list-page/5
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        max_content_width = Width::Full,
        record_title_attribute = Order::number
    )]
    //#endregion resources/list-page/5
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form
        }
        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number),))
        }
    }
}

pub mod add_actions_columns_every {
    //#region resources/list-page/6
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
                additions
                    .add_record_action::<FlagForAdmin>()
                    .add_column(PanelColumn::new("changes", changes).toggleable())
            })
    }

    /// How many changes the activity log holds for each listed record.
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
    //#endregion resources/list-page/6
}

pub mod filter_every_list {
    //#region resources/list-page/tagged-filter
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
    //#endregion resources/list-page/tagged-filter
}
