//! The samples of docs/resources/deleting-records.md.

pub mod store_deletion_time {
    //#region resources/soft-deletes/1
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .alter("customers", |table| {
                table.soft_deletes();
            })
            .await
    }
    //#endregion resources/soft-deletes/1
}

pub mod authorize_recovery_erasure {
    //#region resources/soft-deletes/2
    use laravel::auth::{Access, policy};

    use crate::models::{Customer, User};

    pub struct CustomerPolicy;

    #[policy]
    impl CustomerPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _customer: &Customer) -> bool {
            true
        }

        pub fn delete(user: &User, _customer: &Customer) -> Access {
            admin(user, "Only an admin deletes a customer.")
        }

        pub fn restore(user: &User, _customer: &Customer) -> Access {
            admin(user, "Only an admin restores a customer.")
        }

        pub fn force_delete(user: &User, _customer: &Customer) -> Access {
            admin(user, "Only an admin deletes a customer for good.")
        }
    }

    fn admin(user: &User, denial: &'static str) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny(denial)
        }
    }
    //#endregion resources/soft-deletes/2
}

pub mod configure_resource {
    //#region resources/soft-deletes/3
    use halogen::action::{
        ActionGroup, Actions, BulkActions, DeleteAction, DeleteBulkAction, EditAction,
        ForceDeleteAction, ForceDeleteBulkAction, RestoreAction, RestoreBulkAction,
    };
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn, TrashedFilter};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name,
        soft_deletes = Customer::deleted_at
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table
                .columns((TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .searchable(),))
                .filters((TrashedFilter::new().label("Deleted customers"),))
        }

        //#region resources/listing-records/restore
        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.group(
                ActionGroup::new()
                    .add::<EditAction>()
                    .add::<DeleteAction>()
                    .add::<RestoreAction>()
                    .add::<ForceDeleteAction>(),
            )
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions
                .add::<DeleteBulkAction>()
                .add::<RestoreBulkAction>()
                .add::<ForceDeleteBulkAction>()
        }
        //#endregion resources/listing-records/restore
    }
    //#endregion resources/soft-deletes/3

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod usage {
    //#region resources/soft-deletes/trashed-filter-1
    use halogen::action::{
        ActionGroup, Actions, DeleteAction, ForceDeleteAction, RestoreAction,
    };
    use halogen::form::{Form, TextInput};
    use halogen::table::{FiltersLayout, Table, TextColumn, TrashedFilter};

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
                .filters_layout(FiltersLayout::AboveContent)
                .filters((TrashedFilter::new()
                    .name("deleted")
                    .label("Deleted products")
                    .always_visible(),))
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
    //#endregion resources/soft-deletes/trashed-filter-1
}

pub mod restoring_deleting_good {
    //#region resources/soft-deletes/trashed-filter-3
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User};

    pub struct ProductPolicy;
    #[policy]
    impl ProductPolicy {
        // view_any, create, update and delete, then the two abilities of the trash:

        pub fn restore(user: &User, _product: &Product) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the catalog.")
            }
        }

        pub fn force_delete(user: &User, _product: &Product) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin changes the catalog.")
            }
        }
    }
    //#endregion resources/soft-deletes/trashed-filter-3
}
