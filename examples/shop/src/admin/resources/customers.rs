use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Customer, CustomerPolicy};

/// The people who buy from the shop, with how many orders each has placed.
#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    navigation_icon = Icon::Users,
    navigation_group = Department::Sales,
    navigation_sort = 2,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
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
            TextColumn::count(Customer::orders).label("Orders").sortable(),
            TextColumn::new(Customer::created_at)
                .label("Customer since")
                .date()
                .sortable(),
        ))
    }
}
