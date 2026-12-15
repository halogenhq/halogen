mod support;

use halogen::form::Form;
use halogen::table::{FilterValue, QueryFilter, Table};
use laravel::db::Builder;
use support::{Post, PostPolicy, User};

// A query filter takes its query as a closure: the macro knows no `#[filter]` mark, so the method stays
// in the hooks' `impl`, which has no such hook.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.filters((QueryFilter::new("mine").toggle(),))
    }

    #[filter("mine")]
    fn mine(query: Builder<Post>, _user: &User, _value: &FilterValue) -> Builder<Post> {
        query
    }
}

fn main() {}
