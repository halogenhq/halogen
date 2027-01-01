//! What the database refuses of a write whose rules passed: a value that an index keeps for another record, whether the
//! form has a rule for it or not, and a text past its column's length. Only a comment's email has no rule for its index,
//! which no table of The Forge's has, so a guestbook panel of this test's own writes the comments.

use app::models::{Comment, CommentPolicy, Role, User};
use halogen::action::{Actions, BulkActions, DeleteAction, DeleteBulkAction, RestoreAction};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextInputColumn, TrashedFilter};
use halogen::testing::prelude::*;
use halogen::{Panel, PanelId, Status, any_user};
use halogen_react::React;
use laravel::db::{self, Driver};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::json;

use crate::support::{draft, staff};

const TAKEN: &str = "Another record already has these values";
const LIST: &str = "/guestbook/entries";

#[halogen::resource(model = Comment, policy = CommentPolicy, user = User, slug = "entries", without_tenant_scope,
    soft_deletes = Comment::deleted_at)]
impl halogen::ResourceHooks for EntryResource {
    fn form(form: Form<Comment>) -> Form<Comment> {
        form.components((
            TextInput::new(Comment::post_id).required(),
            TextInput::new(Comment::author_name).required().unique(),
            TextInput::new(Comment::author_email).required(),
            TextInput::new(Comment::body).required(),
        ))
    }

    fn table(table: Table<Comment>) -> Table<Comment> {
        table
            .columns((TextInputColumn::new(Comment::author_email),))
            .filters([TrashedFilter::new()])
    }

    fn record_actions(actions: Actions<Self>) -> Actions<Self> {
        actions.add::<DeleteAction>().add::<RestoreAction>()
    }

    fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
        actions.add::<DeleteBulkAction>()
    }

    /// Another reader signs as Grace once this one's name has passed its rule.
    async fn mutate_before_create(data: &mut FormData<Comment>, _input: &(), _user: &User) -> laravel::Result<()> {
        if data.get(Comment::author_name).as_deref() == Some("Grace") {
            let post_id = data.get(Comment::post_id).unwrap_or_default();
            create!(Comment::factory() { post_id, author_name: "Grace", author_email: "grace@example.org" }).await?;
        }
        Ok(())
    }
}

pub struct Guestbook;

impl PanelId for Guestbook {
    const ID: &'static str = "guestbook";
}

fn with_guestbook() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            providers.add(
                Panel::new(any_user::<User>)
                    .id::<Guestbook>()
                    .path("/guestbook")
                    .renderer::<React>()
                    .resource::<EntryResource>(),
            );
        })
        .create()
}

/// Two comments on one post, by Ada and Linus.
async fn signed() -> laravel::Result<[Comment; 2]> {
    let post = draft(&staff(Role::Author).await?, "Rust 2027").await?;
    let ada = create!(Comment::factory() { post: &post, author_name: "Ada", author_email: "ada@example.com" }).await?;
    let linus =
        create!(Comment::factory() { post: &post, author_name: "Linus", author_email: "linus@example.com" }).await?;
    Ok([ada, linus])
}

fn entry(post_id: i64, name: &str, email: &str) -> FormData<Comment> {
    FormData::new()
        .set(Comment::post_id, post_id)
        .set(Comment::author_name, name)
        .set(Comment::author_email, email)
        .set(Comment::body, "First")
}

#[laravel::test(app = with_guestbook)]
async fn a_write_that_an_index_refuses_says_that_another_record_has_the_values(
    app: Application,
) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    let [ada, linus] = signed().await?;
    db::default_connection()?
        .schema()
        .alter("comments", |table| {
            table.unique("author_email");
        })
        .await?;
    let panel = app.halogen().panel::<Guestbook>();

    let refused = [
        panel.store::<EntryResource>(entry(ada.post_id, "Katherine", "ada@example.com")),
        panel.update::<EntryResource>(linus.id, entry(ada.post_id, "Linus", "ada@example.com")),
    ];
    for write in refused {
        write
            .acting_as(&editor)
            .from(LIST)
            .follow_redirects()
            .await
            .assert_halogen()
            .assert_notified(Status::Danger, TAKEN);
    }
    panel
        .update_column::<EntryResource, _>(linus.id, Comment::author_email, "ada@example.com")
        .acting_as(&editor)
        .await
        .assert_status(409)
        .assert_json(json!({ "message": TAKEN }));
    let emails = Comment::query()
        .order_by(Comment::id)
        .pluck(Comment::author_email)
        .await?;
    assert_eq!(emails, ["ada@example.com", "linus@example.com"]);
    Ok(())
}

