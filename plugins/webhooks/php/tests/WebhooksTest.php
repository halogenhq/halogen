<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Action\ActionChange;
use Halogen\Events\ActionRan;
use Halogen\Network\Dns;
use Halogen\Panel;
use Halogen\React\React;
use Halogen\Schema\Status;
use Halogen\Testing\ResourceTester;
use Halogen\Webhooks\CallWebhook;
use Halogen\Webhooks\ChangeSecret;
use Halogen\Webhooks\Delivery;
use Halogen\Webhooks\DeliveryAttempt;
use Halogen\Webhooks\DeliveryResource;
use Halogen\Webhooks\DeliveryStatus;
use Halogen\Webhooks\Endpoint;
use Halogen\Webhooks\EndpointResource;
use Halogen\Webhooks\EndpointStatus;
use Halogen\Webhooks\ProcessAgain;
use Halogen\Webhooks\ReceivedCallResource;
use Halogen\Webhooks\SendAgain;
use Halogen\Webhooks\Sender;
use Halogen\Webhooks\SendPing;
use Halogen\Webhooks\SendSelectedAgain;
use Halogen\Webhooks\ShowSecret;
use Halogen\Webhooks\WebhookDisabled;
use Halogen\Webhooks\Webhooks;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Queue;
use LogicException;
use Spatie\WebhookClient\Models\WebhookCall;

