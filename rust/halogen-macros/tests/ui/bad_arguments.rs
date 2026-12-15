mod support;

use halogen::form::Form;
use halogen::table::Table;
use support::{Post, PostPolicy};

#[halogen::resource(model = Post)]
impl halogen::ResourceHooks for MissingPolicy {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, label = "Post")]
impl halogen::ResourceHooks for UnknownArgument {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, without_projection = true)]
impl halogen::ResourceHooks for ValuedFlag {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, navigation_icno = halogen::Icon::Newspaper)]
impl halogen::ResourceHooks for MisspeltArgument {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, version = Post::user_id, without_version_check)]
impl halogen::ResourceHooks for UncheckedVersion {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Post, policy = PostPolicy, navigation_sort = "2")]
impl halogen::ResourceHooks for TextSort {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

fn main() {}
