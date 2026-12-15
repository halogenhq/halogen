//! The samples of docs/rust/tenancy/billing.md.

pub mod implement_billing_adapter_2 {
    //#region tenancy/billing/2
    use halogen::Panel;
    use halogen_react::React;

    use crate::billing::Subscriptions;
    use crate::models::{Store, User};
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .tenant::<Store>()
            .tenant_billing_provider(Subscriptions)
            .requires_tenant_subscription()
    }
    //#endregion tenancy/billing/2
}

pub mod override_resource_page {
    //#region tenancy/billing/3
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Category, CategoryPolicy};

    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        without_tenant_scope,
        requires_tenant_subscription = false, // [!code ++]
        simple,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((TextInput::new(Category::name).required(),))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((TextColumn::new(Category::name),))
        }
    }
    //#endregion tenancy/billing/3
}