final class WebhooksTest extends TestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        $this->actingAs(Member::who(sees: true, manages: true));
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('webhooks');
        $this->assertPanelBoots();
    }

    public function test_a_setting_that_is_wrong_is_refused(): void
    {
        $this->assertRefused('[post.published] is taken', fn () => Webhooks::make()->events([PostPublished::class, PostPublished::class]));
        $this->assertRefused('Two senders are named [mailer]', fn () => Webhooks::make()->senders([Sender::make('mailer'), Sender::make('mailer')]));
        $this->assertRefused('names no sender [shop]', fn () => $this->boot(Webhooks::make()->senders([Sender::make('shop')])));
        config(['webhook-client.configs.0.webhook_model' => get_class(new class extends WebhookCall
        {
            protected $table = 'mailer_calls';
        })]);
        $this->assertRefused('a table of its own', fn () => $this->boot(Webhooks::make()->senders([Sender::make('mailer')])));
        config(['webhook-client.configs.0.webhook_model' => WebhookCall::class]);
        $this->assertRefused('Call acrossTenants()', fn () => $this->boot(Webhooks::make()->senders([Sender::make('mailer')]), hasTenants: true));
    }

    public function test_an_event_goes_to_the_webhooks_that_ask_for_it(): void
    {
        Http::fake(['partner.example/*' => Http::response("Thanks\0 a lot")]);
        $asked = $this->webhook();
        $this->webhook(['post.withdrawn']);

        PostPublished::dispatch(7, 'Hello');

        $delivery = Delivery::query()->sole();
        $this->assertSame([$asked->id, DeliveryStatus::Delivered, 1], [$delivery->endpoint_id, $delivery->status, $delivery->attempts]);
        Http::assertSentCount(1);
        Http::assertSent(fn (Request $request): bool => $request->url() === self::PARTNER
            && $request->hasHeader('Webhook-Id', $delivery->id)
            && $request->hasHeader('Signature', hash_hmac('sha256', $request->body(), self::SECRET))
            && $request->body() === $delivery->getRawOriginal('payload')
            && $request['type'] === 'post.published'
            && $request['data'] === ['title' => 'Hello', 'id' => 7]);
        $this->assertSame('Thanks a lot', DeliveryAttempt::query()->sole()->response_body);
    }

    public function test_an_event_of_a_rolled_back_transaction_is_never_sent(): void
    {
        Http::fake();
        $this->webhook();

        DB::beginTransaction();
        PostPublished::dispatch(7, 'Hello');
        DB::rollBack();

        Http::assertNothingSent();
        $this->assertDatabaseEmpty('halogen_webhook_deliveries');
    }

    public function test_a_test_of_the_application_asserts_what_it_sends(): void
    {
        Queue::fake();

        PostPublished::dispatch(7, 'Hello');

        $this->assertWebhookSent(PostPublished::class);
    }

    public function test_a_webhook_that_is_off_receives_nothing(): void
    {
        Http::fake();
        $this->webhook(isActive: false);

        PostPublished::dispatch(7, 'Hello');

        Http::assertNothingSent();
        $this->assertDatabaseEmpty('halogen_webhook_deliveries');
    }

    public function test_a_failed_try_waits_longer_each_time_and_the_last_one_ends_it(): void
    {
        config(['queue.default' => 'database']);
        $this->travelTo('2027-01-01 08:00:00');
        Http::fake(['*' => Http::response('Down', 500)]);
        $this->webhook();
        PostPublished::dispatch(7, 'Hello');
        $this->work();

        foreach ([10, 100, 1_000, 10_000] as $wait) {
            $this->work();
            $this->assertSame(now()->addSeconds($wait)->getTimestamp(), (int) DB::table('jobs')->value('available_at'));
            $this->assertSame(DeliveryStatus::Pending, Delivery::query()->sole()->status);
            $this->travel($wait)->seconds();
        }
        $this->work();

        $delivery = Delivery::query()->sole();
        $this->assertSame([DeliveryStatus::Failed, 5, 500], [$delivery->status, $delivery->attempts, $delivery->response_status]);
        $this->assertSame(['HTTP 500', 'Down'], [$delivery->tries()->firstOrFail()->error, $delivery->tries()->firstOrFail()->response_body]);
        $this->assertDatabaseEmpty('jobs');
    }

    public function test_a_call_of_a_deleted_webhook_stops(): void
    {
        config(['queue.default' => 'database']);
        Http::fake();
        $webhook = $this->webhook();
        PostPublished::dispatch(7, 'Hello');
        $this->work();
        $webhook->delete();
        $this->work();

        Http::assertNothingSent();
        $this->assertDatabaseEmpty('jobs');
    }

    public function test_a_waiting_try_takes_the_webhook_as_it_is_and_stops_when_it_goes_off(): void
    {
        config(['queue.default' => 'database']);
        Http::fake(['*' => Http::response('', 500)]);
        $webhook = $this->webhook();
        PostPublished::dispatch(7, 'Hello');
        $this->work();
        $this->work();

        $webhook->update(['url' => 'https://partner.example/moved', 'secret' => 'another-secret']);
        $this->workAgain();
        [$first, $second] = Http::recorded()->map(fn (array $call): Request => $call[0])->all();
        $this->assertSame('https://partner.example/moved', $second->url());
        $this->assertSame([$first->body(), $first->header('Webhook-Id')], [$second->body(), $second->header('Webhook-Id')]);
        $this->assertTrue($second->hasHeader('Signature', hash_hmac('sha256', $second->body(), 'another-secret')));

        $webhook->update(['is_active' => false]);
        $this->workAgain();
        Http::assertSentCount(2);
        $this->assertDatabaseEmpty('jobs');
        $delivery = Delivery::query()->sole();
        $this->assertSame([DeliveryStatus::Failed, 2], [$delivery->status, $delivery->attempts]);
        $this->assertNotNull($delivery->finished_at);
    }

    public function test_the_sync_queue_ends_a_delivery_with_its_one_try(): void
    {
        Http::fake(['*' => Http::response('', 500)]);
        $webhook = $this->webhook();

        PostPublished::dispatch(7, 'Hello');

        Http::assertSentCount(1);
        $this->assertSame([DeliveryStatus::Failed, 1], [Delivery::query()->sole()->status, $webhook->refresh()->failures]);
    }

    public function test_a_call_that_the_queue_gives_up_on_ends_its_delivery(): void
    {
        $delivery = $this->webhook()->deliver('post.published', '{}');
        $job = new CallWebhook;
        $job->uuid = $delivery->id;

        $job->failed(new LogicException('The worker stopped.'));

        $this->assertSame(DeliveryStatus::Failed, $delivery->refresh()->status);
        $this->assertNotNull($delivery->finished_at);
    }

    public function test_a_delivery_that_isnt_queued_keeps_its_outcome(): void
    {
        config(['webhook-server.connection' => 'gone']);
        $webhook = $this->webhook();
        $again = $webhook->deliver('post.published', '{}');
        $again->update(['status' => DeliveryStatus::Delivered, 'finished_at' => now()]);

        $this->deliveries()->callAction(SendAgain::class, $again)->assertNotified(Status::Danger, "It wasn't queued. The log has the error.");
        $this->assertSame(DeliveryStatus::Delivered, $again->refresh()->status);
        $this->assertNotNull($again->finished_at);
        $this->webhooks()->callAction(SendPing::class, $webhook)->assertNotified(Status::Danger, "The test wasn't queued. The log has the error.");

        $test = Delivery::query()->where('event', 'ping')->sole();
        $this->assertSame([DeliveryStatus::Failed, 0], [$test->status, $test->attempts]);
    }

    public function test_a_private_address_is_never_called(): void
    {
        Http::fake();
        app()->instance(Dns::class, new class extends Dns
        {
            public function addresses(string $host): array
            {
                return ['10.0.0.8'];
            }
        });
        $this->webhook(url: 'https://127.0.0.1/hooks');
        $this->webhook(url: 'https://intranet.example/hooks');

        PostPublished::dispatch(7, 'Hello');

        Http::assertNothingSent();
        $errors = DeliveryAttempt::query()->orderBy('id')->pluck('error')->all();
        $this->assertCount(2, $errors);
        foreach ($errors as $error) {
            $this->assertStringContainsString("isn't", (string) $error);
        }
    }

    public function test_a_redirect_is_a_failure_and_the_start_of_an_answer_is_kept(): void
    {
        Http::fake(['*' => Http::response(str_repeat('a', 20 * 1024), 302, ['Location' => 'https://elsewhere.example'])]);
        $this->webhook();

        PostPublished::dispatch(7, 'Hello');

        Http::assertSentCount(1);
        $attempt = DeliveryAttempt::query()->sole();
        $this->assertSame([302, 'HTTP 302', 16 * 1024], [$attempt->response_status, $attempt->error, strlen((string) $attempt->response_body)]);
    }

    public function test_a_webhook_goes_off_once_its_failures_span_a_day(): void
    {
        config(['queue.default' => 'database']);
        Event::fake([WebhookDisabled::class]);
        Http::fake(['*' => Http::response('', 500)]);
        $webhook = $this->webhook();

        $this->fail3Times();
        $this->assertSame([EndpointStatus::On, 3], [$webhook->refresh()->status(), $webhook->failures]);

        $this->travel(25)->hours();
        PostPublished::dispatch(7, 'Hello');
        $this->workToTheEnd();
        $this->assertSame(EndpointStatus::Failing, $webhook->refresh()->status());
        Event::assertDispatched(WebhookDisabled::class, fn (WebhookDisabled $event): bool => $event->id === $webhook->id && $event->failures === 4);
        $this->assertSame(['/admin/webhooks' => ['label' => '1', 'color' => 'danger']], $this->badges());

        $this->webhooks()->update($webhook, ['name' => 'Partner', 'url' => self::PARTNER, 'event_names' => ['post.published'], 'is_active' => true])->assertRedirect();
        $this->assertSame([EndpointStatus::On, 0, null], [$webhook->refresh()->status(), $webhook->failures, $webhook->disabled_at]);
    }

    public function test_a_delivery_that_arrives_ends_the_count_of_failures(): void
    {
        Http::fake();
        $webhook = $this->webhook();
        $webhook->update(['failures' => 1, 'failing_since' => now()]);

        PostPublished::dispatch(7, 'Hello');

        $this->assertSame([0, null], [$webhook->refresh()->failures, $webhook->failing_since]);
    }

    public function test_a_user_adds_a_webhook_whose_secret_the_plugin_makes(): void
    {
        $fields = ['name' => 'Partner', 'url' => self::PARTNER, 'event_names' => ['post.published'], 'is_active' => true];
        foreach (['http://shop.example', 'https://10.0.0.8', 'https://ada:pw@shop.example'] as $refused) {
            $this->webhooks()->store([...$fields, 'url' => $refused])->assertInvalid(['url']);
        }

        $this->webhooks()->store($fields)->assertRedirect();

        $webhook = Endpoint::query()->sole();
        $this->assertSame([['post.published'], 40, null], [$webhook->events, strlen($webhook->secret), $webhook->tenant]);
        $this->actingAs(Member::who(sees: true, manages: false));
        $this->webhooks()->store($fields)->assertNotified(Status::Danger);
        $this->assertDatabaseCount('halogen_webhook_endpoints', 1);
    }

    public function test_the_secret_shows_to_who_confirms_their_password_alone(): void
    {
        $webhook = $this->webhook();
        $this->assertStringNotContainsString(self::SECRET, (string) json_encode($this->webhooks()->show($webhook)->props));
        $this->webhooks()->callAction(ShowSecret::class, $webhook)->assertNotNotified();

        $user = Member::who(sees: true, manages: true);
        $this->actingAs($user)->withPasswordConfirmed($user);
        $this->webhooks()->callAction(ShowSecret::class, $webhook)->assertInertiaFlash('toasts.0.body', self::SECRET);
        Event::fake([ActionRan::class]);
        $this->webhooks()->callAction(ChangeSecret::class, $webhook)->assertNotified(Status::Info);
        Event::assertDispatched(ActionRan::class, fn (ActionRan $ran): bool => array_map(fn (ActionChange $change): array => [$change->name, $change->isSecret], $ran->actionChanges) === [['secret', true]]);
        $this->assertNotSame(self::SECRET, $webhook->refresh()->secret);

        $viewer = Member::who(sees: true, manages: false);
        $this->actingAs($viewer)->withPasswordConfirmed($viewer);
        $this->webhooks()->callAction(ShowSecret::class, $webhook)->assertForbidden();
    }

    public function test_a_test_shows_its_answer_and_counts_no_failure(): void
    {
        Http::fake(['*' => Http::response('', 404)]);
        $webhook = $this->webhook(isActive: false);

        $this->webhooks()->callAction(SendPing::class, $webhook)->assertNotified(Status::Success, 'The test is on its way. Its answer shows below.');

        $delivery = Delivery::query()->sole();
        $this->assertSame(['ping', 404, 0], [$delivery->event, $delivery->response_status, $webhook->refresh()->failures]);
        $this->panel()->list('webhook-deliveries?filter[event]=ping')->assertProp('records.total', 1);
    }

    public function test_send_again_keeps_the_body_and_the_id(): void
    {
        Http::fake(['*' => Http::sequence()->push('', 500)->push('Thanks')->push('Thanks')]);
        $this->webhook();
        PostPublished::dispatch(7, 'Hello');
        $delivery = Delivery::query()->sole();

        $this->deliveries()->callAction(SendAgain::class, $delivery)->assertNotified(Status::Success, 'It is on its way again.');
        $this->assertSame([DeliveryStatus::Delivered, 2], [$delivery->refresh()->status, $delivery->attempts]);
        $this->deliveries()->callBulkAction(SendSelectedAgain::class, [$delivery])->assertRedirect();

        [$first, $second, $third] = Http::recorded()->map(fn (array $call): array => [$call[0]->body(), $call[0]->header('Webhook-Id')])->all();
        $this->assertSame([$first, $first], [$second, $third]);
        $page = $this->deliveries()->show($delivery)->assertProp('record.payload.type', 'post.published');
        $this->assertStringContainsString('Thanks', (string) json_encode($page->props));
        $this->panel()->list("webhook-deliveries?search={$delivery->id}")->assertProp('records.total', 1);
        $this->panel()->list('webhook-deliveries?search=hello')->assertProp('records.total', 0);

        $this->actingAs(Member::who(sees: true, manages: false));
        $this->deliveries()->callAction(SendAgain::class, $delivery)->assertForbidden();
        $this->actingAs(Member::who(sees: false, manages: false));
        $this->get('/admin/webhook-deliveries')->assertForbidden();
    }

    public function test_halogen_prune_deletes_the_deliveries_of_a_month_ago(): void
    {
        Http::fake();
        $this->webhook();
        PostPublished::dispatch(7, 'Hello');

        Artisan::call('halogen:prune');
        $this->assertDatabaseCount('halogen_webhook_deliveries', 1);
        $this->travel(31)->days();
        Artisan::call('halogen:prune');

        $this->assertDatabaseEmpty('halogen_webhook_deliveries');
        $this->assertDatabaseEmpty('halogen_webhook_attempts');
    }

    public function test_the_received_calls_are_found_by_what_they_carry(): void
    {
        $bounce = $this->receive('mailer', ['type' => 'bounce', 'email' => 'reader@example.com', 'message' => ['id' => 'm-7']]);
        $this->receive('mailer', ['type' => 'open', 'email' => 'other@example.com']);
        $this->receive('shop', ['email' => 'reader@example.com'], 'The queue is down.');

        foreach (['reader@example', 'm-7'] as $search) {
            $this->panel()->list("received-webhooks?search={$search}")
                ->assertProp('records.total', 1)
                ->assertProp('records.data.0.event', 'bounce')
                ->assertProp('records.data.0.sender', 'Mailer');
        }
        foreach (['%25', 'reader_example'] as $wildcard) {
            $this->panel()->list("received-webhooks?search={$wildcard}")->assertProp('records.total', 0);
        }
        $this->panel()->list('received-webhooks?filter[status]=failed')->assertProp('records.total', 1)->assertProp('records.data.0.sender', 'shop');
        $this->received()->show($bounce->id)->assertProp('record.payload.message.id', 'm-7')->assertProp('record.headers.x-mailer', 'a, b');
    }

    public function test_a_received_call_is_processed_again_by_its_senders_job(): void
    {
        Queue::fake();
        $bounce = $this->receive('mailer', ['type' => 'bounce'], 'The queue is down.');
        $unknown = $this->receive('shop', []);

        $this->received()->callAction(ProcessAgain::class, $bounce->id)->assertNotified(Status::Success, 'The call is queued again.');
        $this->assertNull($bounce->refresh()->exception);
        $this->actingAs(Member::who(sees: true, manages: false));
        $this->received()->callAction(ProcessAgain::class, $bounce->id)->assertForbidden();

        $this->actingAs(Member::who(sees: true, manages: true));
        $this->post("/admin/received-webhooks/{$unknown->id}/actions/process-again");
        Queue::assertPushedTimes(ProcessMailerCall::class, 1);
        Queue::assertPushed(ProcessMailerCall::class, fn (ProcessMailerCall $job): bool => $job->webhookCall->is($bounce));
    }

    /** @param callable(): mixed $declare */
    private function assertRefused(string $problem, callable $declare): void
    {
        try {
            $declare();
            $this->fail("Nothing says [{$problem}].");
        } catch (LogicException $error) {
            $this->assertStringContainsString($problem, $error->getMessage());
        }
    }

    private function boot(Webhooks $plugin, bool $hasTenants = false): void
    {
        $panel = Panel::make('other')->renderer(React::class)->accessFor('open-admin')->plugins([$plugin]);
        $definition = ($hasTenants ? $panel->tenant(Publication::class) : $panel)->definition();
        foreach ($definition->extensions->boot as $callback) {
            $callback($definition->info());
        }
    }

    private function fail3Times(): void
    {
        foreach (range(1, 3) as $number) {
            PostPublished::dispatch($number, 'Hello');
        }
        $this->workToTheEnd();
    }

    private function work(): void
    {
        Artisan::call('queue:work', ['--sleep' => 0, '--once' => true]);
    }

    // Every try, without the waits between them.
    private function workToTheEnd(): void
    {
        while (DB::table('jobs')->exists()) {
            $this->workAgain();
        }
    }

    private function workAgain(): void
    {
        DB::table('jobs')->update(['available_at' => 0]);
        $this->work();
    }

    /** @param array<string, mixed> $payload */
    private function receive(string $name, array $payload, ?string $failure = null): WebhookCall
    {
        return WebhookCall::query()->create([
            'name' => $name,
            'url' => 'https://app.example/webhooks/mailer',
            'headers' => ['x-mailer' => ['a', 'b']],
            'payload' => $payload,
            'exception' => $failure === null ? null : ['message' => $failure],
        ]);
    }

    private function webhooks(): ResourceTester
    {
        return $this->panel()->resource(EndpointResource::class);
    }

    private function deliveries(): ResourceTester
    {
        return $this->panel()->resource(DeliveryResource::class);
    }

    private function received(): ResourceTester
    {
        return $this->panel()->resource(ReceivedCallResource::class);
    }

    /** @return array<string, mixed> */
    private function badges(): array
    {
        $page = $this->panel()->get('webhooks');

        return $this->get('/admin/webhooks', [
            'X-Inertia' => 'true',
            'X-Inertia-Version' => $page->version,
            'X-Inertia-Partial-Component' => $page->component,
            'X-Inertia-Partial-Data' => 'navigationBadges',
        ])->json('props.navigationBadges');
    }
}
