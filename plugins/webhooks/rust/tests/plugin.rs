//! The Webhooks plugin conforms to the panel's plugin contract, and in an application of its own it sends the
//! application's events to the webhooks that ask for them, keeps each try, turns off a webhook that failed for a day,
//! refuses a private address, shows the secret to who confirms their password, and lists and processes again the calls
//! that Spatie's webhook client stored. The tests run on SQLite, or on the database that `DATABASE_URL` names.

use halogen::testing::prelude::*;
use halogen::testing::{ConfirmsPasswords, assert_plugin_conforms, assert_plugin_conforms_in, plugin_app};
use halogen::{HasTenants, Panel, Status, Tenant, any_user};
use halogen_react::React;
use halogen_webhooks::spatie_laravel_webhook_client::{
    DatabaseWebhookCallModel, QueuedJob, WebhookCall, WebhookConfig, WebhookProcessor,
};
use halogen_webhooks::spatie_laravel_webhook_server::Config as ServerConfig;
use halogen_webhooks::{
    CallWebhook, ChangeSecret, CheckUser, Delivery, DeliveryAttempt, DeliveryResource, DeliveryStatus, Endpoint,
    EndpointResource, EndpointStatus, ProcessAgain, ReceivedCallResource, SendAgain, SendEvent, SendPing, Sender,
    ShowSecret, WebhookDisabled, WebhookEvent, Webhooks, WebhooksUser, assert_webhook_sent,
};
use laravel::Application;
use laravel::auth::Authenticatable;
use laravel::db::{self, Json, values};
use laravel::event::{self, Event};
use laravel::foundation::ApplicationBuilder;
use laravel::hash::PasswordHash;
use laravel::http::client::{self, HttpFake};
use laravel::model::{create, model, update};
use laravel::queue::{self, Queueable, job};
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde::Serialize;
use serde_json::{Value, json};

laravel::db::migrations!(fn migrations = "tests/database/migrations");

/// A post came out.
#[derive(Debug, Clone, Event)]
struct PostPublished {
    id: i64,
    title: String,
    publication: Option<i64>,
}

impl WebhookEvent for PostPublished {
    const NAME: &'static str = "post.published";

    fn label() -> halogen::i18n::Label {
        "A post is published".into()
    }

    fn tenant(&self) -> Option<String> {
        self.publication.map(|id| format!("Publication:{id}"))
    }

    async fn payload(&self) -> laravel::Result<Value> {
        Ok(json!({ "title": self.title, "id": self.id }))
    }
}

fn published(publication: Option<i64>) -> PostPublished {
    PostPublished {
        id: 7,
        title: "Hello".to_owned(),
        publication,
    }
}

/// What the application does with a mailer's call.
#[derive(Debug, Clone, Queueable)]
struct ProcessMailerCall {
    call: i64,
}

#[job(name = "tests.process-mailer-call")]
impl ProcessMailerCall {
    async fn handle(self) -> laravel::Result<()> {
        Ok(())
    }
}

fn mailer() -> Sender {
    Sender::new("mailer", || {
        WebhookProcessor::new(
            WebhookConfig::new("mailer", "shared"),
            DatabaseWebhookCallModel,
            QueuedJob::new(|call: WebhookCall| ProcessMailerCall { call: call.id }),
        )
    })
    .label("Mailer")
    .event_at("type")
    .searchable_at(["email", "message.id"])
}

/// A member of the staff: the first changes the webhooks, the second sees them, and the others don't.
#[derive(Clone, Debug, Serialize)]
struct Member {
    id: i64,
}

impl Authenticatable for Member {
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

impl WebhooksUser for Member {
    fn can_view_webhooks(&self) -> bool {
        self.id <= 2
    }

