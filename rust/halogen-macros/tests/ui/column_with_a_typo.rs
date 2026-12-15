mod support;

use halogen::form::{Form, TextInput, Toggle};
use halogen::table::{Table, TextColumn};
use support::{Post, PostPolicy, User};

#[halogen::resource(model = Post, policy = PostPolicy, user = User)]
impl halogen::ResourceHooks for PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::titel).required(), Toggle::new(Post::published)))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title).searchable().sortable(),))
    }
}

fn main() {}
