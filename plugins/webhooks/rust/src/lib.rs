//! Webhooks in a Halogen panel, over Spatie's `laravel-webhook-server` and `laravel-webhook-client`: the addresses
//! that receive the application's events, each delivery with its tries, and the calls that the application receives.
//!
//! The application declares the events that it sends, and its user says who sees the webhooks and who changes them:
//!
//! ```ignore
//! use halogen_webhooks::{Sender, Webhooks};
//!
//! Panel::new(AdminPolicy::view_panel).plugin_with(
//!     Webhooks::default()
//!         .event::<PostPublished>()
//!         .sender(Sender::new("mailer", mailer::processor).label("Mailer").event_at("type")),
//! )
//! ```

mod calls;
mod delivery;
mod endpoint;
mod event;
mod job;
mod policy;
mod record;
mod settings;
mod testing;

use std::collections::HashSet;
use std::sync::OnceLock;

use halogen::i18n::Label;
use halogen::{AnyPanel, Cluster, Panel, PanelId, Placement, Plugin, ResourcePage};
use laravel::auth::Authenticatable;
use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::{Providers, ServiceProvider};
use laravel::hash::PasswordHash;
use laravel::str::Uuid;
use laravel::time::{ExactDuration, ToSpan};
use serde::{Deserialize, Serialize};
pub use spatie_laravel_webhook_client;
pub use spatie_laravel_webhook_server;

use self::calls::CallsPlacement;
pub use self::calls::{
    ProcessAgain, ProcessSelectedAgain, ReceivedCall, ReceivedCallResource, ReceivedCallStatus, ReceivedCalls, Sender,
};
pub use self::delivery::{
    DeliveriesRelationManager, Delivery, DeliveryAttempt, DeliveryResource, DeliveryStatus, SendAgain,
    SendSelectedAgain,
};
pub use self::endpoint::{ChangeSecret, Endpoint, EndpointResource, EndpointStatus, SendTest, ShowSecret};
use self::event::{DeclaredEvent, PING};
pub use self::event::{SendEvent, WebhookEvent};
pub use self::job::CallWebhook;
pub use self::policy::{WebhookCallPolicy, WebhookPolicy, WebhooksUser};
pub use self::record::WebhookDisabled;
use self::settings::Installed;
pub use self::testing::assert_webhook_sent;

laravel::db::migrations!(fn migrations = "database/migrations");

