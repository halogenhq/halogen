//! The samples of docs/rust/reference/routes.md.

pub mod middleware_stack {
    //#region reference/routes/1
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure().with_providers(|providers| {
            providers.add(crate::admin::panel());
        })
    }
    //#endregion reference/routes/1
}

pub mod resources_routes {
    //#region reference/routes/2
    use halogen::ResourcePage;

    use crate::admin::resources::OrderResource;
    use crate::models::Order;

    pub fn edit_order(order: &Order) -> laravel::Result<String> {
        OrderResource::url(ResourcePage::Edit(&order.number))
    }
    //#endregion reference/routes/2
}
