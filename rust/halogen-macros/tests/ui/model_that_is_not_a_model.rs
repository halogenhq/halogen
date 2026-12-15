mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{PostPolicy, User};

pub struct Draft {
    pub title: String,
}

#[halogen::resource(model = Draft, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for DraftResource {
    fn form(form: Form<Draft>) -> Form<Draft> {
        form
    }

    fn table(table: Table<Draft>) -> Table<Draft> {
        table
    }
}

fn main() {}
