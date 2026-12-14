//! The samples of docs/rust/actions/built-in-actions.md.

pub mod adjust_built_action {
    //#region actions/built-in-actions/1
    use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};
    use halogen::{Icon, Width};

    use crate::admin::resources::OrderResource;

    fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
        actions.group(
            ActionGroup::new()
                .add_with::<ViewAction>(|definition| {
                    definition
                        .in_modal()
                        .slide_over()
                        .modal_width(Width::Large)
                        .icon(Icon::Eye)
                })
                .add::<EditAction>()
                .add_with::<DeleteAction>(|definition| definition.label("Delete order")),
        )
    }
    //#endregion actions/built-in-actions/1
}

pub mod copy_record {
    //#region actions/built-in-actions/2
    use halogen::action::{
        ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction,
    };

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductStatus};

    fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<ReplicateAction>(|definition| {
                    definition
                        .label("Duplicate as a variant")
                        .excluded_attributes((Product::images,))
                        .mutate_record_data_with(|data, product: &Product| {
                            data.insert(
                                Product::slug,
                                format!("{}-variant", product.slug),
                            );
                            data.insert(Product::sku, format!("{}-V", product.sku));
                            data.insert(Product::status, ProductStatus::Draft);
                        })
                })
                .add::<DeleteAction>(),
        )
    }
    //#endregion actions/built-in-actions/2
}
