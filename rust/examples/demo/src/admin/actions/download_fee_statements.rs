use std::collections::HashMap;

use halogen::{Action, ActionDefinition, ActionResult, BulkCollectionAction, Icon};
use laravel::auth::Access;
use laravel::db::Builder;
use laravel::http::Download;
use laravel::lang;
use laravel::stream::{self, StreamExt};

use super::download_fee_statement::{access, line};
use crate::models::{Post, User};

/// Downloads what the magazine owes the selected writers in one file, which accounts reconciles with
/// their invoices at the end of the month.
#[derive(Action)]
pub struct DownloadFeeStatements;

impl BulkCollectionAction for DownloadFeeStatements {
    type Model = User;
    type User = User;
    type Input = ();

    fn definition(definition: ActionDefinition<User>) -> ActionDefinition<User> {
        definition
            .label("Download fee statements")
            .icon(Icon::Download)
            .downloads()
            .deselect_records_after_completion()
    }

    async fn authorize(user: &User, _member: &User) -> laravel::Result<Access> {
        Ok(access(user))
    }

    async fn handle(members: &mut [User], _user: &User, _input: &()) -> laravel::Result<ActionResult> {
        let names: HashMap<i64, String> = members.iter().map(|member| (member.id, member.name.clone())).collect();
        if !with_a_fee(&names).exists().await? {
            return Ok(ActionResult::danger(lang::get!("None of them has a post with a fee")));
        }
        let header = stream::iter([line([
            lang::get!("Writer"),
            lang::get!("Title"),
            lang::get!("Published at"),
            lang::get!("Fee (VND)"),
        ])]);
        let posts = with_a_fee(&names)
            .order_by(Post::user_id)
            .latest(Post::created_at)
            .order_by(Post::id.desc())
            .cursor()
            .map(move |post| {
                let post = post?;
                let writer = names.get(&post.user_id).cloned().unwrap_or_default();
                let published_at = post.published_at.map(|at| at.to_string()).unwrap_or_default();
                let fee = post.fee.unwrap_or_default().to_string();
                line([writer, post.title, published_at, fee])
            });
        let name = format!("{}.csv", lang::get!("Fee statements"));
        Ok(ActionResult::download(Download::try_stream(name, header.chain(posts))))
    }
}

fn with_a_fee(names: &HashMap<i64, String>) -> Builder<Post> {
    Post::query()
        .filter(Post::user_id.is_in(names.keys().copied().collect::<Vec<_>>()))
        .filter(Post::fee.is_not_null())
}
