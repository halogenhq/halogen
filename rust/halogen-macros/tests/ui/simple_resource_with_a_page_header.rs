mod support;

use halogen::action::Actions;
use halogen::form::Form;
use halogen::table::Table;
use support::{Category, CategoryPolicy, User};

// A simple resource creates and edits in its list's modals, which have no header to show the actions in.
#[halogen::resource(model = Category, policy = CategoryPolicy, user = User, simple)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
    }

    fn edit_header_actions(actions: Actions<Self>) -> Actions<Self> {
        actions
    }
}

fn resource() -> CategoryResource {
    CategoryResource
}

fn main() {
    let _ = resource();
}
