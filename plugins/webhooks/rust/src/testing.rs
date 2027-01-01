use laravel::queue::QueueFake;

use crate::{SendEvent, WebhookEvent};

/// Asserts that the application dispatched the event `E`, which the plugin queued for the webhooks.
///
/// ```ignore
/// let queue = queue::fake();
/// publish(&post).await?;
/// assert_webhook_sent::<PostPublished>(&queue);
/// ```
///
/// # Panics
///
/// When no webhook event of that name was queued.
#[track_caller]
pub fn assert_webhook_sent<E: WebhookEvent>(queue: &QueueFake) {
    queue.assert_pushed_where::<SendEvent>(|job| job.event == E::NAME);
}
