// Spatie's webhook server sends through a job that offers no way to set up its HTTP client, and documents replacing that
// job. This one repeats its retry, from its `job.rs`, whose license is in `LICENSE-spatie-laravel-webhook-server`.

use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::time::{Duration, Instant};

use halogen::public_network;
use laravel::http::client;
use laravel::queue::{Attempt, Queueable, job};
use laravel::str::Uuid;
use laravel::stream::StreamExt;
use laravel::time::ToSpan;
use spatie_laravel_webhook_server::{
    BackoffStrategy, Config, Error, EventData, EventKind, ExponentialBackoffStrategy, PreparedWebhook, ResponseData,
};
use tokio::time::timeout;

use crate::delivery::{self, Calls, Delivery};
use crate::endpoint::Endpoint;
use crate::record;
use crate::settings;

// How much of an answer is read and kept.
pub(crate) const ANSWER_LIMIT: usize = 16 * 1024;

/// The job that calls a webhook's address once, and queues the next try.
#[derive(Debug, Clone, Queueable)]
pub struct CallWebhook {
    pub webhook: PreparedWebhook,
}

impl CallWebhook {
    pub(crate) fn new(webhook: PreparedWebhook) -> Self {
        Self { webhook }
    }
}

// The call counts its own tries. An error comes from before the address is called, such as from the database.
#[job(
    name = "halogen.webhooks.call",
    tries = 4294967295,
    max_errors = 5,
    backoff = [10.seconds(), 1.minutes(), 10.minutes()]
)]
impl CallWebhook {
    async fn handle(self, attempt: &Attempt) -> laravel::Result<()> {
        // A webhook's deliveries go with it, and their calls with them.
        let Some((endpoint, delivery)) = subject_of(&self.webhook).await? else {
            attempt.delete();
            return Ok(());
        };
        let calls = Calls {
            tries: self.webhook.tries,
            is_asked: self.webhook.meta["is_asked"] == true,
        };
        if !endpoint.is_active && !calls.is_asked {
            delivery::settle(delivery.id, delivery::unsent()).await?;
            attempt.delete();
            return Ok(());
        }
        // The address and the secret may have changed since the last try.
        let webhook = delivery::call_of(&endpoint, &delivery, calls).prepare()?;
        let hosts = settings::of(endpoint.tenant.as_deref()).await?.private_hosts;
        let application = laravel::config();
        let config = application.section::<Config>();

        let started = Instant::now();
        let answer = call(&webhook, &hosts).await;
        let elapsed = started.elapsed();

        // The address was called, so nothing from here on may fail the job, which would call it again.
        let (response, error) = match answer {
            Ok(response) if (200..300).contains(&response.status) => (Some(response), None),
            Ok(response) => {
                let error = Error::HttpStatus(response.status).to_string();
                (Some(response), Some(("http_status", error)))
            }
            Err(error) => (None, Some(("transport", error))),
        };
        let is_last = attempt.connection() == "sync" || attempt.number() >= webhook.tries;
        let kinds: &[EventKind] = match (&error, is_last) {
            (None, _) => &[EventKind::Succeeded],
            (Some(_), false) => &[EventKind::Failed],
            (Some(_), true) => &[EventKind::Failed, EventKind::FinalFailed],
        };
        let wait = config.backoff_strategies.get(&webhook.backoff_strategy).map_or_else(
            || ExponentialBackoffStrategy.wait_after_attempt(attempt.number()),
            |strategy| strategy.wait_after_attempt(attempt.number()),
        );
        let (error_type, error_message) = error.map(|(kind, message)| (kind.to_owned(), message)).unzip();
        let data = EventData {
            webhook,
            attempt: attempt.number(),
            response,
            error_type,
            error_message,
            elapsed,
        };
        if let Err(error) = record::attempt(&data, is_last).await {
            laravel::report(error);
        }
        for kind in kinds {
            if let Err(error) = config.events.dispatch(*kind, data.clone()).await {
                laravel::report(error);
            }
        }
        if data.error_message.is_some() {
            if is_last {
                attempt.delete();
            } else {
                attempt.release(wait);
            }
        }
        Ok(())
    }

    async fn failed(self, _error: &laravel::Error) -> laravel::Result<()> {
        delivery::settle(self.webhook.uuid.parse()?, delivery::unsent()).await
    }
}

async fn subject_of(webhook: &PreparedWebhook) -> laravel::Result<Option<(Endpoint, Delivery)>> {
    let Ok(id) = webhook.uuid.parse::<Uuid>() else {
        return Ok(None);
    };
    let Some(delivery) = Delivery::find(id).await? else {
        return Ok(None);
    };
    let endpoint = Endpoint::find(delivery.endpoint_id).await?;
    Ok(endpoint.map(|endpoint| (endpoint, delivery)))
}

async fn call(webhook: &PreparedWebhook, private_hosts: &[String]) -> Result<ResponseData, String> {
    public_network::check(&webhook.url, private_hosts).map_err(|error| error.to_string())?;
    let response = client::post(&webhook.url)
        .timeout(webhook.timeout)
        .redact_url()
        .body(webhook.body.clone(), "application/json")
        .headers(&webhook.headers)
        .configure_transport(public_network::transport(private_hosts))
        .stream()
        .await
        .map_err(|error| cause(&error))?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .keys()
        .map(|name| {
            let values = response.headers().get_all(name).iter();
            (
                name.to_string(),
                values.map(|value| value.as_bytes().to_vec()).collect(),
            )
        })
        .collect::<BTreeMap<String, Vec<Vec<u8>>>>();
    Ok(ResponseData {
        status,
        headers,
        body: start_of(response, webhook.timeout).await,
        url: webhook.url.clone(),
    })
}

// The status decides, so an answer that stops halfway keeps the part that came.
async fn start_of(response: client::StreamedResponse, limit: Duration) -> Vec<u8> {
    let mut body = Vec::new();
    let mut chunks = response.chunks();
    let read = async {
        while body.len() < ANSWER_LIMIT {
            match chunks.next().await {
                Some(Ok(chunk)) => body.extend_from_slice(&chunk),
                _ => break,
            }
        }
    };
    let _ = timeout(limit, read).await;
    body.truncate(ANSWER_LIMIT);
    body
}

// The last source says what happened, such as that the host is a private one.
fn cause(error: &client::Error) -> String {
    let mut cause: &dyn StdError = error;
    while let Some(source) = cause.source() {
        cause = source;
    }
    cause.to_string()
}
