# Halogen Webhooks for Laravel Go

Send webhooks from your [Halogen](https://halogenhq.dev) panel, and see the webhooks that your application receives.

## Install

You need Halogen at the same version.

```shell
go get github.com/halogenhq/halogen-webhooks/go
```

Say who may see the webhooks, and who may change them:

```go
func (u User) CanViewWebhooks() bool   { return u.IsStaff() }
func (u User) CanManageWebhooks() bool { return u.IsAdmin() }
```

Whoever sees the webhooks reads what was sent and received, which may be a customer's data.

Give these three methods to each event that a webhook may receive. It is an event of your application:

```go
type PostPublished struct{ ID int64 }

func (PostPublished) WebhookName() string  { return "post.published" }
func (PostPublished) WebhookLabel() string { return "A post is published" }

func (e PostPublished) WebhookPayload(ctx context.Context) (any, error) {
	post, err := model.Find[models.Post](ctx, e.ID)
	if err != nil {
		return nil, err
	}

	return map[string]any{"id": post.ID, "title": post.Title}, nil
}
```

Add the plugin to the panel with those events, in `admin/panel.go`:

```go
import webhooks "github.com/halogenhq/halogen-webhooks/go"

halogen.NewPanel("admin", viewPanel).
	Plugins(webhooks.New[models.User]().Event[events.PostPublished]())
```

Run `laravel migrate`, which creates the plugin's three tables. Run a queue worker and the [scheduler](https://halogenhq.dev/go/docs/0.x/production/queues-and-files#running-the-scheduler), whose `halogen:prune` deletes the old deliveries.

Dispatch the event where the post is published, as any other:

```go
err := event.Dispatch(ctx, events.PostPublished{ID: post.ID})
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

Spatie's [webhook client](https://spatie.be/docs/laravel-webhook-client-go/v1/introduction) checks this signature in another Laravel application.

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
| `Event[E]()` | Offers the event `E` to the webhooks |
| `Sender(sender)` | Shows the calls that you receive from this sender |
| `PrivateHosts("erp.internal")` | Allows these private hosts, over `http` too |
| `Tries(3)` | Tries a delivery 3 times |
| `DisableAfter(20)` | Turns a webhook off after 20 failures in a row |
| `WithoutDisabling()` | Keeps a webhook on however often it fails |
| `Retention(90 * 24 * time.Hour)` | Keeps the deliveries for 90 days instead of 30 |
| `AcrossTenants()` | Shows the received calls in a panel with tenants |
| `NavigationGroup("Integrations")` | Puts the pages in this sidebar group instead of Webhooks |
| `Cluster(cluster)` | Puts them in your cluster |

The plugin installs Spatie's [webhook server](https://spatie.be/docs/laravel-webhook-server-go/v1/introduction), which sends the calls. Its options set the queue, the connection, the timeout, the headers and the signer. The plugin sets the tries, the waits between them and the transport itself.

If your application lists that package itself, pass it `webhooks.Configure` last. It keeps the calls off private addresses:

```go
webhookserver.New(configure, webhooks.Configure)
```

## Tenants

In a panel with tenants, each tenant has webhooks of its own. Say which tenant an event belongs to, by its model's name and key:

```go
func (e PostPublished) WebhookTenant() string {
	return fmt.Sprintf("Publication:%d", e.PublicationID)
}
```

## Received calls

Spatie's webhook client receives and stores the calls, as [its documentation](https://spatie.be/docs/laravel-webhook-client-go/v1/introduction) shows. Give the processor of your route to the plugin too:

```go
var Processor = webhookclient.NewProcessor(
	webhookclient.NewWebhookConfig("mailer", ""),
	webhookclient.DatabaseWebhookCallModel{},
	webhookclient.NewQueuedJob(func(call webhookclient.WebhookCall) jobs.ProcessMailerCall {
		return jobs.ProcessMailerCall{CallID: call.ID}
	}),
)

webhooks.New[models.User]().Sender(webhooks.NewSender(mailer.Processor).
	Label("Mailer").
	EventAt("type").
	SearchableAt("email", "message.id"))
```

| Setter | What it does |
|---|---|
| `Label("Mailer")` | Names the sender in the panel |
| `EventAt("type")` | Where the JSON holds the event's name |
| `SearchableAt("email")` | The places of the JSON that the list searches |

- A call shows as failed when its job couldn't be queued, or when your job saves an error with `SaveException`.
- **Process again** queues the sender's job once more, even for a call that it has handled, so write the job to run twice safely.
- Spatie's `webhook-client:prune` deletes the old calls.
- The table names no tenant. In a panel with tenants, call `AcrossTenants()` if whoever sees the calls may see every tenant's.

## Tests

`AssertWebhookSent` asserts that your code dispatched an event, over the queue's fake:

```go
import "github.com/halogenhq/halogen-webhooks/go/webhookstest"

queue := queuetest.New(client)
client.ActingAs(editor).Post("/posts/7/publish", nil)
webhookstest.AssertWebhookSent[events.PostPublished](queue)
```

## Roles

If you give abilities to roles, with [Halogen Permissions](https://halogenhq.dev/plugins/permissions) or `Panel.AuthorizeFunc`, these are the plugin's:

| Ability | Allows | Without roles |
|---|---|---|
| `WebhookPolicy::view_any`, `WebhookPolicy::view` | Opening the webhooks | `CanViewWebhooks` |
| `WebhookPolicy::create`, `WebhookPolicy::update`, `WebhookPolicy::delete` | Adding, changing and deleting them | `CanManageWebhooks` |
| `SendPing::authorize` | Sending a test | `CanManageWebhooks` |
| `ShowSecret::authorize`, `ChangeSecret::authorize` | Reading and changing a secret | `CanManageWebhooks` |
| `WebhookCallPolicy::view_any`, `WebhookCallPolicy::view` | Opening the deliveries and the received calls | `CanViewWebhooks` |
| `SendAgain::authorize`, `SendSelectedAgain::authorize` | Sending a delivery again | `CanManageWebhooks` |
| `ProcessAgain::authorize`, `ProcessSelectedAgain::authorize` | Processing a received call again | `CanManageWebhooks` |

Nobody writes a delivery or a received call, whatever a role grants.

If your panel has an [activity log](https://halogenhq.dev/go/docs/0.x/resources/activity-log), it records who did each of these, without the secret.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/go/docs/0.x/localization):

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

[MIT](../LICENSE)
