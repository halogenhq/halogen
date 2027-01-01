//! The magazine's side of the Webhooks plugin: what the syndication partners hear of the posts, and the calls of the
//! newsletter's provider, which says whose address refuses mail.

use halogen_webhooks::spatie_laravel_webhook_client::{
    DatabaseWebhookCallModel, ProcessWebhookJob, QueuedJob, WebhookCall, WebhookConfig, WebhookProcessor,
};
use halogen_webhooks::{Sender, Webhooks, WebhooksUser};
use laravel::config::Section;
use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};

use crate::admin::navigation::OperationsCluster;
use crate::events::{PostPublished, PostWithdrawn};
use crate::jobs::ProcessNewsletterCall;
use crate::models::{Post, User, Visibility};

/// The provider that sends the newsletter.
#[derive(Clone, Section)]
pub struct NewsletterConfig {
    /// The secret that the provider signs its calls with. Without one, the website refuses them.
    #[env("NEWSLETTER_WEBHOOK_SECRET", default = "")]
    pub webhook_secret: String,
}

/// The webhooks and their deliveries of each title, and the provider's calls, in the Operations cluster. One provider
/// sends the newsletter of both titles, and the same editors run both, so either one's see them all.
pub fn webhooks() -> Webhooks {
    Webhooks::default()
        .event::<PostPublished>()
        .event::<PostWithdrawn>()
        .sender(
            Sender::new("newsletter", newsletter)
                .label("Newsletter provider")
                .event_at("type")
                .searchable_at(["email"]),
        )
        .across_tenants()
        .cluster::<OperationsCluster>()
}

/// Stores a call of the newsletter's provider and queues what it asks for.
pub fn newsletter() -> WebhookProcessor<DatabaseWebhookCallModel, impl ProcessWebhookJob<WebhookCall>> {
    let secret = laravel::config().section::<NewsletterConfig>().webhook_secret.clone();
    WebhookProcessor::new(
        WebhookConfig::new("newsletter", secret),
        DatabaseWebhookCallModel,
        QueuedJob::new(|call: WebhookCall| ProcessNewsletterCall { call_id: call.id }),
    )
}

/// The editors, who deal with the partners, and the admins.
impl WebhooksUser for User {
    fn can_view_webhooks(&self) -> bool {
        self.role.can_edit()
    }

    fn can_manage_webhooks(&self) -> bool {
        self.role.can_edit()
    }
}

/// Tells the partners of a post that an editor publishes as they write it.
#[listener]
pub async fn announce_new_post(event: Event<Created<Post>>) -> laravel::Result<()> {
    if is_out(event.model.published, event.model.visibility) {
        PostPublished(event.model.clone()).dispatch().await?;
    }
    Ok(())
}

/// Tells the partners as a post comes out and as it's taken back, whether by the form, an action or a colleague's page.
#[listener]
pub async fn announce_post(event: Event<Updated<Post>>) -> laravel::Result<()> {
    let was_out = is_out(
        *event.changes.old(Post::published),
        *event.changes.old(Post::visibility),
    );
    match (was_out, is_out(event.model.published, event.model.visibility)) {
        (false, true) => PostPublished(event.model.clone()).dispatch().await,
        (true, false) => PostWithdrawn(event.model.clone()).dispatch().await,
        _ => Ok(()),
    }
}

// Partners hear of what every reader may see.
fn is_out(published: bool, visibility: Visibility) -> bool {
    published && visibility == Visibility::Public
}