    fn can_manage_webhooks(&self) -> bool {
        self.id == 1
    }
}

const ADA: Member = Member { id: 1 };
const BAO: Member = Member { id: 2 };
const EVE: Member = Member { id: 3 };

/// A publication, whose members keep webhooks of its own.
#[model(route_key = "slug")]
struct Publication {
    id: i64,
    slug: String,
    name: String,
}

impl Tenant for Publication {
    fn name(&self) -> String {
        self.name.clone()
    }
}

impl HasTenants<Publication> for Member {
    async fn tenants(&self) -> laravel::Result<Vec<Publication>> {
        Publication::query().get().await
    }

    async fn can_access_tenant(&self, _publication: &Publication) -> laravel::Result<bool> {
        Ok(true)
    }
}

fn webhooks() -> Webhooks {
    Webhooks::default().event::<PostPublished>().sender(mailer())
}

fn panel(webhooks: Webhooks) -> Panel<Member> {
    Panel::new(any_user::<Member>).renderer::<React>().plugin_with(webhooks)
}

fn configure(panel: Panel<Member>) -> ApplicationBuilder {
    let app = plugin_app(env!("CARGO_MANIFEST_DIR"), panel)
        .with_migrations(migrations())
        .with_providers(|providers| {
            providers.add(halogen_webhooks::spatie_laravel_webhook_client::service_provider());
        });
    match std::env::var("DATABASE_URL") {
        Ok(url) => app.with_env("DATABASE_URL", url),
        Err(_) => app,
    }
}

fn create() -> Application {
    configure(panel(webhooks())).create()
}

/// The application whose calls wait for a worker, which tries them again.
fn create_with_a_worker() -> Application {
    configure(panel(webhooks()))
        .with_env("QUEUE_CONNECTION", "database")
        .create()
}

/// The application whose webhook server names a queue connection that isn't there, which refuses each call.
fn create_with_a_queue_that_is_down() -> Application {
    configure(panel(webhooks()))
        .with_config(|config, _| {
            config.set(ServerConfig {
                connection: Some("gone".to_owned()),
                ..ServerConfig::default()
            });
        })
        .create()
}

fn create_with_two_failures() -> Application {
    configure(panel(webhooks().disable_after(2))).create()
}

fn create_with_tenants() -> Application {
    configure(panel(Webhooks::default().event::<PostPublished>()).tenant::<Publication>()).create()
}

async fn endpoint(tenant: Option<&str>, events: &[&str]) -> laravel::Result<Endpoint> {
    create!(Endpoint {
        tenant: tenant.map(str::to_owned),
        name: "Partner",
        url: "https://partner.example/hooks",
        events: events.iter().map(|event| (*event).to_owned()).collect::<Vec<_>>(),
        secret: "s3cret-of-the-partner",
    })
    .await
}

async fn deliveries() -> laravel::Result<Vec<Delivery>> {
    Delivery::query().order_by(Delivery::created_at).get().await
}

fn answers(status: u16) -> HttpFake {
    client::fake().with(
        "partner.example/*",
        client::response().status(status).body("Thanks\0 a lot"),
    )
}

#[test]
fn the_plugin_conforms() {
    assert_plugin_conforms::<Member, React>(webhooks());
    assert_plugin_conforms::<CheckUser, React>(Webhooks::default());
    assert_plugin_conforms::<CheckUser, React>(
        Webhooks::default().navigation_group("Integrations").without_disabling(),
    );
}

#[test]
fn the_plugin_conforms_in_a_panel_with_tenants() {
    let panel = Panel::new(any_user::<Member>)
        .tenant::<Publication>()
        .plugin_with(webhooks().across_tenants());
    assert_plugin_conforms_in::<Webhooks, React, _, _>(panel);
}

#[laravel::test]
async fn a_panel_with_tenants_says_that_every_tenant_may_see_the_received_calls() {
    let app = configure(panel(webhooks()).tenant::<Publication>()).create();
    let error = app.boot().await.unwrap_err().to_string();
    assert!(error.contains("across_tenants()"), "{error}");
}

#[laravel::test(app = create)]
async fn an_event_goes_to_the_webhooks_that_ask_for_it(_app: Application) -> laravel::Result<()> {
    let http = answers(200);
    let partner = endpoint(None, &["post.published"]).await?;
    endpoint(None, &["post.withdrawn"]).await?;
    published(None).dispatch().await?;

    http.assert_sent_count(1);
    let sent = deliveries().await?;
    assert_eq!(sent.len(), 1);
    let delivery = &sent[0];
    assert_eq!(delivery.endpoint_id, partner.id);
    assert_eq!(delivery.status, DeliveryStatus::Delivered);
    assert_eq!((delivery.attempts, delivery.response_status), (1, Some(200)));
    http.assert_sent(|request| {
        request.url() == "https://partner.example/hooks"
            && request.has_header("webhook-id", &delivery.id.to_string())
            && request.header("signature").is_some()
            && request.body() == delivery.payload.as_bytes()
            && request.data()["type"] == "post.published"
            && request.data()["data"] == json!({ "title": "Hello", "id": 7 })
    });
    let tries = DeliveryAttempt::query().get().await?;
    assert_eq!(tries.len(), 1);
    assert_eq!(tries[0].response_body.as_deref(), Some("Thanks a lot"));
    Ok(())
}

#[laravel::test(app = create)]
async fn an_event_of_a_rolled_back_transaction_is_never_sent(_app: Application) -> laravel::Result<()> {
    let http = answers(200);
    endpoint(None, &["post.published"]).await?;
    let saved: laravel::Result<()> = db::transaction(async |_| {
        published(None).dispatch().await?;
        Err(laravel::Error::msg("the post wasn't saved"))
    })
    .await;
    assert!(saved.is_err());
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = create)]
async fn a_test_of_the_application_asserts_what_it_sends(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    published(None).dispatch().await?;
    assert_webhook_sent::<PostPublished>(&queue);
    Ok(())
}

