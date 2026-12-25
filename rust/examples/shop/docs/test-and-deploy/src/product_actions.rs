//! The products that the action tests of docs/testing/actions-and-accounts.md run on: Shop's
//! own actions ask for no input and never wait for the queue.

use halogen::action::{Actions, BulkActions};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Action, ActionDefinition, ActionResult, BulkAction, Input, Panel};
use halogen_react::React;
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::{DatabaseNotification, Product, ProductPolicy, ProductStatus, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .resource::<ProductResource>()
}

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

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<ArchiveSelected>()
    }
}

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
        definition
            .schema([TextInput::new(RestockInput::quantity)
                .required()
                .min_value(1)])
            .fill_with(|_product: &Product, _user: &User| RestockInput { quantity: 10 })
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
        Ok(ActionResult::success(format!(
            "{} restocked.",
            product.name
        )))
    }
}

#[derive(Action)]
pub struct ArchiveSelected;

impl BulkAction for ArchiveSelected {
    type Model = Product;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<Product>) -> ActionDefinition<Product> {
        definition.label("Archive").queued()
    }

    async fn authorize(user: &User, product: &Product) -> laravel::Result<Access> {
        Ok(ProductPolicy::update(user, product))
    }

    async fn handle(
        product: &mut Product,
        _user: &User,
        _input: &(),
    ) -> laravel::Result<()> {
        product.update().status(ProductStatus::Archived).await
    }
}
