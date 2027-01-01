mod support;

use halogen::{DiscussionChannel, NotifiableKey, Panel, any_user};
use laravel::notification::Receives;
use support::{Post, User};

impl Receives<DiscussionChannel> for User {
    fn route(&self) -> Option<NotifiableKey> {
        Some(NotifiableKey::new(self.id))
    }
}

// Each store of a panel is a model that derives the store's trait, whose column names the panel reads.
fn main() {
    let panel = || Panel::new(any_user::<User>);
    let _ = panel().activity_log::<Post>();
    let _ = panel().saved_views::<Post>();
    let _ = panel().collaboration_drafts::<Post>();
    let _ = panel().discussions::<Post>();
    let _ = panel().database_notifications::<Post>();
    let _ = panel().access_tokens::<Post>();
    let _ = panel().conversations::<Post>();
    let _ = panel().screens::<Post>();
    let _ = panel().oauth::<Post>();
    let _ = panel().dashboard_layouts::<Post>();
    let _ = panel().discussion_mutes::<Post>();
}