#[laravel::test(app = create)]
async fn a_webhook_that_is_off_receives_nothing(_app: Application) -> laravel::Result<()> {
    let http = answers(200);
    let partner = endpoint(None, &["post.published"]).await?;
    update!(Endpoint::query().filter(Endpoint::id.eq(partner.id)) { is_active: false }).await?;
    published(None).dispatch().await?;
    http.assert_nothing_sent();
    assert!(deliveries().await?.is_empty());
    Ok(())
}

#[laravel::test(app = create_with_a_worker)]
async fn a_failed_try_waits_longer_each_time_and_the_last_one_ends_it(app: Application) -> laravel::Result<()> {
    let _http = answers(500);
    let queue = queue::fake();
    endpoint(None, &["post.published"]).await?;
    app.job(SendEvent {
        event: "post.published".to_owned(),
        tenant: None,
        body: "{}".to_owned(),
    })
    .await
    .assert_succeeded();
    let call: CallWebhook = (*queue.pushed::<CallWebhook>()[0]).clone();

    app.job(call.clone())
        .attempt(1)
        .await
        .assert_released_after(10.seconds());
    app.job(call.clone())
        .attempt(4)
        .await
        .assert_released_after(10_000.seconds());
    let delivery = deliveries().await?.remove(0);
    assert_eq!(delivery.status, DeliveryStatus::Pending);
    assert_eq!(delivery.attempts, 2);

    app.job(call).attempt(5).await.assert_deleted();
    let delivery = deliveries().await?.remove(0);
    assert_eq!(delivery.status, DeliveryStatus::Failed);
    let tries = DeliveryAttempt::query()
        .order_by(DeliveryAttempt::number.desc())
        .get()
        .await?;
    assert_eq!(tries[0].number, 3);
    assert_eq!(tries[0].error.as_deref(), Some("webhook returned HTTP 500"));
    Ok(())
}

