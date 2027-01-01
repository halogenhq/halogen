use laravel::db;
use laravel::event::Event;
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::time::ToSpan;
use spatie_laravel_webhook_server::EventData;

use crate::delivery::{Delivery, DeliveryAttempt, DeliveryStatus};
use crate::endpoint::Endpoint;
use crate::event::PING;
use crate::settings;

/// The plugin turned a webhook off, since its deliveries kept failing. Listen to it to tell somebody.
#[derive(Debug, Clone, Event)]
pub struct WebhookDisabled {
    pub id: i64,
    pub name: String,
    pub url: String,
    pub tenant: Option<String>,
    /// The deliveries in a row that failed.
    pub failures: i64,
}

/// Keeps a try of a delivery, and counts a delivery that failed for good against its webhook.
pub(crate) async fn attempt(data: &EventData, is_last: bool) -> laravel::Result<()> {
    let id: Uuid = data.webhook.uuid.parse()?;
    let disabled = db::transaction(async |_| {
        let Some(mut delivery) = Delivery::query()
            .filter(Delivery::id.eq(id))
            .lock_for_update()
            .first()
            .await?
        else {
            return Ok(None);
        };
        let now = laravel::now();
        let number = delivery.attempts + 1;
        let response_status = data.response.as_ref().map(|response| i32::from(response.status));
        create!(DeliveryAttempt {
            delivery_id: delivery.id,
            number,
            response_status,
            response_body: data.response.as_ref().and_then(|response| text(&response.body)),
            error: data.error_message.as_deref().and_then(|error| text(error.as_bytes())),
            duration_ms: i64::try_from(data.elapsed.as_millis()).unwrap_or(i64::MAX),
            created_at: now.clone(),
        })
        .await?;
        let status = match (data.error_message.is_some(), is_last) {
            (false, _) => DeliveryStatus::Delivered,
            (true, true) => DeliveryStatus::Failed,
            (true, false) => DeliveryStatus::Pending,
        };
        let finished_at = (status != DeliveryStatus::Pending).then(|| now.timestamp());
        update!(delivery {
            attempts: number,
            status,
            response_status,
            finished_at,
        })
        .await?;
        if delivery.event == PING {
            return Ok(None);
        }
        match status {
            DeliveryStatus::Pending => Ok(None),
            DeliveryStatus::Delivered => {
                update!(Endpoint::query().filter(Endpoint::id.eq(delivery.endpoint_id) & Endpoint::failures.gt(0)) {
                    failures: 0,
                    failing_since: None,
                })
                .await?;
                Ok(None)
            }
            DeliveryStatus::Failed => failed(delivery.endpoint_id).await,
        }
    })
    .await?;
    if let Some(disabled) = disabled {
        disabled.dispatch().await?;
    }
    Ok(())
}

// A webhook goes off once enough deliveries in a row failed over at least a day, so a short outage leaves it on however
// many events fell in it.
async fn failed(endpoint_id: i64) -> laravel::Result<Option<WebhookDisabled>> {
    let Some(mut endpoint) = Endpoint::query()
        .filter(Endpoint::id.eq(endpoint_id))
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(None);
    };
    if !endpoint.is_active {
        return Ok(None);
    }
    let now = laravel::now().timestamp();
    let failures = endpoint.failures + 1;
    let failing_since = endpoint.failing_since.unwrap_or(now);
    let limit = settings::of(endpoint.tenant.as_deref()).await?.disable_after;
    let disables = limit.is_some_and(|limit| failures >= i64::from(limit)) && failing_since <= now - 24.hours();
    update!(endpoint {
        failures,
        failing_since,
        is_active: !disables,
        disabled_at: disables.then_some(now),
    })
    .await?;
    Ok(disables.then(|| WebhookDisabled {
        id: endpoint.id,
        name: endpoint.name.clone(),
        url: endpoint.url.clone(),
        tenant: endpoint.tenant.clone(),
        failures,
    }))
}

// PostgreSQL stores no NUL in text, and an answer may hold bytes that aren't text.
fn text(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes).replace('\0', "");
    (!text.is_empty()).then_some(text)
}
