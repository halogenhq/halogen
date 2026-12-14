use app::*;
//#region forms/text-input/2
use halogen::form::TextInput;
use crate::models::Customer;

fn main() {
    let _ = TextInput::new(Customer::name).min_value(1);
}
//#endregion forms/text-input/2
