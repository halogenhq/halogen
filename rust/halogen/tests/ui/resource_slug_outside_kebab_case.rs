use halogen::form::Form;
use halogen::table::Table;

#[halogen::resource(model = Post, policy = PostPolicy, user = User, slug = "Blog_Posts")]
impl PostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
    }
}

#[halogen::resource(model = Café, policy = CafePolicy, user = User)]
impl CafeResource {
    fn form(form: Form<Café>) -> Form<Café> {
        form
    }

    fn table(table: Table<Café>) -> Table<Café> {
        table
    }
}

fn main() {}
