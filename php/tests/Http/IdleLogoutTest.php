<?php

declare(strict_types=1);

use Halogen\Events\LoggedOutForInactivity;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\IdleLoungeTestCase;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticated;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\freezeSecond;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\travel;
use function Pest\Laravel\withCookie;

uses(IdleLoungeTestCase::class);

/** @param array<string, mixed> $input */
function opensLounge(array $input = []): Patron
{
    $ada = Patron::join();
    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password', ...$input])->assertRedirect('/lounge');

    return $ada;
}

it('tells the application of the logout once, by the visit that ends the login', function () {
    Event::fake([LoggedOutForInactivity::class]);
    freezeSecond();
    $ada = opensLounge();
    travel(15)->minutes();

    get('/lounge/patrons')->assertRedirect('/lounge/login');
    get('/lounge/patrons')->assertRedirect('/lounge/login');
    assertGuest();
    Event::assertDispatchedTimes(LoggedOutForInactivity::class);
    Event::assertDispatched(LoggedOutForInactivity::class, fn (LoggedOutForInactivity $event): bool => [$event->panel, $event->actor, $event->ip] === ['lounge', $ada->id, '127.0.0.1']);
});

it('answers what the page asks by itself, and leaves the end to a visit', function () {
    Event::fake([LoggedOutForInactivity::class]);
    freezeSecond();
    opensLounge();
    travel(899)->seconds();
    getJson('/lounge/idle')->assertExactJson(['secondsLeft' => 1]);
    travel(1)->seconds();
    getJson('/lounge/idle')->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.', 'reason' => 'idle']);
    Event::assertNotDispatched(LoggedOutForInactivity::class);
});

it('leaves the user logged in on their other devices', function () {
    $ada = opensLounge();
    $token = $ada->refresh()->getRememberToken();
    travel(15)->minutes();
    get('/lounge/patrons')->assertRedirect('/lounge/login');

    expect($ada->refresh()->getRememberToken())->toBe($token);
});

it('says why on the login page, before its script runs too, until the next login', function () {
    opensLounge();
    travel(15)->minutes();
    get('/lounge/patrons');
    $login = get('/lounge/login')->assertOk();
    expect($login->inertiaProps('idleTimeout'))->toBe(900);
    $login->assertSee('for 15 minutes.')->assertDontSee('name="remember"', escape: false);

    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect('/lounge');
    Auth::forgetGuards();
    Session::forget(Auth::guard()->getName());
    expect(get('/lounge/login')->inertiaProps())->not->toHaveKey('idleTimeout');
});

it('says why in each of the tabs that leave with the same cookie', function () {
    $ada = Patron::join();
    $session = config()->string('session.cookie');
    $id = post('/lounge/login', ['email' => $ada->email, 'password' => 'secret-password'])->getCookie($session)?->getValue();
    withCookie($session, (string) $id);
    travel(15)->minutes();

    $visit = function (string $path) {
        // The store keeps what the request before it read.
        Session::flush();
        Auth::forgetGuards();

        return get($path);
    };

    foreach (['one', 'another'] as $ignored) {
        $visit('/lounge')->assertRedirect('/lounge/login');
        $page = $visit('/lounge/login')->assertOk()->inertiaPage();
        expect(data_get($page, 'props.idleTimeout'))->toBe(900)->and($page['clearHistory'] ?? null)->toBeTrue();
    }
});

it('remembers no login of its own, and refuses one that a cookie remembered', function () {
    $name = Auth::guard()->getRecallerName();
    $ada = Patron::join();
    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password', 'remember' => true])->assertRedirect('/lounge')->assertCookieMissing($name);

    Route::middleware('web')->get('/social', fn () => Auth::loginUsingId($ada->id, remember: true) === false ? 'out' : 'in');
    withCookie($name, (string) get('/social')->getCookie($name)?->getValue());
    Session::flush();
    Auth::forgetGuards();
    get('/lounge/patrons')->assertRedirect('/lounge/login')->assertCookieExpired($name);
    assertGuest();
    expect(get('/lounge/login')->inertiaProps())->not->toHaveKey('idleTimeout');
});

it('counts from the login on a page of the application', function () {
    $ada = Patron::join();
    Route::middleware('web')->get('/social', fn () => Auth::loginUsingId($ada->id) === false ? 'out' : 'in');
    get('/social');
    travel(14)->minutes();
    get('/lounge/patrons')->assertOk();
    travel(15)->minutes();
    get('/lounge/patrons')->assertRedirect('/lounge/login');
});

it('never logs out a user whom a test acts as', function () {
    actingAs(Patron::join());
    get('/lounge/patrons')->assertOk();
    travel(3)->hours();
    get('/lounge/patrons')->assertOk();
    assertAuthenticated();
});

it('leaves the time of the one in the session alone while a test acts as another', function () {
    $ada = opensLounge();
    travel(10)->minutes();
    // Laravel ends a session whose password isn't that of the user acted as.
    $bob = Patron::join('bob@example.com');
    $bob->forceFill(['password' => $ada->password])->save();
    actingAs($bob);
    get('/lounge/patrons')->assertOk();
    Auth::forgetGuards();
    get('/lounge/patrons')->assertOk();
    assertAuthenticatedAs($ada);
});
