mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

#[halogen::resource(model = Post)]
impl MissingPolicy {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, label = "Post")]
impl UnknownArgument {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, without_projection = true)]
impl ValuedFlag {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, view = "yes")]
impl TextView {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, version = Post::user_id, without_version_check)]
impl UncheckedVersion {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, navigation_sort = "2")]
impl TextSort {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
