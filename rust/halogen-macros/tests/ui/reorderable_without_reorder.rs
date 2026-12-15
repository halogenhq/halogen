mod support;

use halogen::form::Form;
use halogen::table::{SortDirection, Table};
use laravel::auth::policy;
use support::{Category, User};

/// A policy for a resource whose table is reorderable, which lacks `reorder`.
pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> bool {
        true
    }

    pub fn update(_user: &User, _category: &Category) -> bool {
        true
    }

    pub fn delete(_user: &User, _category: &Category) -> bool {
        true
    }
}

#[halogen::resource(model = Category, policy = CategoryPolicy, user = User)]
impl halogen::ResourceHooks for CategoryResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table
            .without_pagination()
            .default_sort(Category::position, SortDirection::Asc)
            .reorderable(Category::position)
    }
}

fn main() {}
