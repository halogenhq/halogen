mod support;

use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use support::{Post, PostPolicy, User};

// The macro rejects `fn rule`, yet the struct and the block's functions stay: the imports resolve,
// `PostResource` names a type, and `form` is still checked, where a text input on a `bool` column
// is an error of its own.
#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title), TextInput::new(Post::published)))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn rule() {}
}

fn resource() -> PostResource {
    PostResource
}

fn main() {
    let _ = resource();
}