#[laravel::test(app = create_with_a_worker)]
async fn a_call_of_a_deleted_webhook_stops(app: Application) -> laravel::Result<()> {
    let http = answers(200);
    let queue = queue::fake();
    let partner = endpoint(None, &["post.published"]).await?;
    app.job(SendEvent {
        event: "post.published".to_owned(),
        tenant: None,
        body: "{}".to_owned(),
    })
    .await
    .assert_succeeded();
    let call: CallWebhook = (*queue.pushed::<CallWebhook>()[0]).clone();
    partner.delete().await?;
    app.job(call).await.assert_deleted();
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = create_with_a_worker)]
async fn a_waiting_try_takes_the_webhook_as_it_is_and_stops_when_it_goes_off(app: Application) -> laravel::Result<()> {
    let http = answers(500);
    let queue = queue::fake();
    let mut partner = endpoint(None, &["post.published"]).await?;
    app.job(SendEvent {
        event: "post.published".to_owned(),
        tenant: None,
        body: "{}".to_owned(),
    })
    .await
    .assert_succeeded();
    let call: CallWebhook = (*queue.pushed::<CallWebhook>()[0]).clone();
    app.job(call.clone()).attempt(1).await.assert_released();

    update!(partner {
        url: "https://partner.example/moved",
        secret: "another-secret",
    })
    .await?;
    app.job(call.clone()).attempt(2).await.assert_released();
    let sent = http.sent();
    assert_eq!(sent[1].url(), "https://partner.example/moved");
    assert_eq!(sent[0].body(), sent[1].body());
    assert_eq!(sent[0].header("webhook-id"), sent[1].header("webhook-id"));
    assert_ne!(sent[0].header("signature"), sent[1].header("signature"));

    update!(partner { is_active: false }).await?;
    app.job(call).attempt(3).await.assert_deleted();
    http.assert_sent_count(2);
    let delivery = deliveries().await?.remove(0);
    assert_eq!((delivery.status, delivery.attempts), (DeliveryStatus::Failed, 2));
    assert!(delivery.finished_at.is_some());
    Ok(())
}

#[laravel::test(app = create)]
async fn a_private_address_is_never_called(_app: Application) -> laravel::Result<()> {
    let http = client::fake();
    create!(Endpoint {
        name: "Inside",
        url: "https://127.0.0.1/hooks",
        events: vec!["post.published".to_owned()],
        secret: "s3cret",
    })
    .await?;
    published(None).dispatch().await?;
    http.assert_nothing_sent();
    let tries = DeliveryAttempt::query().get().await?;
    assert_eq!(tries[0].error.as_deref(), Some("the address isn't a public one"));
    Ok(())
}

// `localhost` resolves to the machine itself on every one that runs the tests, and no fake answers.
#[laravel::test(app = create)]
async fn a_name_that_resolves_to_a_private_address_is_never_connected_to(_app: Application) -> laravel::Result<()> {
    create!(Endpoint {
        name: "Inside",
        url: "https://localhost/hooks",
        events: vec!["post.published".to_owned()],
        secret: "s3cret",
    })
    .await?;
    published(None).dispatch().await?;
    let tries = DeliveryAttempt::query().get().await?;
    assert_eq!(tries[0].error.as_deref(), Some("the address isn't a public one"));
    assert_eq!(tries[0].response_status, None);
    Ok(())
}

#[laravel::test(app = create_with_two_failures)]
async fn a_webhook_goes_off_once_its_failures_span_a_day(app: Application) -> laravel::Result<()> {
    let _http = answers(500);
    endpoint(None, &["post.published"]).await?;
    for _ in 0..3 {
        published(None).dispatch().await?;
    }
    let partner = Endpoint::query().first_or_fail().await?;
    assert_eq!(partner.status(), EndpointStatus::On);
    assert_eq!(partner.failures, 3);

    let events = event::fake();
    app.travel(25.hours());
    app.job(SendEvent {
        event: "post.published".to_owned(),
        tenant: None,
        body: "{}".to_owned(),
    })
    .await
    .assert_succeeded();
    let partner = Endpoint::query().first_or_fail().await?;
    assert_eq!(partner.status(), EndpointStatus::Failing);
    events.assert_dispatched::<WebhookDisabled>();

    app.get("/admin/webhooks")
        .acting_as(&BAO)
        .await
        .assert_halogen()
        .reload_only(&["navigationBadges"])
        .await
        .equals("navigationBadges./admin/webhooks.label", "1");

    app.halogen::<Member>()
        .update_raw::<EndpointResource<Member>>(
            partner.id,
            json!({
                "name": "Partner",
                "url": "https://partner.example/hooks",
                "event_names": ["post.published"],
                "is_active": true,
            }),
        )
        .header("if-match", "*")
        .acting_as(&ADA)
        .await
        .assert_redirect();
    let partner = Endpoint::query().first_or_fail().await?;
    assert_eq!(partner.status(), EndpointStatus::On);
    assert_eq!((partner.failures, partner.disabled_at), (0, None));
    Ok(())
}

