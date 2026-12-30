use halogen::form::Select;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input, Notification, Width};
use laravel::auth::Access;
use laravel::lang;
use laravel::rate_limit::Limit;
use serde::{Deserialize, Serialize};

use crate::admin::resources::PostResource;
use crate::models::{Post, PostPolicy, User};

/// Hands a post over to another writer, chosen among the staff, at most five times a minute for each
/// post. Its modal opens on the post's current author. The new author finds it in their
/// notifications, and handing a post to the writer who already has it is refused.
#[derive(Action)]
pub struct ChangeAuthor;

#[derive(Input, Serialize, Deserialize)]
pub struct ChangeAuthorInput {
    pub user_id: i64,
}

impl Action for ChangeAuthor {
    type Model = Post;
    type User = User;
    type Input = ChangeAuthorInput;

    fn definition(definition: ActionDefinition<Post, ChangeAuthorInput>) -> ActionDefinition<Post, ChangeAuthorInput> {
        definition
            .label("Change author")
            .past_label("Changed the author")
            .icon(Icon::UserPen)
            // An admin who hands a leaver's posts over invites their successor first.
            .schema([Select::relationship(ChangeAuthorInput::user_id, User::name)
                .label("New author")
                .required()
                .create_option_form()])
            .fill_with(|post, _: &User| ChangeAuthorInput { user_id: post.user_id })
            .modal_heading("Change author")
            .modal_description("The new author can edit, publish and delete it")
            .modal_submit_action_label("Change author")
            .modal_icon(Icon::UserPen)
            .modal_width(Width::Medium)
            .rate_limit(Limit::per_minute(5))
    }

    async fn authorize(user: &User, post: &Post) -> laravel::Result<Access> {
        Ok(PostPolicy::change_author(user, post))
    }

    async fn handle(post: &mut Post, user: &User, input: ChangeAuthorInput) -> laravel::Result<ActionResult> {
        let author = User::find_or_fail(input.user_id).await?;
        if post.user_id == author.id {
            return Err(laravel::abort_with(
                409,
                lang::get!(":name already writes this post", name = author.name),
            ));
        }
        post.update().user_id(author.id).await?;
        // Stored in the action's transaction, so a change that rolls back notifies nobody.
        if author.id != user.id {
            PostResource::open_the_post(Notification::new("A post is yours"), post, [])?
                .icon(Icon::UserPen)
                .send_to_database(&author)
                .await?;
        }
        Ok(ActionResult::success(lang::get!("Author changed")))
    }
}
