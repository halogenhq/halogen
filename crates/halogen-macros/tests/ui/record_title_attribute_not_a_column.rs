mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy, User};

// The title is a column of the model, never a string, a column of another model or a misspelt one.
#[halogen::resource(model = Post, policy = PostPolicy, user = User, record_title_attribute = "title")]
impl StringTitle {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = User, record_title_attribute = User::name)]
impl AnotherModelsTitle {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, user = User, record_title_attribute = Post::titel)]
impl MisspeltTitle {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