#[laravel::test(app = create_with_two_failures)]
async fn a_delivery_that_arrives_ends_the_count_of_failures(_app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "partner.example/*",
        client::sequence().push(client::response().status(500)).push(200),
    );
    endpoint(None, &["post.published"]).await?;
    published(None).dispatch().await?;
    published(None).dispatch().await?;
    let partner = Endpoint::query().first_or_fail().await?;
    assert_eq!((partner.failures, partner.failing_since), (0, None));
    Ok(())
}

#[laravel::test(app = create)]
async fn a_user_adds_a_webhook_whose_secret_the_plugin_makes(app: Application) -> laravel::Result<()> {
    let store = |url: &str| {
        app.halogen::<Member>().store_raw::<EndpointResource<Member>>(json!({
            "name": "Partner",
            "url": url,
            "event_names": ["post.published"],
            "is_active": true,
        }))
    };
    store("https://partner.example/hooks")
        .acting_as(&BAO)
        .from("/admin/webhooks")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "You can't change the webhooks.");
    for refused in [
        "http://partner.example",
        "https://10.0.0.8",
        "https://ada:pw@partner.example",
    ] {
        store(refused).acting_as(&ADA).await.assert_invalid(&["url"]);
    }
    store("https://partner.example/hooks")
        .acting_as(&ADA)
        .await
        .assert_redirect();
    let partner = Endpoint::query().first_or_fail().await?;
    assert_eq!(*partner.events, ["post.published"]);
    assert_eq!(partner.secret.len(), 40);
    assert_eq!(partner.tenant, None);
    Ok(())
}

#[laravel::test(app = create)]
async fn the_secret_shows_to_who_confirms_their_password_alone(app: Application) -> laravel::Result<()> {
    let partner = endpoint(None, &["post.published"]).await?;
    app.halogen::<Member>()
        .show::<EndpointResource<Member>>(partner.id)
        .acting_as(&ADA)
        .await
        .assert_ok()
        .assert_dont_see("s3cret-of-the-partner");
    let show = || {
        app.halogen::<Member>()
            .call_action::<EndpointResource<Member>, ShowSecret<Member>>(partner.id, ())
            .from("/admin/webhooks")
            .follow_redirects()
    };
    show()
        .acting_as(&BAO)
        .with_password_confirmed(&BAO)
        .await
        .assert_forbidden();
    show().acting_as(&ADA).await.assert_dont_see("s3cret-of-the-partner");
    show()
        .acting_as(&ADA)
        .with_password_confirmed(&ADA)
        .await
        .assert_see("s3cret-of-the-partner");

    app.halogen::<Member>()
        .call_action::<EndpointResource<Member>, ChangeSecret<Member>>(partner.id, ())
        .acting_as(&ADA)
        .with_password_confirmed(&ADA)
        .await
        .assert_redirect();
    let changed = Endpoint::query().first_or_fail().await?;
    assert_ne!(*changed.secret, "s3cret-of-the-partner");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_test_shows_its_answer_and_counts_no_failure(app: Application) -> laravel::Result<()> {
    let _http = answers(404);
    let mut partner = endpoint(None, &["post.published"]).await?;
    update!(partner { is_active: false }).await?;
    app.halogen::<Member>()
        .call_action::<EndpointResource<Member>, SendPing<Member>>(partner.id, ())
        .acting_as(&ADA)
        .from("/admin/webhooks")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Success, "The test is on its way. Its answer shows below.");
    let delivery = deliveries().await?.remove(0);
    assert_eq!((delivery.event.as_str(), delivery.response_status), ("ping", Some(404)));
    assert_eq!(Endpoint::query().first_or_fail().await?.failures, 0);
    app.get("/admin/webhook-deliveries?filter[event]=ping")
        .acting_as(&BAO)
        .await
        .assert_halogen()
        .equals("records.total", 1);
    Ok(())
}

