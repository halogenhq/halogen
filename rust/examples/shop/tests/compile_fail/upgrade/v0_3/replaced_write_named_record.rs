use app::*;
//#region upgrade/0-3/14
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use laravel::model::update;

use crate::models::{Customer, CustomerPolicy, User};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.group(
            ActionGroup::new()
                .add::<EditAction>()
                .add_with::<DeleteAction>(DeleteAction::using(Self::erase)),
        )
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required().max_length(255),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).sortable().searchable(),))
    }
}

impl CustomerResource {

    async fn erase(mut customer: Customer, _user: &User) -> laravel::Result<()> {
        let email = format!("erased-{}@shop.invalid", customer.id);
        update!(customer { name: "Erased customer".to_owned(), email, phone: None }).await
    }
}
//#endregion upgrade/0-3/14
fn main() {}