type DeliveryUrl = fn(&Placement, ResourcePage<'_, Uuid>) -> laravel::Result<String>;

/// The webhooks of the panel, under the sidebar group Webhooks.
#[derive(Clone)]
pub struct Webhooks {
    placement: Placement,
    pub(crate) events: Vec<DeclaredEvent>,
    pub(crate) senders: Vec<Sender>,
    pub(crate) private_hosts: Vec<String>,
    pub(crate) tries: u32,
    pub(crate) disable_after: Option<u32>,
    retention: ExactDuration,
    across_tenants: bool,
    // The pages of the deliveries in the panel that added this value.
    delivery_url: OnceLock<DeliveryUrl>,
}

impl Default for Webhooks {
    fn default() -> Self {
        Self {
            placement: Placement::default().navigation_group("Webhooks"),
            events: Vec::new(),
            senders: Vec::new(),
            private_hosts: Vec::new(),
            tries: 5,
            disable_after: Some(10),
            retention: 30.days().into(),
            across_tenants: false,
            delivery_url: OnceLock::new(),
        }
    }
}

impl Webhooks {
    /// Offers the application's event `E` to the webhooks, which the plugin sends each time the application
    /// dispatches it.
    pub fn event<E: WebhookEvent>(mut self) -> Self {
        self.events.push(DeclaredEvent::of::<E>());
        self
    }

    /// Shows the calls that the application receives from `sender`, and adds the Received calls page.
    pub fn sender(mut self, sender: Sender) -> Self {
        self.senders.push(sender);
        self
    }

    /// Lets a webhook's address have one of `hosts`, which may be private and may use `http`, as an intranet's or a
    /// development machine's: `private_hosts(["localhost"])`.
    pub fn private_hosts<H: Into<String>>(mut self, hosts: impl IntoIterator<Item = H>) -> Self {
        self.private_hosts.extend(hosts.into_iter().map(Into::into));
        self
    }

    /// Tries a delivery `tries` times, 5 by default.
    ///
    /// # Panics
    ///
    /// When `tries` is zero.
    #[track_caller]
    pub fn tries(mut self, tries: u32) -> Self {
        assert!(tries > 0, "a webhook is tried at least once");
        self.tries = tries;
        self
    }

    /// Turns a webhook off once `failures` deliveries in a row failed over at least a day, 10 by default.
    ///
    /// # Panics
    ///
    /// When `failures` is zero.
    #[track_caller]
    pub fn disable_after(mut self, failures: u32) -> Self {
        assert!(failures > 0, "a webhook goes off after at least one failure");
        self.disable_after = Some(failures);
        self
    }

    /// Keeps a webhook on however many of its deliveries fail.
    pub fn without_disabling(mut self) -> Self {
        self.disable_after = None;
        self
    }

    /// Keeps the deliveries for `retention`, 30 days by default, until `halogen:prune` deletes them.
    ///
    /// # Panics
    ///
    /// When `retention` is shorter than a second.
    #[track_caller]
    pub fn retention(mut self, retention: impl Into<ExactDuration>) -> Self {
        self.retention = retention.into();
        assert!(
            self.retention.as_secs() >= 1,
            "the deliveries' retention isn't positive"
        );
        self
    }

    /// Shows the received calls in a panel with tenants, to every tenant that the policy lets see them, since
    /// Spatie's table names no tenant.
    pub fn across_tenants(mut self) -> Self {
        self.across_tenants = true;
        self
    }

    /// Files the pages in the application's cluster `C`, under its path and in its sub-navigation.
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    /// Files the pages under the application's sidebar `group` in place of the plugin's.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }

    pub(crate) fn declares(&self, event: &str) -> bool {
        self.events.iter().any(|declared| declared.name == event)
    }

    pub(crate) fn label_of(&self, event: &str) -> Option<String> {
        if event == PING {
            return Some(Label::from("A test").text());
        }
        let declared = self.events.iter().find(|declared| declared.name == event)?;
        Some((declared.label)().text())
    }

    /// The page of the delivery in the request's panel and tenant.
    pub(crate) fn delivery_url(&self, id: &Uuid) -> Option<String> {
        let url = self.delivery_url.get()?;
        url(&self.placement, ResourcePage::View(id)).ok()
    }

    pub(crate) fn sender_named(&self, name: &str) -> Option<&Sender> {
        self.senders.iter().find(|sender| sender.name == name)
    }

    fn problem(&self, has_tenancy: bool) -> Option<String> {
        let mut names = HashSet::from([PING]);
        if let Some(event) = self.events.iter().find(|event| !names.insert(event.name)) {
            return Some(format!(
                "names two events `{}`, or one as the test that it sends: give each `WebhookEvent` a `NAME` of its own",
                event.name
            ));
        }
        let mut names = HashSet::new();
        if let Some(sender) = self.senders.iter().find(|sender| !names.insert(&sender.name)) {
            return Some(format!("has two senders `{}`", sender.name));
        }
        (has_tenancy && !self.senders.is_empty() && !self.across_tenants).then(|| {
            "has tenants, and the received calls belong to none: call `across_tenants()` when whoever sees them may \
             see every tenant's, or leave out the senders"
                .to_owned()
        })
    }
}

impl<U: WebhooksUser, P: PanelId> Plugin<U, P> for Webhooks {
    const ID: &'static str = "webhooks";
    const SCHEMA: u32 = 1;
    const VERSION: Option<&'static str> = Some(env!("CARGO_PKG_VERSION"));
    type Config = ();

    fn providers(&self, providers: &mut Providers) {
        providers.add(SpatieWebhookServer(spatie_laravel_webhook_server::service_provider()));
        providers.add(WebhooksServiceProvider);
        for event in &self.events {
            (event.listen)(providers);
        }
    }

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        self.delivery_url
            .get_or_init(|| DeliveryResource::<U>::configured_url_in::<P>);
        let retention = *self.retention;
        let panel = panel
            .configured_resource(EndpointResource::<U>::with_configuration(self.placement.clone()))
            .configured_resource(DeliveryResource::<U>::with_configuration(self.placement.clone()))
            .on_prune("webhook deliveries", move || async move {
                Delivery::query()
                    .filter(Delivery::created_at.lt(laravel::now() - retention))
                    .delete()
                    .await
            });
        if self.senders.is_empty() {
            panel
        } else {
            panel.configured_resource(ReceivedCallResource::<U>::with_configuration(CallsPlacement {
                placement: self.placement.clone(),
                is_searchable: self.senders.iter().any(Sender::is_searchable),
            }))
        }
    }

    async fn boot(&self, panel: &AnyPanel<U>, _config: &()) -> laravel::Result<()> {
        if let Some(problem) = self.problem(panel.has_tenancy()) {
            return Err(laravel::Error::msg(format!("the panel `{}` {problem}", panel.id())));
        }
        laravel::resolve::<Installed>()
            .await?
            .add(panel.id(), panel.has_tenancy(), self.clone());
        Ok(())
    }
}

struct WebhooksServiceProvider;

impl ServiceProvider for WebhooksServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.instance(Installed::default());
        app.instance(ReceivedCalls);
        app.migrations().add(migrations());
        app.translations(laravel::embed!("lang"));
    }
}

// Every Spatie package's provider is one type, `Package`, and Laravel registers a provider type once
// (spatie/laravel-package-tools-rust#17).
struct SpatieWebhookServer<P>(P);

impl<P: ServiceProvider> ServiceProvider for SpatieWebhookServer<P> {
    fn providers(&self, providers: &mut Providers) {
        self.0.providers(providers);
    }

    fn config(&self, config: &mut Config, env: &Env) {
        self.0.config(config, env);
    }

    fn register(&self, app: &mut Registrar) {
        self.0.register(app);
    }

    fn boot(&self, app: &Container) -> impl Future<Output = laravel::Result<()>> + Send {
        self.0.boot(app)
    }
}

/// The user whom the plugin directory's check signs in, who may do everything.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CheckUser {
    pub id: i64,
}

impl Authenticatable for CheckUser {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

impl WebhooksUser for CheckUser {
    fn can_view_webhooks(&self) -> bool {
        true
    }

    fn can_manage_webhooks(&self) -> bool {
        true
    }
}
