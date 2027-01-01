//! What a panel offers a title that hasn't paid for it, with a panel of these tests, the press desk at `/press`, whose
//! sections alone need the subscription, which The Forge holds. The publisher doesn't bill itself, so the reference app
//! places no billing.

use app::models::{Category, CategoryPolicy, Post, PostPolicy, Publication, Role, User, UserPolicy};
use app::policies::AdminPolicy;
use halogen::action::Actions;
use halogen::form::{Form, Repeater, Select, TextInput};
use halogen::relation_manager::RelationManagers;
use halogen::table::{Board, SelectColumn, SelectFilter, Table, TextColumn, TextInputColumn};
use halogen::{Action, ActionDefinition, ActionResult, BillingProvider, Input, Panel, PanelId};
use halogen_react::React;
use laravel::auth::Access;
use laravel::db::Json;
use laravel::http::{Redirect, Request, Response};
use laravel::model::create;
use laravel::prelude::IntoResponse;
use laravel::testing::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::support::{anvil, forge, staff};

struct Subscriptions;

impl BillingProvider<Publication> for Subscriptions {
    async fn billing(&self, _publication: &Publication, _request: &Request) -> laravel::Result<Response> {
        Ok(Redirect::to("https://billing.example.com/portal").into_response())
    }

    async fn is_subscribed(&self, publication: &Publication) -> laravel::Result<bool> {
        Ok(publication.slug == "forge")
    }
}

struct Press;

impl PanelId for Press {
    const ID: &'static str = "press";
}

#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Category::publication_id,
    slug = "sections",
    requires_tenant_subscription = true
)]
impl halogen::ResourceHooks for SectionResource {
    fn form(form: Form<Category>) -> Form<Category> {
        form.components((TextInput::new(Category::name).required(),))
    }

    fn table(table: Table<Category>) -> Table<Category> {
        table.columns((TextColumn::new(Category::name),))
    }
}

#[halogen::resource(
    model = Post,
    policy = PostPolicy,
    user = User,
    tenant = Publication,
    tenant_ownership_relationship = Post::publication_id,
    slug = "articles",
    without_create_page
)]
impl halogen::ResourceHooks for ArticleResource {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((
            TextInput::new(Post::title).required(),
            Select::relationship(Post::category_id, Category::name),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((
                TextInputColumn::new(Post::title),
                SelectColumn::relationship(Post::category_id, Category::name),
            ))
            .filters((
                SelectFilter::relationship(Post::category, Category::name).searchable(),
                SelectFilter::relationship(Post::subcategory, Category::name),
            ))
            .board(Board::relationship(Post::category_id, Category::name))
    }
}

#[derive(Clone, Serialize, Deserialize, Input)]
pub struct Beat {
    category_id: i64,
}

#[derive(Input, Serialize, Deserialize)]
pub struct GiveBeatInput {
    category_id: i64,
    others: Json<Vec<Beat>>,
}

#[derive(halogen::Action)]
pub struct GiveBeat;

impl Action for GiveBeat {
    type Model = User;
    type User = User;
    type Input = GiveBeatInput;

    fn definition(definition: ActionDefinition<User, GiveBeatInput>) -> ActionDefinition<User, GiveBeatInput> {
        definition.schema((
            Select::relationship(GiveBeatInput::category_id, Category::name).create_option_form(),
            Repeater::new(GiveBeatInput::others).schema(|beat: Form<Beat>| {
                beat.components((Select::relationship(Beat::category_id, Category::name).create_option_form(),))
            }),
        ))
    }

    async fn authorize(_user: &User, _writer: &User) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(_writer: &mut User, _user: &User, _input: GiveBeatInput) -> laravel::Result<ActionResult> {
        Ok(ActionResult::none())
    }
}

#[halogen::relation_manager(relationship = User::posts, record_title_attribute = Post::title, user = User)]
impl halogen::RelationManagerHooks for ArticlesRelationManager {
    fn form(form: Form<Post>) -> Form<Post> {
        form.components((Select::relationship(Post::category_id, Category::name)
            .create_option_form()
            .table_select::<SectionResource>(),))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table
            .columns((TextColumn::new(Post::title),))
            .filters((SelectFilter::relationship(Post::category, Category::name),))
    }
}

#[halogen::resource(
    model = User,
    policy = UserPolicy,
    without_tenant_scope,
    user = User,
    slug = "writers",
    without_create_page
)]
impl halogen::ResourceHooks for WriterResource {
    fn form(form: Form<User>) -> Form<User> {
        form.components((TextInput::new(User::name).required(),))
    }

    fn table(table: Table<User>) -> Table<User> {
        table.columns((TextColumn::new(User::name),))
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<GiveBeat>()
    }

    fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
        managers.add::<ArticlesRelationManager>()
    }
}

fn with_press() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(AdminPolicy::view_panel)
                    .id::<Press>()
                    .path("/press")
                    .renderer::<React>()
                    .tenant::<Publication>()
                    .tenant_billing_provider(Subscriptions)
                    .resource::<SectionResource>()
                    .resource::<ArticleResource>()
                    .resource::<WriterResource>(),
            );
        })
        .create()
}

#[laravel::test(app = with_press)]
async fn what_needs_the_subscription_is_no_option_without_it(app: Application) -> laravel::Result<()> {
    let (admin, anvil) = (staff(Role::Admin).await?, anvil().await?);
    admin.publications().attach(&anvil).await?;
    for (title, status) in [(forge().await?, 200), (anvil, 402)] {
        create!(Category::factory() { publication: &title, name: "Soldering" }).await?;
        let post = create!(Post::factory() { publication: &title, user: &admin, title: "Forging in the cold" }).await?;
        let press = format!("/press/{}", title.slug);
        let (articles, writer) = (format!("{press}/articles"), format!("{press}/writers/{}", admin.id));
        let mut answers = Vec::new();
        for path in [
            format!("{articles}/filters/category/options"),
            format!("{articles}/columns/category_id/options"),
            format!("{writer}/actions/give-beat/fields/category_id/options"),
            format!("{writer}/actions/give-beat/fields/others.category_id/options"),
            format!("{writer}/relations/posts/fields/category_id/options"),
            format!("{writer}/relations/posts/fields/category_id/table"),
            format!("{writer}/actions/give-beat/fields/category_id/option-form"),
            format!("{writer}/actions/give-beat/fields/others.category_id/option-form"),
            format!("{writer}/relations/posts/fields/category_id/option-form"),
        ] {
            let answer = app
                .get(&path)
                .header("accept", "application/json")
                .acting_as(&admin)
                .await;
            answers.push((path, answer.status().as_u16()));
        }
        let refused: Vec<_> = answers.iter().filter(|(_, answered)| *answered != status).collect();
        assert!(refused.is_empty(), "not {status}: {refused:?}");
        // A table leaves out the options that come with its filters, and its board's columns.
        for path in [
            articles.clone(),
            format!("{articles}?layout=board"),
            format!("{writer}/edit?relation=posts"),
        ] {
            let page = app.get(&path).acting_as(&admin).await;
            page.assert_ok();
            assert_eq!(page.text().contains("Soldering"), status == 200, "{path}");
        }
        app.patch(format!("{articles}/{}/columns/title", post.id))
            .header("if-match", "*")
            .json(json!({ "value": "Forging in the heat" }))
            .acting_as(&admin)
            .await
            .assert_redirect();
        assert_eq!(Post::find_or_fail(post.id).await?.title, "Forging in the heat");
    }
    Ok(())
}
