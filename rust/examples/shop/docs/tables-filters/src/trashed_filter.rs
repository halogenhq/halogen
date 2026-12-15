//! The samples of docs/rust/tables/trashed-filter.md.

pub mod usage {
    //#region tables/trashed-filter/1
    use halogen::action::{
        ActionGroup, Actions, DeleteAction, ForceDeleteAction, RestoreAction,
    };
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn, TrashedFilter};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name,
        soft_deletes = Product::deleted_at
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((TextColumn::new(Product::name).searchable(),))
                .filters((TrashedFilter::new().label("Deleted products"),))
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<DeleteAction>()
                    .add::<RestoreAction>()
                    .add::<ForceDeleteAction>(),
            )
        }
    }
    //#endregion tables/trashed-filter/1
}

pub mod restoring_deleting_good {
    //#region tables/trashed-filter/3
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User};

    pub struct ProductPolicy;
    #[policy]
    impl ProductPolicy {
        // view_any, create, update and delete, then the two abilities of the trash:

        pub fn restore(user: &User, _product: &Product) -> Access {
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin changes the catalog."),
            }
        }

        pub fn force_delete(user: &User, _product: &Product) -> Access {
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin changes the catalog."),
            }
        }
    }
    //#endregion tables/trashed-filter/3
}
