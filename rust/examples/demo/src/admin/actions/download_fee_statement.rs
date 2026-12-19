use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::stream::{self, StreamExt};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::StaffResource;
use crate::models::{Post, PostPolicy, Records, User};

/// Downloads what the magazine owes a freelance writer: a CSV file of their posts that carry a fee,
/// newest first, which accounts reconciles with the writer's invoice. The rows stream as they are
/// read, so a long-standing writer's statement never has to fit in memory. Only admins, who see the
/// fees, download one.
#[derive(Action)]
pub struct DownloadFeeStatement;

impl Action<StaffResource> for DownloadFeeStatement {
    type Input = ();

    fn definition(definition: ActionDefinition<User>) -> ActionDefinition<User> {
        definition
            .label(Newsroom::StaffDownloadFeeStatement)
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(user: &User, _member: &User) -> laravel::Result<Access> {
        Ok(if PostPolicy::view_fee(user) {
            Access::allow()
        } else {
            Access::deny(Records::AdminsSeeFees.message())
        })
    }

    async fn handle(member: &mut User, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
        let header = stream::iter([line([
            Newsroom::StaffFeeStatementTitle.message(),
            Newsroom::StaffFeeStatementPublishedAt.message(),
            Newsroom::StaffFeeStatementFee.message(),
        ])]);
        let posts = Post::query()
            .filter(Post::user_id.eq(member.id))
            .filter(Post::fee.is_not_null())
            .latest(Post::created_at)
            .cursor()
            .map(|post| {
                let post = post?;
                let published_at = post.published_at.map(|at| at.to_string()).unwrap_or_default();
                let fee = post.fee.unwrap_or_default().to_string();
                line([post.title, published_at, fee])
            });
        let name = format!(
            "{}.csv",
            Newsroom::StaffFeeStatementFile.message_with(&[("name", &member.name)])
        );
        Ok(ActionResult::download(Download::try_stream(name, header.chain(posts))))
    }
}

/// One line of the statement, quoted as CSV needs.
fn line<const N: usize>(fields: [impl AsRef<[u8]>; N]) -> laravel::Result<Vec<u8>> {
    let mut writer = csv::Writer::from_writer(Vec::new());
    writer.write_record(fields)?;
    Ok(writer.into_inner().map_err(|error| error.into_error())?)
}
