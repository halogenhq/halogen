//! The kinds of resource that `#[halogen::resource]`'s arguments declare: one nested under its
//! parent's records, one in the global search, a simple one and a configurable one, whose registrations
//! have tables and list headers of their own.

use crate::support::{Category, CategoryPolicy, Post, PostPolicy, User, UserPolicy};
use halogen::action::{Actions, ResourceUrlAction};
use halogen::form::{Form, TextInput};
use halogen::macro_support::ResourceCapabilities;
use halogen::table::{Tab, Table, TextColumn};
use halogen::{Badge, NestedResource, Resource, ResourceConfiguration};

/// The authors, under whose records their posts nest.
#[halogen::resource(model = User, policy = UserPolicy)]
impl halogen::ResourceHooks for AuthorResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }
}

/// An author's posts, whose badge counts them under the author that binds them.
#[halogen::resource(model = Post, policy = PostPolicy, parent = AuthorResource, parent_relationship = Post::user)]
impl halogen::ResourceHooks for AuthorPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    async fn navigation_badge(_user: &User, _author: &User) -> laravel::Result<Option<Badge>> {
        Ok(None)
    }
}

/// Posts that the panel's global search finds by their title and their author's name.
#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    slug = "searched-posts",
    globally_searchable_attributes = [Post::title, (Post::user, User::name)],
    global_search_sort = 2
)]
impl halogen::ResourceHooks for SearchedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn global_search_result_url(_post: &Post) -> Option<String> {
        None
    }
}

/// Categories that the list creates and edits in its modals.
#[halogen::resource(model = Category, policy = CategoryPolicy, simple)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

/// Which posts a registration of `ShelvedPostResource` lists.
#[derive(Default)]
pub enum Shelf {
    #[default]
    All,
    Archived,
}

impl ResourceConfiguration for Shelf {
    fn slug(&self) -> Option<&str> {
        match self {
            Self::All => None,
            Self::Archived => Some("archived-posts"),
        }
    }
}

/// Posts that a panel registers once for each shelf, whose archive has neither the whole shelf's tab
/// nor its link to the drafts.
#[halogen::resource(model = Post, policy = PostPolicy, slug = "shelved-posts", configuration = Shelf)]
impl halogen::ResourceHooks for ShelvedPostResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn configured_table(table: Table<Post>, shelf: &Shelf) -> Table<Post> {
        let table = Self::table(table);
        match shelf {
            Shelf::All => table.tabs([Tab::new("all"), Tab::new("drafts")]),
            Shelf::Archived => table,
        }
    }

    fn index_header_actions(actions: Actions<Self>, shelf: &Shelf) -> Actions<Self> {
        match shelf {
            Shelf::All => actions.add_resource_url(ResourceUrlAction::new("Drafts").url_with(|_| Ok("/drafts".into()))),
            Shelf::Archived => actions,
        }
    }
}

fn nested_under<R: NestedResource<Parent = AuthorResource>>() {}

#[test]
fn each_kind_of_resource_declares_itself() {
    nested_under::<AuthorPostResource>();

    let searched = SearchedPostResource::new();
    let search = ResourceCapabilities::<User>::global_search(&searched).expect("the resource is globally searchable");
    assert_eq!(search.global_search_sort(), Some(2));
    assert!(ResourceCapabilities::<User>::global_search(&TagResource::new()).is_none());

    let tags = TagResource::new();
    assert!(tags.identity().is_simple());
    assert!(!tags.authorization().has_create_page());

    let archived = ShelvedPostResource::with_configuration(Shelf::Archived);
    assert_eq!(archived.identity().slug(), "archived-posts");
    assert_eq!(
        archived.identity().default_registration_slug().as_deref(),
        Some("shelved-posts")
    );
    assert_eq!(ShelvedPostResource::new().identity().slug(), "shelved-posts");

    let shelf = ShelvedPostResource::new();
    assert_eq!(shelf.schema().declared().table.tabs.len(), 2);
    assert_eq!(shelf.schema().page_headers().index.len(), 1);
    assert!(archived.schema().declared().table.tabs.is_empty());
    assert!(archived.schema().page_headers().index.is_empty());
}
