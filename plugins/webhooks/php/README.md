# Halogen Webhooks for Laravel PHP

Send webhooks from your [Halogen](https://halogenhq.dev) panel, and see the webhooks that your application receives.

## Install

You need Halogen at the same version.

```shell
composer require halogen/webhooks
php artisan migrate
```

The migration creates the plugin's three tables. Say who may see the webhooks and who may change them, in a service provider:

```php
use Illuminate\Support\Facades\Gate;

public function boot(): void
{
    Gate::define('viewWebhooks', fn (User $user): bool => $user->isStaff());
    Gate::define('manageWebhooks', fn (User $user): bool => $user->isAdmin());
}
```

Nobody sees the pages until you define them. Whoever sees the webhooks reads what was sent and received, which may be a customer's data.

Implement `SendsWebhook` on each event that a webhook may receive. It is an event of your application:

```php
use Halogen\Webhooks\SendsWebhook;
use Illuminate\Foundation\Events\Dispatchable;

final readonly class PostPublished implements SendsWebhook
{
    use Dispatchable;

    public function __construct(private Post $post) {}

    public static function webhookName(): string
    {
        return 'post.published';
    }

    public static function webhookLabel(): string
    {
        return __('A post is published');
    }

    public function webhookPayload(): array
    {
        return ['id' => $this->post->id, 'title' => $this->post->title];
    }
}
```

Add the plugin to the panel with those events, in its provider:

```php
use Halogen\Webhooks\Webhooks;

return Panel::make('admin')
    ->plugins([Webhooks::make()->events([PostPublished::class])]);
```

Run a queue worker and the [scheduler](https://halogenhq.dev/php/docs/0.x/production/queues-and-files#running-the-scheduler), whose `halogen:prune` deletes the old deliveries.

Dispatch the event where the post is published, as any other:

```php
PostPublished::dispatch($post);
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

Spatie's [webhook client](https://github.com/spatie/laravel-webhook-client) checks this signature in another Laravel application.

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
| `events([PostPublished::class])` | Offers these events to the webhooks |
| `senders([$sender])` | Shows the calls that you receive from these senders |
| `privateHosts(['erp.internal'])` | Allows these private hosts, over `http` too |
| `tries(3)` | Tries a delivery 3 times |
| `disableAfter(20)` | Turns a webhook off after 20 failures in a row |
| `withoutDisabling()` | Keeps a webhook on however often it fails |
| `retention(90)` | Keeps the deliveries for 90 days instead of 30 |
| `acrossTenants()` | Shows the received calls in a panel with tenants |
| `navigationGroup('Integrations')` | Puts the pages in this sidebar group instead of Webhooks |
| `cluster(Integrations::class)` | Puts them in your cluster |

Spatie's [webhook server](https://spatie.be/docs/laravel-webhook-server/v4/introduction) sends the calls. Its `config/webhook-server.php` sets the queue, the timeout and the names of the headers.

## Tenants

In a panel with tenants, each tenant has webhooks of its own. Implement `SendsTenantWebhook` in place of `SendsWebhook`, and say which tenant an event belongs to:

```php
public function webhookTenant(): Publication
{
    return $this->post->publication;
}
```

## Received calls

Spatie's webhook client receives and stores the calls, as [its README](https://github.com/spatie/laravel-webhook-client) shows. Name each sender as `config/webhook-client.php` does:

```php
use Halogen\Webhooks\Sender;

Webhooks::make()->senders([
    Sender::make('mailer')
        ->label('Mailer')
        ->eventAt('type')
        ->searchableAt(['email', 'message.id']),
])
```

| Setter | What it does |
|---|---|
| `label('Mailer')` | Names the sender in the panel |
| `eventAt('type')` | Where the JSON holds the event's name |
| `searchableAt(['email'])` | The places of the JSON that the list searches |

- A call shows as failed when its job couldn't be queued, or when your job saves an error with `saveException()`.
- **Process again** queues the sender's job once more, even for a call that it has handled, so write the job to run twice safely.
- Schedule `model:prune` with Spatie's `WebhookCall` model, which deletes the old calls.
- The table names no tenant. In a panel with tenants, call `acrossTenants()` if whoever sees the calls may see every tenant's.

## Tests

`assertWebhookSent()` asserts that your code dispatched an event, over the queue's fake. Add the trait `AssertsWebhooks` to your test case:

```php
Queue::fake();

$this->actingAs($editor)->post("/posts/{$post->id}/publish");

$this->assertWebhookSent(PostPublished::class);
```

## Roles

If you give abilities to roles with [Halogen Permissions](https://halogenhq.dev/plugins/permissions), these are the plugin's. The gate still has to allow the user too.

| Ability | Allows | Your gate's ability |
|---|---|---|
| `WebhookPolicy::view_any`, `WebhookPolicy::view` | Opening the webhooks | `viewWebhooks` |
| `WebhookPolicy::create`, `WebhookPolicy::update`, `WebhookPolicy::delete` | Adding, changing and deleting them | `manageWebhooks` |
| `WebhookPolicy::send_test` | Sending a test | `manageWebhooks` |
| `WebhookPolicy::show_secret`, `WebhookPolicy::change_secret` | Reading and changing a secret | `manageWebhooks` |
| `WebhookCallPolicy::view_any`, `WebhookCallPolicy::view` | Opening the deliveries and the received calls | `viewWebhooks` |
| `WebhookCallPolicy::send_again` | Sending a delivery again | `manageWebhooks` |
| `WebhookCallPolicy::process_again` | Processing a received call again | `manageWebhooks` |

If your panel has an [activity log](https://halogenhq.dev/php/docs/0.x/resources/activity-log), it records who did each of these, without the secret.

## Languages

The plugin speaks English and Vietnamese. To add a language or change a wording, put the English text and yours in your application's [language files](https://laravel.com/docs/localization#using-translation-strings-as-keys):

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
