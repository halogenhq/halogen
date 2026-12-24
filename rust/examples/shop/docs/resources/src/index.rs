//! The samples of docs/resources/index.md.

pub mod record_workflow {
    //#region resources/index/2
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name).sortable().searchable(),
                TextColumn::new(Customer::country).sortable(),
                TextColumn::count(Customer::orders)
                    .label("Orders")
                    .sortable(),
            ))
        }
    }
    //#endregion resources/index/2

    pub fn form(form: halogen::form::Form<Customer>) -> halogen::form::Form<Customer> {
        <CustomerResource as halogen::ResourceHooks>::form(form)
    }
}

pub mod generated_resource {
    //#region resources/index/create-a-resource-3
    use halogen::form::{CheckboxList, DateTimePicker, Form, TagsInput, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use crate::admin::relation_managers::OrdersRelationManager;
    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email)
                    .email()
                    .required()
                    .max_length(255)
                    .unique(),
                TextInput::new(Customer::phone).max_length(32),
                TextInput::new(Customer::country).required().max_length(100),
                TextInput::new(Customer::region).max_length(100),
                DateTimePicker::new(Customer::birthday),
                CheckboxList::new(Customer::newsletters).enum_options(),
                TextInput::new(Customer::discount),
                TagsInput::new(Customer::tags),
                CheckboxList::new(Customer::contact_channels).enum_options(),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::id).label("ID").sortable(),
                TextColumn::new(Customer::name).sortable().searchable(),
                TextColumn::new(Customer::email).sortable().searchable(),
                TextColumn::new(Customer::phone).sortable().searchable(),
                TextColumn::new(Customer::country).sortable().searchable(),
                TextColumn::new(Customer::region).sortable().searchable(),
                TextColumn::new(Customer::created_at)
                    .date_time()
                    .sortable()
                    .toggleable(),
                TextColumn::new(Customer::updated_at)
                    .date_time()
                    .sortable()
                    .toggleable(),
                TextColumn::new(Customer::birthday).date().sortable(),
                TextColumn::new(Customer::discount).numeric(0).sortable(),
                TextColumn::new(Customer::tags).badge(),
            ))
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<OrdersRelationManager>()
        }
    }
    //#endregion resources/index/create-a-resource-3
}

pub mod register_open_resource {
    use halogen::Panel;
    use halogen_react::React;

    use crate::admin::resources::CustomerResource;
    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            //#region resources/index/create-a-resource-4
            .resource::<CustomerResource>()
        //#endregion resources/index/create-a-resource-4
    }
}
