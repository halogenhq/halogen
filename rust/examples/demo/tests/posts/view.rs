//! A post's View page shows its related records through their resources, as its list and form do:
//! the author through the staff list, which moderators may not open, and the tags and comments
//! through theirs. The fixture below is a resource whose own query loads the author.

use crate::support::{forge, staff};
use app::admin::resources::{PostResource, StaffResource};
use app::models::{Comment, Post, PostPolicy, Role, Tag, User};
use halogen::Resource;
use halogen::entries::{Infolist, TextEntry};
use halogen::form::{Form, Section, TextInput};
use halogen::macro_support::ResourceCapabilities;
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::db::Builder;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_moderator_sees_the_tags_and_comments_of_a_post_but_not_its_author(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Author" }).await?;
    let moderator = staff(Role::Moderator).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let rust = create!(Tag {
        publication: &forge,
        name: "Rust",
        handle: "rust"
    })
    .await?;
    post.tags().attach([&rust]).await?;
    create!(Comment::factory() { post: &post, body: "First!" })
        .recycle(&forge)
        .await?;

    let view = app
        .halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen();
    // Moderators have no staff list, so the author's entry shows its placeholder.
    view.equals("record.user__name", json!(null))
        .equals("record.tags__handle", json!(["rust"]));
    view.reload_only(&["lazyEntries.dates-words-and-comments"])
        .await
        .equals(
            "lazyEntries.dates-words-and-comments.values.comments.0.values.body",
            "First!",
        );
    Ok(())
}

#[laravel::test]
async fn an_author_sees_their_own_name_on_their_post(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() { name: "Ann Author" }).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;

    app.halogen()
        .tenant(&forge)
        .show::<PostResource>(post.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .equals("record.user__name", "Ann Author");
    Ok(())
}

// A hostile configuration: a resource whose query loads each post's author itself, which the
// author's entries must still keep from a user whom the staff list's policy turns away.
#[halogen::resource(model = Post, policy = PostPolicy, without_tenant_scope, user = User, slug = "eager-posts")]
impl halogen::ResourceHooks for EagerPostResource {
    fn query(query: Builder<Post>, user: Option<&User>, _: &()) -> Builder<Post> {
        match user {
            Some(_) => query.with(Post::user),
            None => halogen::reaches_nothing(query),
        }
    }

    fn form(form: Form<Post>) -> Form<Post> {
        form.components((TextInput::new(Post::title).required(),))
    }

    fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
        infolist.components((
            TextEntry::relationship(Post::user, User::name),
            Section::new("Contact")
                .lazy()
                .schema((TextEntry::relationship(Post::user, User::email),)),
        ))
    }

    fn table(table: Table<Post>) -> Table<Post> {
        table.columns((TextColumn::new(Post::title),))
    }
}

#[laravel::test]
async fn an_author_that_the_query_loads_stays_hidden_from_a_moderator(_app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = create!(User::factory().has(User::publications, &forge).author() {
        name: "Ann Author",
        email: "ann@example.com"
    })
    .await?;
    let moderator = staff(Role::Moderator).await?;
    let editor = staff(Role::Editor).await?;
    let post = create!(Post::factory() { user: &author }).recycle(&forge).await?;
    let (posts, staff) = (EagerPostResource::new(), StaffResource::new());
    let related: [(&str, &dyn Resource<User>); 1] = [("user", &staff)];
    let key = post.id.to_string();

    for (user, name, email) in [
        (&moderator, json!(null), json!(null)),
        (&editor, json!("Ann Author"), json!("ann@example.com")),
    ] {
        let view = posts.reads().view_record(Some(user), &key, &related).await?;
        assert_eq!(view.values()["user__name"], name, "{:?}", user.role);
        let contact = posts
            .reads()
            .lazy_entries(Some(user), &key, "contact", &related)
            .await?;
        assert_eq!(contact.values.get("user__email"), Some(&email), "{:?}", user.role);
    }
    Ok(())
}
