//! The samples of docs/rust/actions/url-actions.md.

pub mod add_url_action {
    //#region actions/url-actions/1
    use halogen::Icon;
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, UrlAction};

    use crate::admin::resources::{CustomerResource, OrderResource};
    use crate::models::{Customer, Order};

    fn email() -> UrlAction<Customer> {
        UrlAction::new("Email")
            .icon(Icon::Mail)
            .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
    }

    fn new_order() -> UrlAction<Customer> {
        UrlAction::new("New order")
            .icon(Icon::ShoppingCart)
            .url_with(|customer: &Customer| {
                OrderResource::create_url_with(|data| {
                    data.insert(Order::customer_id, customer.id);
                    data.insert(Order::shipping_country, customer.country.clone());
                })
                .ok()
            })
    }

    fn record_actions(actions: Actions<CustomerResource>) -> Actions<CustomerResource> {
        actions.add_url(email()).group(
            ActionGroup::new()
                .add_url(new_order())
                .add::<EditAction>()
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/url-actions/1
}

pub mod place {
    //#region actions/url-actions/2
    use halogen::action::UrlAction;
    use halogen::entries::TextEntry;

    use crate::models::Customer;

    fn email() -> UrlAction<Customer> {
        UrlAction::new("Email")
            .url_with(|customer: &Customer| Some(format!("mailto:{}", customer.email)))
    }

    fn entry() -> TextEntry<Customer, String> {
        TextEntry::new(Customer::email).suffix_url_action(email())
    }
    //#endregion actions/url-actions/2
}

pub mod show_only_users_who {
    //#region actions/url-actions/3
    use halogen::Icon;
    use halogen::action::UrlAction;

    use crate::admin::resources::ProductResource;
    use crate::models::{Category, Product, ProductPolicy};

    fn add_product() -> UrlAction<Category> {
        UrlAction::new("Add product")
            .icon(Icon::Plus)
            .url_with(|category: &Category| {
                ProductResource::create_url_with(|data| {
                    data.insert(Product::category_id, category.id);
                })
                .ok()
            })
            .visible_for(ProductPolicy::create)
    }
    //#endregion actions/url-actions/3
}

pub mod open_list_header {
    //#region actions/url-actions/5
    use halogen::action::{Actions, ResourceUrlAction};
    use halogen::widgets::ListUrl;
    use halogen::{Badge, Color, Icon};

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    fn drafts() -> ResourceUrlAction<ProductResource> {
        ResourceUrlAction::new("Drafts")
            .icon(Icon::Pencil)
            .badge()
            .color(Color::Gray)
            .url_with(|_user: &User| {
                ListUrl::<ProductResource>::new()
                    .filter(Product::status, "draft")
                    .url()
            })
            .visible_for(ProductPolicy::create)
            .count_badge_with(|user: User| async move {
                let drafts = ProductResource::scoped_query(&user)?
                    .filter(Product::status.eq(ProductStatus::Draft))
                    .count()
                    .await?;
                Ok((drafts > 0).then(|| Badge::new(drafts)))
            })
    }

    fn index_header_actions(
        actions: Actions<ProductResource>,
        _: &(),
    ) -> Actions<ProductResource> {
        actions.add_resource_url(drafts())
    }
    //#endregion actions/url-actions/5
}