/// Lets a comment have the email of one in the trash. False on MySQL, which has no index over a part of the rows.
async fn index_the_live() -> laravel::Result<bool> {
    if matches!(db::default_connection()?.driver(), Driver::MySql | Driver::MariaDb) {
        return Ok(false);
    }
    db::query!("create unique index live_authors on comments (author_email) where deleted_at is null")
        .unprepared()
        .await?;
    Ok(true)
}

#[laravel::test(app = with_guestbook)]
async fn an_undo_goes_on_past_a_restore_that_an_index_refuses(app: Application) -> laravel::Result<()> {
    let [ada, linus] = signed().await?;
    if !index_the_live().await? {
        return Ok(());
    }
    let admin = staff(Role::Admin).await?;
    let panel = app.halogen().panel::<Guestbook>();
    let undo = panel
        .call_bulk_action::<EntryResource, DeleteBulkAction>([ada.id, linus.id], ())
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .undo_url();
    create!(Comment::factory() { post_id: ada.post_id, author_name: "Grace", author_email: "ada@example.com" }).await?;

    panel
        .undo(&undo)
        .acting_as(&admin)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Warning, "Undone");
    assert!(Comment::find_or_fail(ada.id).await?.deleted_at.is_some());
    assert!(Comment::find_or_fail(linus.id).await?.deleted_at.is_none());
    Ok(())
}

#[laravel::test(app = with_guestbook)]
async fn a_restore_that_an_index_refuses_leaves_the_record_in_the_trash(app: Application) -> laravel::Result<()> {
    let [_ada, mut linus] = signed().await?;
    if !index_the_live().await? {
        return Ok(());
    }
    linus
        .update()
        .author_email("ada@example.com")
        .deleted_at(Some(Timestamp::now()))
        .await?;

    app.halogen()
        .panel::<Guestbook>()
        .call_action::<EntryResource, RestoreAction>(linus.id, ())
        .acting_as(&staff(Role::Admin).await?)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, TAKEN);
    assert!(Comment::find_or_fail(linus.id).await?.deleted_at.is_some());
    Ok(())
}

#[laravel::test(app = with_guestbook)]
#[cfg_attr(
    feature = "mysql",
    ignore = "MySQL commits as it alters a table, and the save's transaction then fails"
)]
async fn a_write_names_the_field_of_a_value_that_another_save_took_after_its_rules_ran(
    app: Application,
) -> laravel::Result<()> {
    let [ada, _linus] = signed().await?;
    db::default_connection()?
        .schema()
        .alter("comments", |table| {
            table.unique("author_name");
        })
        .await?;

    app.halogen()
        .panel::<Guestbook>()
        .store::<EntryResource>(entry(ada.post_id, "Grace", "grace@example.com"))
        .acting_as(&staff(Role::Editor).await?)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["author_name"]);
    Ok(())
}

#[laravel::test(app = with_guestbook)]
async fn a_write_says_that_a_value_is_past_what_its_column_holds(app: Application) -> laravel::Result<()> {
    if db::default_connection()?.driver() == Driver::Sqlite {
        // Its columns limit no text.
        return Ok(());
    }
    let [ada, _linus] = signed().await?;

    app.halogen()
        .panel::<Guestbook>()
        .store::<EntryResource>(entry(ada.post_id, "Katherine", &"k".repeat(256)))
        .acting_as(&staff(Role::Editor).await?)
        .from(LIST)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "One of the values is too long or too large to save");
    Ok(())
}
