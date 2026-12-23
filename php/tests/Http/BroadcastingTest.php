<?php

declare(strict_types=1);

use Halogen\Broadcasting\NavigationChanged;
use Halogen\Broadcasting\QueuedRunMoved;
use Halogen\Events\NotificationBroadcast;
use Halogen\Events\RecordsChanged;
use Halogen\Notification;
use Halogen\Panels;
use Halogen\Schema\Status;
use Halogen\Tests\Contract\Contract;
use Halogen\Tests\Fixtures\Depot\Order;
use Halogen\Tests\Fixtures\Depot\OrderStatus;
use Halogen\Tests\Fixtures\Newsroom\Paywall;
use Halogen\Tests\Fixtures\Radio\ParcelResource;
use Halogen\Tests\RadioTestCase;
use Illuminate\Broadcasting\Channel;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(RadioTestCase::class);

const SOCKET = '1234.5678';

/** @return TestResponse<Response> */
function subscribe(string $channel, string $path = '/radio/forge', mixed $socket = SOCKET): TestResponse
{
    return postJson("{$path}/broadcasting/auth", ['channel_name' => $channel, 'socket_id' => $socket]);
}

function grant(string $channel, string $data = ''): string
{
    return 'radio-key:'.hash_hmac('sha256', implode(':', array_filter([SOCKET, $channel, $data])), 'radio-secret');
}

/** @param array<string, mixed> $sent */
function tune(string $method, string $path, array $sent = []): void
{
    from('http://localhost/radio/forge/parcels')->call($method, "/radio/forge/parcels{$path}", $sent, server: ['HTTP_X_INERTIA' => 'true', 'HTTP_X_INERTIA_VERSION' => version('radio'), 'HTTP_X_SOCKET_ID' => SOCKET])->assertSessionHasNoErrors()->assertRedirect();
}

/** @return list<RecordsChanged> */
function changes(): array
{
    /** @var list<RecordsChanged> */
    return Event::dispatched(RecordsChanged::class)->flatten()->all();
}

/** @return list<string> */
function heardOn(RecordsChanged $event): array
{
    return array_map(fn (Channel $channel): string => $channel->name, $event->broadcastOn());
}

it('lets a page listen under the checks of what the channel is about', function () {
    [$publication, $editor] = depot();
    $order = order($publication, 'F-1');
    $other = publication('courier');
    $foreign = order($other, 'C-1');

    foreach (["private-halogen-user.{$editor->id}", 'private-halogen-navigation.radio.forge', 'private-halogen.radio.forge.parcels', "private-halogen.radio.forge.parcels.{$order->id}", 'private-parcels.forge'] as $channel) {
        $answer = subscribe($channel)->assertOk()->assertExactJson(['auth' => grant($channel)]);
        expect($answer->headers->getCookies())->toBe([]);
    }
    $member = (string) json_encode(['user_id' => (string) $editor->id, 'user_info' => ['id' => $editor->id, 'name' => $editor->name, 'avatarUrl' => null]]);
    $presence = subscribe("presence-halogen.radio.forge.parcels.{$order->id}")->assertOk();
    $data = $presence->json('channel_data');
    expect(json_decode(textOf($data), true))->toEqual(json_decode($member, true))
        ->and($presence->json('auth'))->toBe(grant("presence-halogen.radio.forge.parcels.{$order->id}", textOf($data)));

    $refused = [
        'private-halogen-user.'.($editor->id + 1), 'private-halogen-user.0'.$editor->id, "presence-halogen-user.{$editor->id}",
        'private-halogen-navigation.radio.courier', 'private-halogen-navigation.radio', 'presence-halogen-navigation.radio.forge',
        'private-halogen.radio.courier.parcels', "private-halogen.radio.forge.parcels.{$foreign->id}", "private-halogen.radio.courier.parcels.{$foreign->id}",
        "private-halogen.radio.forge.parcels.{$order->id}.1", "private-halogen.radio.forge.parcels.0{$order->id}", 'private-halogen.radio.forge.parcels.', 'presence-halogen.radio.forge.parcels',
        'private-halogen.radio.forge.orders', 'private-parcels.courier', 'private-parcels.{tenant}', 'presence-parcels.forge',
        'halogen.radio.forge.parcels', 'private-encrypted-halogen.radio.forge.parcels', 'private-', '',
    ];
    foreach ($refused as $channel) {
        expect([$channel, subscribe($channel)->status()])->toBe([$channel, 403]);
    }
    foreach (['1234', '1234.5678:private-x', ['1234.5678'], null] as $socket) {
        subscribe('private-halogen.radio.forge.parcels', socket: $socket)->assertForbidden();
    }
});