#[laravel::test(app = create_with_a_queue_that_is_down)]
async fn a_delivery_that_isnt_queued_keeps_its_outcome(app: Application) -> laravel::Result<()> {
    let partner = endpoint(None, &["post.published"]).await?;
    let again = create!(Delivery {
        endpoint_id: partner.id,
        event: "post.published",
        payload: "{}",
        status: DeliveryStatus::Delivered,
        created_at: laravel::now(),
        finished_at: Some(laravel::now().timestamp()),
    })
    .await?;
    app.halogen::<Member>()
        .call_action::<DeliveryResource<Member>, SendAgain<Member>>(again.id, ())
        .acting_as(&ADA)
        .from("/admin/webhook-deliveries")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "It wasn't queued. The log has the error.");
    let kept = Delivery::find_or_fail(again.id).await?;
    assert_eq!(kept.status, DeliveryStatus::Delivered);
    assert!(kept.finished_at.is_some());

    app.halogen::<Member>()
        .call_action::<EndpointResource<Member>, SendPing<Member>>(partner.id, ())
        .acting_as(&ADA)
        .await;
    let test = Delivery::query()
        .filter(Delivery::event.eq("ping"))
        .first_or_fail()
        .await?;
    assert_eq!((test.status, test.attempts), (DeliveryStatus::Failed, 0));
    Ok(())
}

#[laravel::test(app = create)]
async fn send_again_keeps_the_body_and_the_id(app: Application) -> laravel::Result<()> {
    let http = client::fake().with(
        "partner.example/*",
        client::sequence()
            .push(client::response().status(500))
            .push(client::response().status(200).body("Thanks")),
    );
    endpoint(None, &["post.published"]).await?;
    published(None).dispatch().await?;
    let failed = deliveries().await?.remove(0);
    let again = || {
        app.halogen::<Member>()
            .call_action::<DeliveryResource<Member>, SendAgain<Member>>(failed.id, ())
    };
    again().acting_as(&BAO).await.assert_forbidden();
    again().acting_as(&ADA).await.assert_redirect();

    let delivered = deliveries().await?.remove(0);
    assert_eq!(delivered.status, DeliveryStatus::Delivered);
    assert_eq!(delivered.attempts, 2);
    let sent = http.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0].body(), sent[1].body());
    assert_eq!(sent[0].header("webhook-id"), sent[1].header("webhook-id"));

    app.halogen::<Member>()
        .show::<DeliveryResource<Member>>(failed.id)
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_see("Thanks")
        .assert_halogen()
        .equals("record.payload.type", "post.published");
    app.get(format!("/admin/webhook-deliveries?search={}", failed.id))
        .acting_as(&BAO)
        .await
        .assert_halogen()
        .equals("records.total", 1);
    app.get("/admin/webhook-deliveries")
        .acting_as(&EVE)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test(app = create)]
async fn halogen_prune_deletes_the_deliveries_of_a_month_ago(app: Application) -> laravel::Result<()> {
    let _http = answers(200);
    endpoint(None, &["post.published"]).await?;
    published(None).dispatch().await?;
    app.command("halogen:prune").await.assert_successful();
    assert_eq!(deliveries().await?.len(), 1);
    app.travel(31.days());
    app.command("halogen:prune").await.assert_successful();
    assert!(deliveries().await?.is_empty());
    assert_eq!(DeliveryAttempt::query().count().await?, 0);
    Ok(())
}

