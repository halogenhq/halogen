use halogen_webhooks::spatie_laravel_webhook_client::Error;
use laravel::http::{Request, Response};

use crate::admin::webhooks;

/// A call of the newsletter's provider, such as about a reader whose address refuses mail. Its signature is what lets
/// it in.
pub async fn receive(request: Request) -> Result<Response, Error> {
    webhooks::newsletter().process(request).await
}