it('refuses a list to a user who may not see it, and a tenant to one who is not of it', function () {
    [$publication, $editor] = depot('guest');
    $order = order($publication, 'F-1');
    publication('courier');

    subscribe("private-halogen-user.{$editor->id}")->assertOk();
    subscribe('private-halogen.radio.forge.parcels')->assertForbidden();
    subscribe('private-parcels.forge')->assertForbidden();
    $order->update(['status' => OrderStatus::Sent]);
    subscribe("private-halogen.radio.forge.parcels.{$order->id}")->assertForbidden();
    subscribe("presence-halogen.radio.forge.parcels.{$order->id}")->assertForbidden();
    subscribe('private-halogen.radio.courier.parcels', '/radio/courier')->assertNotFound();
    subscribe('private-halogen-navigation.radio.courier', '/radio/courier')->assertNotFound();

    // The panel's own endpoint knows no tenant.
    subscribe("private-halogen-user.{$editor->id}", '/radio')->assertOk();
    subscribe('private-halogen-navigation.radio.forge', '/radio')->assertForbidden();
    subscribe('private-halogen.radio.forge.parcels', '/radio')->assertForbidden();
});

it("refuses a tenant that hasn't paid the channels of what it has to pay for", function () {
    [$publication] = depot();
    $order = order($publication, 'F-1');
    $settings = app(Panels::class)->get('radio')->tenancy;
    [$settings->billing, $settings->requiresSubscription] = [Paywall::class, true];
    $channels = ['private-halogen.radio.forge.parcels', "private-halogen.radio.forge.parcels.{$order->id}", "presence-halogen.radio.forge.parcels.{$order->id}", 'private-parcels.forge'];

    foreach ($channels as $channel) {
        subscribe($channel)->assertOk();
    }
    $publication->forceFill(['slug' => 'anvil'])->save();
    foreach ($channels as $channel) {
        subscribe(str_replace('forge', 'anvil', $channel), '/radio/anvil')->assertForbidden();
    }
    subscribe('private-halogen-navigation.radio.anvil', '/radio/anvil')->assertOk();
});

it('answers nobody without an account in the panel', function () {
    publication('forge');
    subscribe('private-halogen-navigation.radio.forge')->assertUnauthorized();
    subscribe('private-halogen-user.1', '/radio')->assertUnauthorized();

    [, $reader] = depot('reader');
    subscribe("private-halogen-user.{$reader->id}")->assertForbidden();
    subscribe("private-halogen-user.{$reader->id}", '/radio')->assertForbidden();
});

it('signs what it checked, whatever else the request says', function () {
    depot();
    // The broadcaster would read the names from the query too.
    $answer = postJson('/radio/forge/broadcasting/auth?channel_name=private-halogen.radio.courier.parcels', ['channel_name' => 'private-halogen.radio.forge.parcels', 'socket_id' => SOCKET, 'callback' => 'steal']);
    $answer->assertOk()->assertExactJson(['auth' => grant('private-halogen.radio.forge.parcels')]);
    post('/radio/forge/broadcasting/auth?channel_name=private-halogen.radio.forge.parcels&socket_id='.SOCKET, ['channel_name' => 'private-halogen.radio.courier.parcels'])->assertForbidden();
});

