//! The samples of docs/customization/render-hooks.md.

pub mod register_hook_module {
    use halogen::{AssetModule, CustomElements, Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::components::{LoginHelp, LoginHelpProps};
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/render-hooks/2
            .render_hook::<LoginHelp>(
                RenderHook::LoginFormAfter,
                LoginHelpProps {
                    contact: "olivia@example.com".into(),
                },
            )
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["LoginHelp"]),
            )
        //#endregion extending/render-hooks/2
    }
}

pub mod limit_pages_resource {
    use halogen::schema::PageComponent;
    use halogen::{AssetModule, CustomElements, Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::components::{PriceNote, PriceNoteProps};
    use crate::admin::resources::ProductResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/render-hooks/3
            .resource::<ProductResource>()
            .render_hook_with::<PriceNote>(RenderHook::PageHeaderHeadingAfter, |hook| {
                hook.props(PriceNoteProps {
                    text: "Prices include sales tax.".into(),
                })
                .resource::<ProductResource>()
                .pages([PageComponent::ResourcesCreate, PageComponent::ResourcesEdit])
            })
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["PriceNote"]),
            )
        //#endregion extending/render-hooks/3
    }
}

pub mod load_props_user {
    use halogen::{AssetModule, CustomElements, HookPage, Panel, RenderHook};
    use halogen_react::React;

    use crate::admin::components::{OrdersToShip, OrdersToShipProps};
    use crate::models::{Order, OrderPolicy, OrderStatus, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/render-hooks/4
            .render_hook_with::<OrdersToShip>(RenderHook::TopbarEnd, |hook| {
                hook.props_with(|_user: User, _page: HookPage| async move {
                    let open = [OrderStatus::Pending, OrderStatus::Processing];
                    let orders = Order::query().filter(Order::status.is_in(open));
                    Ok(OrdersToShipProps {
                        count: orders.count().await?,
                    })
                })
                .visible_for(OrderPolicy::view_any)
            })
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["OrdersToShip"]),
            )
        //#endregion extending/render-hooks/4
    }
}

pub mod read_pages_record {
    use halogen::schema::PageComponent;
    use halogen::{AssetModule, CustomElements, HookPage, Panel, RenderHook};
    use halogen_react::React;
    use serde_json::Value;

    use crate::admin::components::{ProductSales, ProductSalesProps};
    use crate::admin::resources::ProductResource;
    use crate::models::{OrderItem, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region extending/render-hooks/5
            .resource::<ProductResource>()
            .render_hook_with::<ProductSales>(
                RenderHook::PageHeaderHeadingAfter,
                |hook| {
                    hook.props_with(|_user: User, page: HookPage| async move {
                        let order_lines = match page.record_key().and_then(Value::as_i64)
                        {
                            Some(product) => {
                                OrderItem::query()
                                    .filter(OrderItem::product_id.eq(product))
                                    .count()
                                    .await?
                            }
                            None => 0,
                        };
                        Ok(ProductSalesProps { order_lines })
                    })
                    .resource::<ProductResource>()
                    .pages([PageComponent::ResourcesEdit])
                },
            )
            .asset_module(
                AssetModule::new(CustomElements, "/halogen/elements.js")
                    .components(["ProductSales"]),
            )
        //#endregion extending/render-hooks/5
    }
}
