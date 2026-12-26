//! The samples of docs/ai-and-api/resource-access.md.

use halogen::action::{Actions, AttachAction, DetachAction};
use halogen::form::{Form, TextInput};
use halogen::relation_manager::HeaderActions;
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{Product, ProductPolicy, Tag, User};

pub mod orders {
    //#region integrations/resource-access/orders
    use halogen::action::{Actions, BulkActions, DeleteAction};
    use halogen::ai::AiAccess;
    use halogen::form::{Form, Textarea};
    use halogen::table::{Table, TextColumn};

    use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([Textarea::new(Order::notes)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((
                TextColumn::new(Order::number),
                TextColumn::new(Order::status),
            ))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<MarkAsShipped>().add::<DeleteAction>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<MarkSelectedAsShipped>()
        }

        fn ai() -> AiAccess<Self> {
            AiAccess::read()
                .description("Orders awaiting shipment or already with the carrier.")
                .delete()
                .action::<MarkAsShipped>()
                .bulk_action::<MarkSelectedAsShipped>()
                .without_fields([Order::notes])
        }
    }
    //#endregion integrations/resource-access/orders
}

pub mod writes {
    use halogen::ai::AiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(model = Category, policy = CategoryPolicy)]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required(),
                TextInput::new(Category::slug).required().unique(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns([TextColumn::new(Category::name)])
        }

        //#region integrations/resource-access/writes
        fn ai() -> AiAccess<Self> {
            AiAccess::read().create().update()
        }
        //#endregion integrations/resource-access/writes
    }
}

pub mod closed {
    use halogen::ai::AiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(model = Customer, policy = CustomerPolicy)]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components([TextInput::new(Customer::name).required()])
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns([TextColumn::new(Customer::name)])
        }

        //#region integrations/resource-access/closed
        fn ai() -> AiAccess<Self> {
            AiAccess::none()
        }
        //#endregion integrations/resource-access/closed
    }
}

/// Adds the units that arrived to a product's stock.
#[derive(Action)]
pub struct Restock;

#[derive(Input, Serialize, Deserialize)]
pub struct RestockInput {
    pub quantity: i32,
}

impl Action for Restock {
    type Model = Product;
    type User = User;
    type Input = RestockInput;

    fn definition(
        definition: ActionDefinition<Product, RestockInput>,
    ) -> ActionDefinition<Product, RestockInput> {
        definition.schema([TextInput::new(RestockInput::quantity)
            .label("Units received")
            .required()
            .min_value(1)
            .max_value(10_000)])
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        input: RestockInput,
    ) -> laravel::Result<ActionResult> {
        let stock = product.stock + input.quantity;
        product.update().stock(stock).await?;
        Ok(ActionResult::success("Stock added."))
    }
}

pub mod describe_action {
    use halogen::action::Actions;
    use halogen::ai::AiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use super::{Restock, RestockInput};
    use crate::models::{Product, ProductPolicy};

    //#region integrations/resource-access/tool-input
    use halogen::Input;
    use serde::{Deserialize, Serialize};

    #[derive(Input, Serialize, Deserialize)]
    #[serde(deny_unknown_fields)]
    pub struct Delivery {
        pub cartons: i32,
    }

    impl From<Delivery> for RestockInput {
        fn from(delivery: Delivery) -> Self {
            Self {
                quantity: delivery.cartons * 12,
            }
        }
    }
    //#endregion integrations/resource-access/tool-input

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<Restock>()
        }

        //#region integrations/resource-access/describe-action
        fn ai() -> AiAccess<Self> {
            AiAccess::read().action_with::<Restock>(|tool| {
                tool.description("Add a delivery to the stock. A carton holds 12 units.")
                    .input::<Delivery>()
            })
        }
        //#endregion integrations/resource-access/describe-action
    }
}

/// The tags of a product, which its page attaches and detaches.
#[halogen::relation_manager(relationship = Product::tags, record_title_attribute = Tag::name)]
impl halogen::RelationManagerHooks for TagsRelationManager {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components([TextInput::new(Tag::name).required()])
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns([TextColumn::new(Tag::name)])
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<AttachAction>()
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DetachAction>()
    }
}

pub mod relationships {
    use halogen::ai::AiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use super::TagsRelationManager;
    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }

        //#region integrations/resource-access/relationships
        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<TagsRelationManager>()
        }

        fn ai() -> AiAccess<Self> {
            AiAccess::read().relation_manager::<TagsRelationManager>()
        }
        //#endregion integrations/resource-access/relationships
    }
}

pub mod panel_action {
    use halogen::Panel;
    use halogen::ai::Mcp;
    use halogen::api::Api;
    use halogen::assistant::Assistant;

    use panels::navigation::add_links_actions::CancelUnpaidOrders;

    use crate::models::User;

    //#region integrations/resource-access/panel-action
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel
            .action::<CancelUnpaidOrders>()
            .assistant(Assistant::new().action::<CancelUnpaidOrders>())
            .mcp(Mcp::new().action::<CancelUnpaidOrders>())
            .api(Api::new().action::<CancelUnpaidOrders>())
    }
    //#endregion integrations/resource-access/panel-action
}

pub mod open_panel {
    use halogen::Panel;

    use crate::models::User;

    //#region integrations/resource-access/open-panel
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.resources_with(|_, additions| additions.open_to_ai())
    }
    //#endregion integrations/resource-access/open-panel
}

pub mod open_plugin {
    use halogen::Panel;

    use crate::models::User;

    //#region integrations/resource-access/open-plugin
    pub fn panel(panel: Panel<User>) -> Panel<User> {
        panel.resources_with(|resource, additions| match resource.slug() {
            "suppliers" => additions.open_to_ai(),
            _ => additions,
        })
    }
    //#endregion integrations/resource-access/open-plugin
}