it('tells the page where to listen, and what each prop follows', function () {
    [$publication] = depot();
    $order = order($publication, 'F-1');
    $page = get('/radio/forge/parcels');
    $props = wire(propsOf($page, 'ResourcesIndexProps'));

    expect($props['panel'])->toMatchArray(['broadcasting' => ['authEndpoint' => '/radio/forge/broadcasting/auth', 'forceTls' => true, 'key' => 'radio-key', 'wsHost' => 'ws.radio.test', 'wsPort' => 443]])
        ->and(data_get($props, 'resource.table.live'))->toBe(['auto' => true])
        ->and(data_get($props, 'resource.table'))->not->toHaveKey('pollingInterval')
        ->and(data_get($props, 'widgets.header.0') ?? data_get($props, 'headerWidgets.0'))->not->toHaveKey('pollingInterval')
        ->and((string) $page->headers->get('Content-Security-Policy'))->toContain("connect-src 'self' wss://ws.radio.test:443");

    $live = wire(pageOf($page))['liveProps'] ?? null;
    expect($live)->toBeArray();
    $list = [['channel' => ['name' => 'halogen.radio.forge.parcels', 'type' => 'private'], 'events' => ['RecordsChanged']], ['channel' => ['name' => 'parcels.forge', 'type' => 'private'], 'events' => ['parcel.placed']]];
    foreach (['records', 'recordActions', 'recordUrls', 'boardColumns', 'bulkActions', 'tabCounts', 'widget:parcel-figures'] as $prop) {
        expect(data_get($live, [$prop]))->toEqual(['listeners' => $list, 'throttle' => 2000], $prop);
    }
    expect(data_get($live, 'navigationBadges.listeners.0'))->toEqual(['channel' => ['name' => 'halogen-navigation.radio.forge', 'type' => 'private'], 'events' => ['halogen.navigation-badges']])
        ->and(data_get($live, 'unreadDatabaseNotificationsCount.listeners.0.events'))->toBe(['halogen.notification'])
        ->and(data_get($live, 'queuedRuns.listeners.0.events'))->toBe(['halogen.queued-run']);

    $edit = wire(pageOf(get("/radio/forge/parcels/{$order->id}/edit")->assertOk()));
    expect(data_get($edit, 'props.presence'))->toBe("halogen.radio.forge.parcels.{$order->id}")
        ->and(data_get($edit, 'liveProps.record.listeners.0.channel.name'))->toBe("halogen.radio.forge.parcels.{$order->id}");
    expect(data_get(wire(pageOf(get('/radio/forge')->assertOk())), 'liveProps'))->toHaveKeys(['widget:parcel-figures', 'widget:parcel-table']);
});

it('polls on a connection that no page listens to', function () {
    depot();
    config(['broadcasting.default' => 'log']);
    $page = get('/radio/forge/parcels');
    $props = wire(propsOf($page, 'ResourcesIndexProps'));

    expect($props['panel'])->not->toHaveKey('broadcasting')
        ->and(data_get($props, 'resource.table.pollingInterval'))->toBe(30_000)
        ->and(wire(pageOf($page)))->not->toHaveKey('liveProps')
        ->and((string) $page->headers->get('Content-Security-Policy'))->not->toContain('ws.radio.test');
    subscribe('private-halogen.radio.forge.parcels')->assertForbidden();
});

it('tells of a write with keys alone, and spares the page that made it', function () {
    [$publication, $editor] = depot();
    Event::fake([RecordsChanged::class, NavigationChanged::class]);
    tune('POST', '', ['reference' => 'F-1', 'email' => 'a@example.com']);
    $order = Order::query()->firstOrFail();
    tune('PATCH', "/{$order->id}", ['reference' => 'F-2', 'email' => 'secret@example.com']);

    RadioTestCase::assertRecordBroadcast(ParcelResource::class, $order);
    [$created, $updated] = changes();
    expect($updated->broadcastWith())->toBe(['panel' => '/radio', 'tenant' => 'forge', 'resource' => 'parcels', 'keys' => [$order->id], 'actor' => $editor->id, 'deleted' => false])
        ->and(Contract::problems('contract/v1/broadcast.schema.json#/$defs/RecordsChanged', json_decode((string) json_encode($updated->broadcastWith()))))->toBe([])
        ->and(heardOn($updated))->toBe(['private-halogen.radio.forge.parcels', "private-halogen.radio.forge.parcels.{$order->id}"])
        ->and($updated->socket)->toBe(SOCKET)
        ->and($created->keys)->toBe([$order->id]);
    Event::assertDispatched(NavigationChanged::class, fn (NavigationChanged $event): bool => $event->channel === 'halogen-navigation.radio.forge');
});

it('tells of no write that the panel did not make', function () {
    [$publication] = depot();
    Event::fake([RecordsChanged::class]);
    order($publication, 'F-1');
    expect(changes())->toBe([]);
});

