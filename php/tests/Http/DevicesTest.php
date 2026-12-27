<?php

declare(strict_types=1);

use Halogen\Events\OtherDevicesLoggedOut;
use Halogen\Panel;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\LoungeTestCase;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\freezeSecond;
use function Pest\Laravel\get;
use function Pest\Laravel\putJson;
use function Pest\Laravel\withHeader;

uses(LoungeTestCase::class);

it('lists the devices whose sessions have not ended, this one first', function () {
    freezeSecond();
    keepsSessions();
    $ada = Patron::join();
    leavesSession('office', $ada->id, minutesAgo: 121);
    leavesSession('tablet', $ada->id, minutesAgo: 9, agent: null);
    leavesSession('phone', $ada->id, minutesAgo: 5);
    leavesSession('theirs', Patron::join('bob@example.com')->id);
    actingAs($ada);

    // Neither a session's ID nor what it holds leaves the server.
    expect(withHeader('User-Agent', 'curl/8.7.1')->get('/lounge/profile')->assertOk()->inertiaProps('devices'))->toEqual([
        'items' => [
            ['ipAddress' => '127.0.0.1', 'isCurrent' => true, 'lastActiveAt' => now()->utc()->format('Y-m-d\TH:i:s\Z')],
            ['browser' => 'Firefox', 'ipAddress' => '192.0.2.10', 'isCurrent' => false, 'kind' => 'desktop', 'lastActiveAt' => now()->subMinutes(5)->utc()->format('Y-m-d\TH:i:s\Z'), 'system' => 'Windows'],
            ['ipAddress' => '192.0.2.10', 'isCurrent' => false, 'lastActiveAt' => now()->subMinutes(9)->utc()->format('Y-m-d\TH:i:s\Z')],
        ],
        'logoutUrl' => 'http://localhost/lounge/devices',
    ]);
});

it('lists fifty devices, and counts the rest', function () {
    keepsSessions();
    $ada = Patron::join();
    foreach (range(1, 52) as $at) {
        leavesSession("device-{$at}", $ada->id, $at);
    }
    actingAs($ada);
    $profile = get('/lounge/profile');

    expect($profile->inertiaProps('devices.items'))->toHaveCount(50)->and($profile->inertiaProps('devices.more'))->toBe(3);
});

it('lists nothing where the sessions are not in the database, and still logs the others out', function () {
    $ada = Patron::join();
    actingAs($ada);

    expect(get('/lounge/profile')->inertiaProps('devices'))->toBe(['logoutUrl' => 'http://localhost/lounge/devices']);
    $old = Session::get('password_hash_web');
    deleteJson('/lounge/devices', ['password' => 'secret-password'])->assertRedirect();
    get('/lounge/profile')->assertOk();
    Session::put('password_hash_web', $old);
    get('/lounge/profile')->assertRedirect('/lounge/login');
});

it('lists nothing where an ID in the table may be the ID of another user', function () {
    config(['auth.guards.api' => ['driver' => 'token', 'provider' => 'clients']]);
    expect(Panel::make('lounge')->accessFor('open-lounge')->renderer(PlainRenderer::class)->definition()->accounts->ownsSessions)->toBeTrue();
    config(['auth.guards.members' => ['driver' => 'session', 'provider' => 'members']]);
    expect(Panel::make('lounge')->accessFor('open-lounge')->renderer(PlainRenderer::class)->definition()->accounts->ownsSessions)->toBeFalse();
});

it('logs out the other devices of the user alone, with their password', function () {
    Event::fake([OtherDevicesLoggedOut::class]);
    keepsSessions();
    $ada = Patron::join();
    leavesSession('office', $ada->id, minutesAgo: 121);
    leavesSession('phone', $ada->id);
    leavesSession('theirs', Patron::join('bob@example.com')->id);
    actingAs($ada);

    deleteJson('/lounge/devices')->assertJsonValidationErrors('password');
    deleteJson('/lounge/devices', ['password' => 'wrong'])->assertJsonValidationErrors(['password' => 'The password is incorrect.']);
    expect(sessionsLeft())->toBe(['office', 'phone', 'theirs']);
    Event::assertNotDispatched(OtherDevicesLoggedOut::class);

    deleteJson('/lounge/devices', ['password' => 'secret-password'])->assertRedirect();
    expect(sessionsLeft())->toBe(['theirs']);
    Event::assertDispatched(OtherDevicesLoggedOut::class, fn (OtherDevicesLoggedOut $event): bool => [$event->panel, $event->actor, $event->ip] === ['lounge', $ada->id, '127.0.0.1']);
    get('/lounge/profile')->assertOk();
});

it('takes the logged out devices off the list with a new password', function () {
    keepsSessions();
    $ada = Patron::join();
    leavesSession('phone', $ada->id);
    leavesSession('theirs', Patron::join('bob@example.com')->id);
    actingAs($ada);
    putJson('/lounge/password', ['current_password' => 'secret-password', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'])->assertRedirect();

    expect(sessionsLeft())->toBe(['theirs']);
});

it('counts a wrong password with those of the other forms', function () {
    actingAs(Patron::join());
    putJson('/lounge/password', ['current_password' => 'wrong', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password']);
    foreach (range(2, 5) as $ignored) {
        deleteJson('/lounge/devices', ['password' => 'wrong'])->assertUnprocessable();
    }
    deleteJson('/lounge/devices', ['password' => 'secret-password'])->assertTooManyRequests();
});

it('shows a user without a password the list alone', function () {
    keepsSessions();
    $ada = Patron::join();
    // The model would hash an empty one.
    Patron::query()->toBase()->update(['password' => '']);
    actingAs($ada->refresh());

    expect(array_keys((array) get('/lounge/profile')->inertiaProps('devices')))->toBe(['items']);
    deleteJson('/lounge/devices', ['password' => ''])->assertNotFound();
});
