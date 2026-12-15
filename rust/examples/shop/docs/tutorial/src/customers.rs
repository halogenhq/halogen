//! The samples of docs/rust/tutorial/customers.md.

pub mod customers_have_model_contact_2 {
    //#region tutorial/customers/2
    use laravel::auth::{Access, policy};
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::time::Timestamp;

    use crate::models::User;

    /// Someone who buys from the shop.
    #[model]
    pub struct Customer {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub phone: Option<String>,
        pub country: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    /// The whole team looks after the customers, and only an admin deletes one.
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
            match user.is_admin() {
                true => Access::allow(),
                false => Access::deny("Only an admin deletes a customer."),
            }
        }
    }

    #[factory(Customer)]
    pub struct CustomerFactory;

    impl CustomerFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Customer> {
            create!(Customer {
                name: fake.name(),
                email: fake.unique().email(),
                country: "United States",
            })
        }
    }
    //#endregion tutorial/customers/2
}

pub mod team_has_customer_form {
    //#region tutorial/customers/3
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::models::{Customer, CustomerPolicy};

    /// The people who buy from the shop and their contact details.
    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        navigation_icon = Icon::Users,
        navigation_group = Department::Sales,
        navigation_sort = 2,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                TextInput::new(Customer::phone).tel().max_length(32),
                TextInput::new(Customer::country).required().max_length(100),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((
                TextColumn::new(Customer::name)
                    .description(Customer::email)
                    .sortable()
                    .searchable(),
                TextColumn::new(Customer::country).sortable(),
                TextColumn::new(Customer::created_at)
                    .label("Customer since")
                    .date()
                    .sortable(),
            ))
        }
    }
    //#endregion tutorial/customers/3
}

pub mod customers_appear_under_sales {
    use crate::admin::{dashboard, resources};
    //#region tutorial/customers/4
    use halogen::form::FormDefaults;
    use halogen::{Colors, Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Sales,
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .colors(Colors::new().primary("#3654d5"))
            .navigation_groups([
                NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                NavigationGroup::new(Department::Catalog).icon(Icon::Store),
            ])
            // Orders are placed and shipped to the minute.
            .form_defaults(FormDefaults::new().without_seconds())
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::CustomerResource>()
            .resource::<resources::ProductResource>()
            .resource::<resources::CategoryResource>()
    }
    //#endregion tutorial/customers/4
}