it('tells of a bulk run in parts that the server takes', function () {
    [$publication] = depot();
    Event::fake([RecordsChanged::class, NavigationChanged::class]);
    config(['queue.default' => 'database']);
    $keys = orders($publication, 130);
    tune('POST', '/bulk-actions/pack', ['keys' => $keys, 'input' => ['note' => 'Mind the glass', 'password' => 'secret-password']]);
    expect(changes())->toBe([]);
    foreach (range(1, 4) as $ignored) {
        Artisan::call('queue:work', ['--once' => true, '--sleep' => 0, '--memory' => 4096, '--queue' => 'default']);
    }

    $sent = changes();
    expect(array_merge(...array_map(fn (RecordsChanged $event): array => $event->keys, $sent)))->toEqualCanonicalizing(array_map(intval(...), $keys))
        ->and(array_filter($sent, fn (RecordsChanged $event): bool => count($event->keys) > 100 || strlen((string) json_encode([heardOn($event), json_encode($event->broadcastWith())])) >= 10_000))->toBe([]);
});

it('says how far a run is on the channel of the one who started it', function () {
    [$publication, $editor] = depot();
    config(['queue.default' => 'database']);
    Event::fake([QueuedRunMoved::class, RecordsChanged::class]);
    tune('POST', '/bulk-actions/pack', ['keys' => orders($publication, 130), 'input' => ['note' => 'x', 'password' => 'secret-password']]);
    foreach (range(1, 4) as $ignored) {
        Artisan::call('queue:work', ['--once' => true, '--sleep' => 0, '--memory' => 4096]);
    }

    $runs = Event::dispatched(QueuedRunMoved::class)->flatten();
    expect($runs->count())->toBeGreaterThanOrEqual(2)
        ->and($runs->pluck('channel')->unique()->all())->toBe(["halogen-user.{$editor->id}"])
        ->and($runs->pluck('id')->unique()->count())->toBe(1);
});

it('tells of an import a chunk at a time', function () {
    [, $editor] = depot();
    config(['queue.default' => 'database']);
    Event::fake([RecordsChanged::class, QueuedRunMoved::class]);
    tune('POST', '/imports', ['file' => UploadedFile::fake()->createWithContent('parcels.csv', "Reference,Email\nF-1,a@example.com\nF-2,b@example.com\nF-3,c@example.com\n"), 'mapping' => ['reference' => 'Reference', 'email' => 'Email']]);
    foreach (range(1, 4) as $ignored) {
        Artisan::call('queue:work', ['--once' => true, '--sleep' => 0, '--memory' => 4096]);
    }

    assertDatabaseCount('orders', 3);
    expect(array_map(fn (RecordsChanged $event): int => count($event->keys), changes()))->toBe([2, 1]);
    Event::assertDispatched(QueuedRunMoved::class, fn (QueuedRunMoved $event): bool => $event->channel === "halogen-user.{$editor->id}");
});

it('shows a toast to its user once the write commits', function () {
    [, $editor] = depot();
    Event::fake([NotificationBroadcast::class]);
    try {
        DB::transaction(function () use ($editor): never {
            Notification::make('Never')->broadcast($editor);
            throw new RuntimeException('Taken back.');
        });
    } catch (RuntimeException) {
    }
    Event::assertNotDispatched(NotificationBroadcast::class);

    Notification::make('Your parcel left')->body('Two boxes')->status(Status::Success)->broadcast([$editor]);
    RadioTestCase::assertNotificationBroadcast($editor, 'Your parcel left');
    $sent = Event::dispatched(NotificationBroadcast::class)->flatten()->first();
    assert($sent instanceof NotificationBroadcast);
    expect(Contract::problems('contract/v1/schema.schema.json#/$defs/Notification', json_decode((string) json_encode($sent->broadcastWith()))))->toBe([])
        ->and($sent->broadcastOn()->name)->toBe("private-halogen-user.{$editor->id}");
});

it('tells of a cell and of an order once each', function () {
    [$publication] = depot();
    [$one, $two] = [order($publication, 'F-1'), order($publication, 'F-2')];
    Event::fake([RecordsChanged::class, NavigationChanged::class]);

    tune('PATCH', "/{$one->id}/columns/email", ['value' => 'new@example.com']);
    expect($one->refresh()->email)->toBe('new@example.com');
    tune('POST', '/reorderings', ['keys' => [(string) $two->id, (string) $one->id]]);
    expect([$one->refresh()->total, $two->refresh()->total])->toBe([2, 1])
        ->and(array_map(fn (RecordsChanged $event): array => $event->keys, changes()))->toBe([[$one->id], [$two->id, $one->id]]);
});
