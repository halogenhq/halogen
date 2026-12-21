//! The samples of docs/tables/layout.md.

pub mod word_list {
    //#region tables/layout/empty-state-1
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name),))
                .empty_state_heading("No products in the catalog")
                .empty_state_description("Products show here once an admin adds them.")
                .empty_state_icon(Icon::PackageOpen)
        }
    }
    //#endregion tables/layout/empty-state-1
}

pub mod offer_action_fills_list {
    //#region tables/layout/empty-state-2
    use halogen::action::{Actions, ResourceAction};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use halogen::{Action, ActionDefinition, ActionResult, Icon};
    use laravel::auth::Access;

    use crate::models::{Product, ProductPolicy, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required(),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name),))
                .empty_state_action::<SyncSupplierCatalog>()
        }

        fn index_header_actions(actions: Actions<Self>, _: &()) -> Actions<Self> {
            actions.add_resource_action::<SyncSupplierCatalog>()
        }
    }

    /// Pulls the supplier's catalog into the shop's products, as drafts.
    #[derive(Action)]
    pub struct SyncSupplierCatalog;

    impl ResourceAction<ProductResource> for SyncSupplierCatalog {
        type Input = ();

        fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
            definition
                .label("Sync supplier catalog")
                .icon(Icon::RefreshCw)
        }

        async fn authorize(user: &User) -> laravel::Result<Access> {
            Ok(ProductPolicy::create(user))
        }

        async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
            let synced = supplier::sync_catalog().await?;
            Ok(ActionResult::success(format!(
                "{synced} products synced as drafts."
            )))
        }
    }
    //#endregion tables/layout/empty-state-2
    mod supplier {
        pub async fn sync_catalog() -> laravel::Result<usize> {
            Ok(0)
        }
    }
}

pub mod draw_own_component {
    //#region tables/layout/empty-state-3
    use halogen::HookComponent;
    use serde::Serialize;

    /// What `CatalogEmpty` receives as `props`.
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CatalogEmptyProps {
        /// Where the guide to setting up the catalog lives.
        pub guide_url: String,
    }

    pub struct CatalogEmpty;

    impl HookComponent for CatalogEmpty {
        const COMPONENT: &'static str = "CatalogEmpty";
        type Props = CatalogEmptyProps;
    }
    //#endregion tables/layout/empty-state-3
}

pub mod draw_own_component_2 {
    use crate::models::*;
    use halogen::table::*;
    use serde::Serialize;
    #[derive(Serialize)]
    pub struct CatalogEmptyProps {
        pub guide_url: String,
    }
    pub struct CatalogEmpty;
    impl halogen::HookComponent for CatalogEmpty {
        const COMPONENT: &'static str = "CatalogEmpty";
        type Props = CatalogEmptyProps;
    }
    fn table(table: Table<Product>) -> Table<Product> {
        //#region tables/layout/empty-state-4
        table.empty_state::<CatalogEmpty>(CatalogEmptyProps {
            guide_url: "https://help.example.com/catalog".into(),
        })
        //#endregion tables/layout/empty-state-4
    }
}
