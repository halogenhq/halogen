//! The samples of docs/reference/resource-methods.md.

pub mod usage {
    //#region resources/definition/1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Icon, Width};

    use crate::admin::Department;
    use crate::models::{Customer, Order, OrderPolicy};

    /// The customers' orders, which the team ships from the list.
    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number,
        version = Order::lock_version,
        navigation_icon = Icon::ShoppingCart,
        navigation_group = Department::Sales,
        navigation_sort = 1,
        max_content_width = Width::Full,
        globally_searchable_attributes = [Order::number, (Order::customer, Customer::name)]
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20)
                    .unique(),
                Select::relationship(Order::customer_id, Customer::name)
                    .searchable()
                    .required(),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number).sortable().searchable()])
        }
    }
    //#endregion resources/definition/1

    pub fn form(form: halogen::form::Form<Order>) -> halogen::form::Form<Order> {
        <OrderResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod clients {
    use halogen::action::Actions;
    use halogen::ai::AiAccess;
    use halogen::api::ApiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::actions::MarkAsShipped;
    use crate::models::{Order, OrderPolicy};

    #[halogen::resource(model = Order, policy = OrderPolicy)]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components([TextInput::new(Order::number)])
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns([TextColumn::new(Order::number)])
        }

        //#region resources/definition/3
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<MarkAsShipped>()
        }

        fn ai() -> AiAccess<Self> {
            AiAccess::read()
                .action::<MarkAsShipped>()
                .without_fields([Order::notes])
                .description("The shop's orders, which the team ships.")
        }

        fn api() -> ApiAccess<Self> {
            ApiAccess::read().without_fields([Order::notes])
        }
        //#endregion resources/definition/3
    }
}

pub mod model_resource {
    //#region resources/definition/model-resource
    use std::marker::PhantomData;

    use halogen::{
        Action, ActionDefinition, ActionResult, ModelResource, RecordAbility,
        ResourcePage,
    };
    use laravel::auth::Access;

    #[derive(Action)]
    pub struct Discard<R>(PhantomData<fn() -> R>);

    impl<R: ModelResource> Action for Discard<R> {
        type Model = R::Model;
        type User = R::User;
        type Input = ();

        fn definition(
            definition: ActionDefinition<R::Model, ()>,
        ) -> ActionDefinition<R::Model, ()> {
            definition.requires_confirmation()
        }

        async fn authorize(user: &R::User, record: &R::Model) -> laravel::Result<Access> {
            R::check(user, record, RecordAbility::Delete).await
        }

        async fn handle(
            record: &mut R::Model,
            user: &R::User,
            _input: (),
        ) -> laravel::Result<ActionResult> {
            R::delete(user, record).await?;
            let list = R::page_url(ResourcePage::Index)?;
            Ok(ActionResult::success("Discarded.").redirect(list))
        }
    }
    //#endregion resources/definition/model-resource
}
