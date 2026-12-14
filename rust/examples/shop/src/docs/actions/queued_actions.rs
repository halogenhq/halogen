//! The samples of docs/rust/actions/queued-actions.md.

pub mod queue_action {
    //#region actions/queued-actions/1
    use halogen::{Action, ActionDefinition, BulkAction, Icon};
    use laravel::auth::Access;

    use crate::admin::resources::ProductResource;
    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    /// Takes the selected products off the store, a chunk of them at a time on the queue.
    #[derive(Action)]
    pub struct ArchiveSelected;

    impl BulkAction<ProductResource> for ArchiveSelected {
        type Input = ();

        fn definition(
            definition: ActionDefinition<Product>,
        ) -> ActionDefinition<Product> {
            definition
                .label("Archive")
                .icon(Icon::Archive)
                .requires_confirmation()
                .visible_with(|product: &Product| {
                    product.status != ProductStatus::Archived
                })
                .queued()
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
    //#endregion actions/queued-actions/1
}
