//! The samples of docs/resources/activity-log.md.

pub mod define_log_storage {
    //#region resources/activity-log/1
    use halogen::events::{FieldChange, Origin};
    use laravel::db::Json;
    use laravel::model::model;
    use laravel::str::Ulid;
    use laravel::time::Timestamp;

    /// An entry of the shop's activity log: who did what to which record, and what
    /// changed.
    #[model(table = "activity_log")]
    #[derive(halogen::ActivityLogStore)]
    pub struct ActivityEntry {
        pub id: Ulid,
        pub user_id: Option<i64>,
        pub panel: String,
        pub resource: Option<String>,
        pub record_key: Option<String>,
        pub record_title: Option<String>,
        pub event: String,
        pub batch: Option<String>,
        pub tenant: Option<String>,
        pub origin: Option<Json<Origin>>,
        pub changes: Json<Vec<FieldChange>>,
        pub restored_from: Option<String>,
        pub created_at: Timestamp,
    }
    //#endregion resources/activity-log/1
}

pub mod register_storage_access {
    //#region resources/activity-log/2
    use halogen::Panel;
    use halogen_react::React;
    use laravel::auth::policy;
    use laravel::time::ToSpan;

    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;

    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .activity_log_retention(1.year())
    }
    //#endregion resources/activity-log/2
}

pub mod authorize_record_history {
    //#region resources/activity-log/3
    use laravel::auth::policy;

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        /// The staff ship orders; only admins read who changed a total.
        pub fn view_activity(user: &User, _order: &Order) -> bool {
            user.is_admin()
        }
    }
    //#endregion resources/activity-log/3
}

pub mod restore_earlier_values {
    use halogen::form::{Form, TextInput, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy};

    //#region resources/activity-log/restorable
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        version = Order::lock_version,
        restorable
    )]
    //#endregion resources/activity-log/restorable
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().max_length(20),
                Textarea::new(Order::notes).rows(3),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).searchable()])
        }
    }
}

pub mod expose_activity_page {
    //#region resources/activity-log/4
    use halogen::{NavigationItem, Panel};
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::admin::Department;
    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;
    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .navigation_item(NavigationItem::activity().group(Department::Sales).sort(3))
    }
    //#endregion resources/activity-log/4
}

pub mod export_activity_page {
    //#region resources/activity-log/export
    use halogen::Panel;
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;

    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }

        pub fn export_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .activity_log_export(ActivityPolicy::export_activity)
    }
    //#endregion resources/activity-log/export
}

pub mod link_one_members_entries {
    //#region resources/activity-log/6
    use halogen::activity_log::ActivityUrl;
    use halogen::{Icon, NavigationItem, Panel};
    use halogen_react::React;
    use laravel::auth::policy;

    use crate::models::{ActivityEntry, User};
    use crate::policies::AdminPolicy;

    pub struct ActivityPolicy;
    #[policy]
    impl ActivityPolicy {
        pub fn view_activity(user: &User) -> bool {
            user.is_admin()
        }
    }

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .activity_log::<ActivityEntry>()
            .activity_log_page(ActivityPolicy::view_activity)
            .navigation_item(
                NavigationItem::new("My changes")
                    .url_with(|user: &User| ActivityUrl::new().actor(user).url())
                    .icon(Icon::ScrollText)
                    .visible_for(ActivityPolicy::view_activity),
            )
    }
    //#endregion resources/activity-log/6
}

pub mod record_an_actions_own_changes {
    //#region resources/activity-log/reorder-point
    use halogen::events::ActionChange;
    use halogen::form::TextInput;
    use halogen::{Action, ActionDefinition, ActionResult, Input, action};
    use laravel::auth::Access;
    use laravel::db::{self, col, values};
    use serde::{Deserialize, Serialize};

    use crate::models::{Product, ProductPolicy, User};

    /// The units below which the Stock alerts plugin lists a product to reorder.
    #[derive(Input, Serialize, Deserialize)]
    pub struct ReorderPoint {
        pub reorder_below: i32,
    }

    /// Sets a product's reorder point from its row, in the Stock alerts plugin's table.
    #[derive(Action)]
    pub struct SetReorderPoint;

    impl Action for SetReorderPoint {
        type Model = Product;
        type User = User;
        type Input = ReorderPoint;

        fn definition(
            definition: ActionDefinition<Product, ReorderPoint>,
        ) -> ActionDefinition<Product, ReorderPoint> {
            definition.schema([TextInput::new(ReorderPoint::reorder_below)
                .integer()
                .required()])
        }

        async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
            Ok(ProductPolicy::update(user, product))
        }

        async fn handle(
            product: &mut Product,
            _user: &User,
            input: ReorderPoint,
        ) -> laravel::Result<ActionResult> {
            let old: Option<i32> = db::table("stock_alert_reorder_points")
                .filter(col("product_id").eq(product.id))
                .value("reorder_below")
                .await?;
            db::table("stock_alert_reorder_points")
                .upsert(
                    [values! { product_id: product.id, reorder_below: input.reorder_below }],
                    ["product_id"],
                    ["reorder_below"],
                )
                .await?;
            action::changed(ActionChange::new(
                "reorder_below",
                "Reorder point",
                old,
                input.reorder_below,
            ))?;
            Ok(ActionResult::success("Reorder point set."))
        }
    }
    //#endregion resources/activity-log/reorder-point
}

pub mod leave_resource_out {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    //#region resources/activity-log/without
    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        without_activity_log
    )]
    //#endregion resources/activity-log/without
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components([TextInput::new(Category::name).required().max_length(255)])
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns([TextColumn::new(Category::name).searchable()])
        }
    }
}

pub mod mask_a_secret {
    use halogen::action;
    use halogen::events::ActionChange;

    pub fn rotated(old: String, key: String) -> laravel::Result<()> {
        //#region resources/activity-log/secret
        action::changed(
            ActionChange::new("api_key", "Carrier API key", old, key).secret(),
        )?;
        //#endregion resources/activity-log/secret
        Ok(())
    }
}
