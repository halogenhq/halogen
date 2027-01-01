use std::marker::PhantomData;

use halogen::i18n::Label;
use laravel::container::Registrar;
use laravel::event::Event;
use laravel::foundation::{Providers, ServiceProvider};
use laravel::queue::{Queueable, job};
use laravel::time::ToSpan;
use serde::Serialize;
use serde_json::Value;

use crate::delivery::{self, Calls, Delivery};
use crate::endpoint::Endpoint;
use crate::settings::{self, Installed};

/// The event that Send test sends.
pub(crate) const PING: &str = "ping";

/// An event of the application that the panel's webhooks may receive. The application dispatches it as any
/// event of its own, and the plugin sends it once the transaction around it commits.
pub trait WebhookEvent: Send + Sync + 'static {
    /// The `type` of the body, such as `post.published`. Receivers and the stored webhooks keep it, so don't
    /// change it.
    const NAME: &'static str;

    /// What the webhook's form calls it, such as "A post is published".
    fn label() -> Label;

    /// The tenant whose webhooks receive it, as `Publication:3`: the model's name and its key, as
    /// [`halogen::tenancy::id`] writes them. In a panel without tenants, leave it out.
    fn tenant(&self) -> Option<String> {
        None
    }

    /// The `data` of the body.
    fn payload(&self) -> impl Future<Output = laravel::Result<Value>> + Send;
}

#[derive(Clone)]
pub(crate) struct DeclaredEvent {
    pub(crate) name: &'static str,
    pub(crate) label: fn() -> Label,
    pub(crate) listen: fn(&mut Providers),
}

impl DeclaredEvent {
    pub(crate) fn of<E: WebhookEvent>() -> Self {
        Self {
            name: E::NAME,
            label: E::label,
            listen: |providers| {
                providers.add(EventServiceProvider::<E>(PhantomData));
            },
        }
    }
}

// A type for each event, so that two panels that declare the same one send it once.
struct EventServiceProvider<E>(PhantomData<fn() -> E>);

impl<E: WebhookEvent> ServiceProvider for EventServiceProvider<E> {
    fn register(&self, app: &mut Registrar) {
        app.events().listen(queue_event::<E>);
    }
}

async fn queue_event<E: WebhookEvent>(event: Event<E>) -> laravel::Result<()> {
    SendEvent {
        event: E::NAME.to_owned(),
        tenant: event.tenant(),
        body: body(E::NAME, &event.payload().await?)?,
    }
    .dispatch()
    .await?;
    Ok(())
}

#[derive(Serialize)]
struct Body<'a> {
    r#type: &'a str,
    timestamp: String,
    data: &'a Value,
}

pub(crate) fn body(event: &str, data: &Value) -> laravel::Result<String> {
    Ok(serde_json::to_string(&Body {
        r#type: event,
        timestamp: laravel::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
        data,
    })?)
}

/// The job that finds an event's webhooks and makes a delivery for each.
#[derive(Debug, Clone, Queueable)]
pub struct SendEvent {
    pub event: String,
    pub tenant: Option<String>,
    pub body: String,
}

#[job(name = "halogen.webhooks.send", tries = 3, backoff = [10.seconds(), 1.minutes()])]
impl SendEvent {
    async fn handle(self) -> laravel::Result<()> {
        let installed = laravel::resolve::<Installed>().await?;
        if self.tenant.is_none() && !installed.has_panel_without_tenants() {
            laravel::report(laravel::Error::msg(format!(
                "the event `{}` names no tenant, and only panels with tenants have webhooks: return one from its \
                 `tenant`",
                self.event
            )));
            return Ok(());
        }
        let tries = settings::of(self.tenant.as_deref()).await?.tries;
        let endpoints = Endpoint::query()
            .filter(Endpoint::of(self.tenant.as_deref()) & Endpoint::is_active.eq(true))
            .get()
            .await?;
        // The deliveries are stored together before the first is queued, so a try of this job that fails has sent none
        // of them.
        let deliveries: Vec<(Endpoint, Delivery)> = laravel::db::transaction(async |_| {
            let mut deliveries = Vec::new();
            for endpoint in endpoints {
                if endpoint.events.contains(&self.event) {
                    let delivery = delivery::store(&endpoint, &self.event, &self.body).await?;
                    deliveries.push((endpoint, delivery));
                }
            }
            Ok(deliveries)
        })
        .await?;
        for (endpoint, delivery) in &deliveries {
            let calls = Calls { tries, is_asked: false };
            if let Err(error) = delivery::queue(endpoint, delivery, calls, delivery::unsent()).await {
                laravel::report(error);
            }
        }
        Ok(())
    }
}
