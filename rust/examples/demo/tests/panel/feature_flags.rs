//! The Feature flags plugin, the crate `halogen-feature-flags`: the editors see in the Operations cluster who may share
//! previews, the editor-in-chief opens them to a writer, and the rest of the staff see none of it. The crate's own tests
//! cover the lists and the other actions.

use app::admin::actions::SharePreview;
use app::admin::feature_flags::feature_flags;
use app::admin::navigation::OperationsCluster;
use app::admin::resources::PostResource;
use app::models::User;
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_feature_flags::{FlagResource, PickedInput, TurnOnFor};
use halogen_react::React;
use laravel::testing::prelude::*;

use crate::support::{Masthead, draft, forge};

const PAGE: &str = "/admin/forge/operations/feature-flags";

#[test]
fn the_feature_flags_plugin_conforms() {
    assert_plugin_conforms::<User, React>(feature_flags());
}

#[laravel::test]
async fn the_editors_and_the_admins_see_the_flags(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    for member in [&masthead.admin, &masthead.editor] {
        app.get(PAGE)
            .acting_as_past_challenge(member)
            .await
            .assert_ok()
            .assert_halogen();
    }
    for member in [&masthead.author, &masthead.moderator, &masthead.viewer] {
        app.get(PAGE).acting_as_past_challenge(member).await.assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn a_writer_shares_previews_once_the_editor_in_chief_opens_them(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let masthead = Masthead::hire().await?;
    let post = draft(&masthead.author, "Quotes to check").await?;
    let share = async || {
        app.halogen()
            .tenant(&forge)
            .call_action::<PostResource, SharePreview>(post.id, ())
            .acting_as_past_challenge(&masthead.author)
            .await
    };
    share().await.assert_forbidden();

    for (member, may) in [(&masthead.editor, false), (&masthead.admin, true)] {
        let holder = format!("0|{}", masthead.author.id);
        let answer = app
            .halogen()
            .tenant(&forge)
            .in_cluster::<OperationsCluster>()
            .call_action::<FlagResource<User>, TurnOnFor<User>>("shared_previews", PickedInput { holder })
            .acting_as_past_challenge(member)
            .await;
        if may {
            answer.assert_redirect();
        } else {
            answer.assert_forbidden();
        }
    }
    share().await.assert_redirect();
    Ok(())
}
