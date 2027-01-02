# Halogen Webhooks for Laravel Rust

Send webhooks from your [Halogen](https://halogenhq.dev) panel, and see the webhooks that your application receives.

## Install

You need Halogen at the same version.

```shell
cargo add halogen-webhooks
```

Say who may see the webhooks, and who may change them:

```rust
impl halogen_webhooks::WebhooksUser for User {
    fn can_view_webhooks(&self) -> bool {
        self.is_staff()
    }

    fn can_manage_webhooks(&self) -> bool {
        self.is_admin()
    }
}
```

Whoever sees the webhooks reads what was sent and received, which may be a customer's data.

Implement `WebhookEvent` for each event that a webhook may receive. It is an event of your application:

```rust
use halogen::i18n::Label;
use halogen_webhooks::WebhookEvent;
use laravel::event::Event;
use serde_json::{Value, json};

#[derive(Debug, Clone, Event)]
pub struct PostPublished {
    pub id: i64,
}

impl WebhookEvent for PostPublished {
    const NAME: &'static str = "post.published";

    fn label() -> Label {
        "A post is published".into()
    }

    async fn payload(&self) -> laravel::Result<Value> {
        let post = Post::find_or_fail(self.id).await?;
        Ok(json!({ "id": post.id, "title": post.title }))
    }
}
```

Add the plugin to the panel with those events, in `src/admin/mod.rs`:

```rust
use halogen_webhooks::Webhooks;

Panel::new(AdminPolicy::view_panel).plugin_with(Webhooks::default().event::<PostPublished>())
```

Run `laravel migrate`, which creates the plugin's three tables. Run a queue worker and the [scheduler](https://halogenhq.dev/rust/docs/0.x/production/queues-and-files#running-the-scheduler), whose `halogen:prune` deletes the old deliveries.

Dispatch the event where the post is published, as any other:

```rust
PostPublished { id: post.id }.dispatch().await?;
```

The plugin sends it once the transaction around it commits.

## The pages

| Page | What you see and do |
|---|---|
| Webhooks | Each address, its events and whether it is on. Add one, send a test, show or change its secret, and read its deliveries |
| Deliveries | What was sent, newest first. Filter by webhook, event, status and time, or search by delivery ID. Open one to read its body and every try |
| Received calls | The calls that your application stored. Search what they carry, open one, and process it again. [Turn it on](#received-calls) first |

The sidebar shows how many webhooks went off after failures.

## What a webhook receives

A `POST` with this body:

```json
{ "type": "post.published", "timestamp": "2027-01-01T08:30:00Z", "data": { "id": 7, "title": "Hello" } }
```

| Header | What it holds |
|---|---|
| `Webhook-Id` | The delivery's ID. It stays the same when the delivery is tried or sent again, so a receiver can skip one that it has seen |
| `Signature` | The HMAC-SHA256 of the body, in hexadecimal, with the webhook's secret as the key |

Spatie's [webhook client](https://spatie.be/docs/laravel-webhook-client-rust/v1/introduction) checks this signature in another Laravel application.

- Any `2xx` answer is a success. A redirect is a failure.
- A failed delivery is tried 5 times, after 10 seconds, 100 seconds, 17 minutes and 3 hours.
- Each try uses the webhook's address and secret at that time. A delivery that still waits when the webhook goes off ends as failed.
- A webhook goes off when 10 deliveries in a row have failed over at least a day. Its events aren't kept while it is off.
- **Send test** sends the event `ping` once, and works while the webhook is off.
- The address must use `https` and be a public one.
- The plugin keeps the first 16 KB of each answer.

Listen to `WebhookDisabled` to tell somebody that a webhook went off.

## Options

| Setter | What it does |
|---|---|
| `event::<E>()` | Offers the event `E` to the webhooks |
| `sender(sender)` | Shows the calls that you receive from this sender |
| `private_hosts(["erp.internal"])` | Allows these private hosts, over `http` too |
| `tries(3)` | Tries a delivery 3 times |
| `disable_after(20)` | Turns a webhook off after 20 failures in a row |
| `without_disabling()` | Keeps a webhook on however often it fails |
| `retention(90.days())` | Keeps the deliveries for 90 days instead of 30 |
| `across_tenants()` | Shows the received calls in a panel with tenants |
| `navigation_group("Integrations")` | Puts the pages in this sidebar group instead of Webhooks |
| `cluster::<C>()` | Puts them in your cluster |

Spatie's [webhook server](https://spatie.be/docs/laravel-webhook-server-rust/v1/introduction) signs and queues the calls. Its `Config` sets the queue, the connection, the timeout, the headers and the signer. The plugin sets the tries, the waits between them and the transport itself.

## Tenants

In a panel with tenants, each tenant has webhooks of its own. Say which tenant an event belongs to, by its model's name and key:

```rust
impl WebhookEvent for PostPublished {
    // ...
    fn tenant(&self) -> Option<String> {
        Some(format!("Publication:{}", self.publication_id))
    }
}
```

## Received calls

Spatie's webhook client receives and stores the calls, as [its documentation](https://spatie.be/docs/laravel-webhook-client-rust/v1/introduction) shows. Put the processor in a function, call it from your route, and give the same function to the plugin:

```rust
use halogen_webhooks::spatie_laravel_webhook_client::{
    DatabaseWebhookCallModel, ProcessWebhookJob, QueuedJob, WebhookCall, WebhookConfig, WebhookProcessor,
};
use halogen_webhooks::{Sender, Webhooks};

pub fn processor() -> WebhookProcessor<DatabaseWebhookCallModel, impl ProcessWebhookJob<WebhookCall>> {
    WebhookProcessor::new(
        WebhookConfig::new("mailer", secret()),
        DatabaseWebhookCallModel,
        QueuedJob::new(|call: WebhookCall| ProcessMailerCall { call_id: call.id }),
    )
}

Webhooks::default().sender(
    Sender::new("mailer", processor)
        .label("Mailer")
        .event_at("type")
        .searchable_at(["email", "message.id"]),
)
```

| Setter | What it does |
|---|---|
| `label("Mailer")` | Names the sender in the panel |
| `event_at("type")` | Where the JSON holds the event's name |
| `searchable_at(["email"])` | The places of the JSON that the list searches |

- A call shows as failed when its job couldn't be queued, or when your job saves an error with `save_exception`.
- **Process again** queues the sender's job once more, even for a call that it has handled, so write the job to run twice safely.
- Spatie's `webhook-client:prune` deletes the old calls.
- The table names no tenant. In a panel with tenants, call `across_tenants()` if whoever sees the calls may see every tenant's.

## Tests

`assert_webhook_sent` asserts that your code dispatched an event, over the queue's fake:

```rust
let queue = laravel::queue::fake();
publish(&post).await?;
halogen_webhooks::assert_webhook_sent::<PostPublished>(&queue);
```

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel::authorize_with`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `WebhookPolicy::view_any`, `WebhookPolicy::view` | Opening the webhooks | `can_view_webhooks` |
| `WebhookPolicy::create`, `WebhookPolicy::update`, `WebhookPolicy::delete` | Adding, changing and deleting them | `can_manage_webhooks` |
| `SendPing::authorize` | Sending a test | `can_manage_webhooks` |
| `ShowSecret::authorize`, `ChangeSecret::authorize` | Reading and changing a secret | `can_manage_webhooks` |
| `WebhookCallPolicy::view_any`, `WebhookCallPolicy::view` | Opening the deliveries and the received calls | `can_view_webhooks` |
| `SendAgain::authorize`, `SendSelectedAgain::authorize` | Sending a delivery again | `can_manage_webhooks` |
| `ProcessAgain::authorize`, `ProcessSelectedAgain::authorize` | Processing a received call again | `can_manage_webhooks` |

Nobody writes a delivery or a received call, whatever a role grants.

If your panel has an [activity log](https://halogenhq.dev/rust/docs/0.x/resources/activity-log), it records who did each of these, without the secret.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/rust/docs/0.x/localization):

```json
{
    "Deliveries": "Entregas"
}
```

[`lang/vi.json`](lang/vi.json) lists every text. A text without a translation shows in English.

## Limits

- A webhook has one secret. Until the receiver has the changed one, it refuses what you send.
- Your code sends the events. A record saved in the panel sends none by itself.
- On the `sync` queue connection, a delivery is tried once.
- When two panels have the plugin, deliveries use the tries, the private hosts and the failure limit of the first.
- The assistant and the MCP server can't read the deliveries or the received calls.

## Help

Ask in [Discussions](https://github.com/halogenhq/halogen/discussions) or report a bug in [Issues](https://github.com/halogenhq/halogen/issues). Report a vulnerability [privately](https://github.com/halogenhq/halogen/security/advisories/new).

## License

[MIT](LICENSE). The job that calls an address repeats the retry of Spatie's webhook server, whose license is in [`LICENSE-spatie-laravel-webhook-server`](LICENSE-spatie-laravel-webhook-server).
