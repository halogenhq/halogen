//! A manager whose form keeps a title to one post. The Forge's own managers have no such field, so the resource and its
//! manager are this test's.

use app::models::{Category, CategoryPolicy, Post, Role, User};
use halogen::action::CreateAction;
use halogen::form::{Form, TextInput};
use halogen::relation_manager::{HeaderActions, RelationManagers};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{anvil, forge, staff};

#[halogen::resource(model = Category, policy = CategoryPolicy, without_tenant_scope, user = User, slug = "shelves")]
impl halogen::ResourceHooks for ShelfResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ShelvedPostsRelationManager>()
    }
}

#[halogen::relation_manager(relationship = Category::posts, user = User)]
impl halogen::RelationManagerHooks for ShelvedPostsRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required().unique(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }

    fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
        actions.add::<CreateAction>()
    }
}

fn with_shelves() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<ShelfResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_shelves)]
async fn a_managers_unique_field_says_nothing_of_another_titles_posts(app: Application) -> laravel::Result<()> {
    let (forge, anvil) = (forge().await?, anvil().await?);
    let editor = staff(Role::Editor).await?;
    let shelf = Category::factory().recycle(&forge).create().await?;
    for (title, publication) in [("Embargoed", &anvil), ("Published", &forge)] {
        create!(Post::factory() { title: title }).recycle(publication).await?;
    }
    let check = |title: &str| {
        app.halogen::<User>()
            .tenant(&forge)
            .relation_manager::<ShelfResource, ShelvedPostsRelationManager>(&shelf.slug)
            .store(FormData::new().set(Post::title, title))
            .acting_as_past_challenge(&editor)
            .precognitive_only([Post::title])
    };
    check("Embargoed").await.assert_successful_precognition();
    check("Published").await.assert_precognition_invalid([Post::title]);
    Ok(())
}
