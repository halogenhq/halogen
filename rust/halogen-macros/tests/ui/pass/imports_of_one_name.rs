#[path = "../support/mod.rs"]
mod support;

mod models {
    pub use super::support::User;
}

/// Two resources of one name in two modules, each with an import, whose workflows laravel names by
/// their types' paths, so that both register.
mod authors {
    use halogen::form::{Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::support::{Post, PostPolicy};

    #[halogen::resource(model = Post, policy = PostPolicy)]
    impl halogen::ResourceHooks for PostResource {
        fn form(form: Form<Post>) -> Form<Post> {
            form.components((TextInput::new(Post::title).required(),))
        }

        fn table(table: Table<Post>) -> Table<Post> {
            table.columns((TextColumn::new(Post::title),))
        }

        fn import(action: ImportAction<Post>) -> ImportAction<Post> {
            action.columns([ImportColumn::new(Post::title)])
        }
    }
}

mod editors {
    use halogen::form::{Form, TextInput};
    use halogen::import::{ImportAction, ImportColumn};
    use halogen::table::{Table, TextColumn};

    use crate::support::{Post, PostPolicy};

    #[halogen::resource(model = Post, policy = PostPolicy, slug = "edited-posts")]
    impl halogen::ResourceHooks for PostResource {
        fn form(form: Form<Post>) -> Form<Post> {
            form.components((TextInput::new(Post::title).required(),))
        }

        fn table(table: Table<Post>) -> Table<Post> {
            table.columns((TextColumn::new(Post::title),))
        }

        fn import(action: ImportAction<Post>) -> ImportAction<Post> {
            action.columns([ImportColumn::new(Post::title)])
        }
    }
}

use halogen::import::DurableImport;
use laravel::workflow::Workflow;

fn main() {
    let authors = <<authors::PostResource as DurableImport>::Workflow as Workflow>::NAME;
    let editors = <<editors::PostResource as DurableImport>::Workflow as Workflow>::NAME;
    assert_ne!(authors, editors);
    assert!(authors.ends_with("::authors::PostResourceImport"), "{authors}");
}
