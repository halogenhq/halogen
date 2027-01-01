<?php

declare(strict_types=1);

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Events\LoggedOutForInactivity;
use Halogen\Events\LoginExpired;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\LimitedLoungeTestCase;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\freezeSecond;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\travel;
use function Pest\Laravel\withCookie;

uses(LimitedLoungeTestCase::class);

it('ends a login after its lifetime, however active the user is', function () {
    Event::fake([LoggedOutForInactivity::class, LoginExpired::class]);
    freezeSecond();
    Patron::join();
    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect('/lounge');
    foreach ([30, 29] as $minutes) {
        travel($minutes)->minutes();
        get('/lounge/patrons')->assertOk();
    }
    getJson('/lounge/idle')->assertOk()->assertExactJson(['loginSecondsLeft' => 60]);
    $page = get('/lounge/patrons');
    expect($page->inertiaProps('panel.loginSecondsLeft'))->toBe(60)->and($page->inertiaProps('panel'))->not->toHaveKey('reportsActivity');

    travel(1)->minutes();
    getJson('/lounge/idle')->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.', 'reason' => 'idle']);
    Event::assertNotDispatched(LoginExpired::class);
});

it('says why on the login page until the next login', function () {
    Event::fake([LoggedOutForInactivity::class, LoginExpired::class]);
    freezeSecond();
    $ada = Patron::join();
    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect('/lounge');
    travel(60)->minutes();

    get('/lounge/patrons')->assertRedirect('/lounge/login');
    assertGuest();
    Event::assertNotDispatched(LoggedOutForInactivity::class);
    Event::assertDispatched(LoginExpired::class, fn (LoginExpired $event): bool => [$event->panel, $event->actor, $event->ip] === ['lounge', $ada->id, '127.0.0.1']);
    $login = get('/lounge/login')->assertOk()->assertSee('your login reached its time limit.')->assertDontSee('name="remember"', escape: false);
    expect($login->inertiaProps())->toHaveKey('hasExpired', true)
        ->and($login->inertiaProps())->not->toHaveKey('idleTimeout');

    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect('/lounge');
    Auth::forgetGuards();
    Session::forget(Auth::guard()->getName());
    expect(get('/lounge/login')->inertiaProps())->not->toHaveKey('hasExpired');
});

it('goes on after a login on another guard of the application', function () {
    Patron::join();
    post('/lounge/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertRedirect('/lounge');
    Route::middleware('web')->get('/shop', function (Request $request) {
        PasswordConfirmation::recordLogin($request, 'customers', 7);

        return 'in';
    });
    get('/shop')->assertOk();
    get('/lounge/patrons')->assertOk();
});

it('refuses a login that a cookie remembered', function () {
    $name = Auth::guard()->getRecallerName();
    $ada = Patron::join();
    Route::middleware('web')->get('/social', fn () => Auth::loginUsingId($ada->id, remember: true) === false ? 'out' : 'in');
    withCookie($name, (string) get('/social')->getCookie($name)?->getValue());
    Session::flush();
    Auth::forgetGuards();
    get('/lounge/patrons')->assertRedirect('/lounge/login')->assertCookieExpired($name);
    assertGuest();
});

it('never logs out a user whom a test acts as', function () {
    actingAs(Patron::join());
    get('/lounge/patrons')->assertOk();
    travel(3)->hours();
    get('/lounge/patrons')->assertOk();
});