#[laravel::test(app = create_with_tenants)]
async fn a_tenants_event_reaches_its_own_webhooks_alone(app: Application) -> laravel::Result<()> {
    let http = answers(200);
    let first = create!(Publication {
        slug: "first",
        name: "First"
    })
    .await?;
    create!(Publication {
        slug: "second",
        name: "Second"
    })
    .await?;
    let own = endpoint(Some(&format!("Publication:{}", first.id)), &["post.published"]).await?;
    let other = endpoint(Some("Publication:999"), &["post.published"]).await?;
    published(Some(first.id)).dispatch().await?;
    http.assert_sent_count(1);
    assert_eq!(deliveries().await?[0].endpoint_id, own.id);

    // An event that names no tenant reaches nobody.
    published(None).dispatch().await?;
    http.assert_sent_count(1);

    app.get("/admin/first/webhooks")
        .acting_as(&ADA)
        .await
        .assert_halogen()
        .equals("records.total", 1);
    app.get(format!("/admin/first/webhooks/{}", other.id))
        .acting_as(&ADA)
        .await
        .assert_not_found();
    app.get("/admin/second/webhook-deliveries")
        .acting_as(&ADA)
        .await
        .assert_halogen()
        .equals("records.total", 0);
    Ok(())
}

async fn receive(name: &str, payload: Value, exception: Option<Value>) -> laravel::Result<i64> {
    db::table("webhook_calls")
        .insert_get_id(
            values! {
                name: name,
                url: "https://app.example/webhooks/mailer",
                headers: Json(json!({ "x-mailer": ["a", "b"] })),
                payload: Json(payload),
                exception: exception.map(Json),
                created_at: "2027-01-01 08:30:00.000000",
                updated_at: "2027-01-01 08:30:00.000000",
            },
            "id",
        )
        .await
}

#[laravel::test(app = create)]
async fn the_received_calls_are_found_by_what_they_carry(app: Application) -> laravel::Result<()> {
    let bounce = receive(
        "mailer",
        json!({ "type": "bounce", "email": "reader@example.com", "message": { "id": "m-7" } }),
        None,
    )
    .await?;
    receive("mailer", json!({ "type": "open", "email": "other@example.com" }), None).await?;
    receive(
        "shop",
        json!({ "email": "reader@example.com" }),
        Some(json!({ "message": "The queue is down." })),
    )
    .await?;

    for search in ["reader@example", "m-7"] {
        app.get(format!("/admin/received-webhooks?search={search}"))
            .acting_as(&BAO)
            .await
            .assert_halogen()
            .equals("records.total", 1)
            .equals("records.data.0.event", "bounce")
            .equals("records.data.0.sender", "Mailer");
    }
    app.get("/admin/received-webhooks?filter[status]=failed")
        .acting_as(&BAO)
        .await
        .assert_halogen()
        .equals("records.total", 1)
        .equals("records.data.0.sender", "shop");
    app.halogen::<Member>()
        .show::<ReceivedCallResource<Member>>(bounce)
        .acting_as(&BAO)
        .await
        .assert_ok()
        .assert_halogen()
        .equals("record.payload.message.id", "m-7")
        .equals("record.headers.x-mailer", "a, b");
    Ok(())
}

#[laravel::test(app = create)]
async fn a_received_call_is_processed_again_by_its_senders_job(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let bounce = receive(
        "mailer",
        json!({ "type": "bounce" }),
        Some(json!({ "message": "The queue is down." })),
    )
    .await?;
    let unknown = receive("shop", json!({}), None).await?;
    let again = |id: i64| {
        app.halogen::<Member>()
            .call_action::<ReceivedCallResource<Member>, ProcessAgain<Member>>(id, ())
    };
    again(bounce).acting_as(&BAO).await.assert_forbidden();
    again(bounce).acting_as(&ADA).await.assert_redirect();
    queue.assert_pushed_where::<ProcessMailerCall>(|job| job.call == bounce);
    let call = WebhookCall::find(bounce).await?.expect("the call");
    assert_eq!(call.exception, None);

    again(unknown).acting_as(&ADA).await;
    queue.assert_pushed_times::<ProcessMailerCall>(1);
    Ok(())
}
