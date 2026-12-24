<?php

declare(strict_types=1);

use Carbon\CarbonInterval;
use Halogen\Events\AuthorizationDenied;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\PanelTestCase;
use Illuminate\Auth\Events\Lockout;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Sleep;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\call;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\withHeaders;

uses(PanelTestCase::class);

beforeEach(function () {
    Sleep::fake();
});

function user(string $role = 'editor', string $email = 'ada@example.com', string $name = 'Ada Lovelace'): User
{
    return User::query()->create(['name' => $name, 'email' => $email, 'password' => 'secret-password', 'role' => $role]);
}

/** @return TestResponse<Response> */
function login(string $email = 'ada@example.com', string $password = 'secret-password', string $ip = '192.0.2.1'): TestResponse
{
    return call('POST', '/admin/login', ['email' => $email, 'password' => $password], server: ['REMOTE_ADDR' => $ip, 'HTTP_REFERER' => 'http://localhost/admin/login']);
}

it('logs a user in to the page that they asked for', function () {
    $ada = user();
    get('/admin?tab=mine')->assertRedirect('/admin/login');
    $session = Session::getId();

    login(' ada@example.com ')->assertRedirect('/admin?tab=mine');

    assertAuthenticatedAs($ada);
    expect(Session::getId() === $session)->toBeFalse();
    get('/admin/login')->assertRedirect('/admin');
});

it('sends no one to a page outside the panel after a login', function (string $intended) {
    user();
    Session::put('url.intended', $intended);

    login()->assertRedirect('/admin');
})->with(['http://localhost/shop', 'http://localhost/administrators', 'https://evil.example/admin', '//evil.example']);

it('tells nothing apart between a wrong password, an unknown address and a user whom the panel refuses', function () {
    user();
    user('reader', 'reader@example.com');

    foreach ([['ada@example.com', 'wrong'], ['nobody@example.com', 'secret-password'], ['reader@example.com', 'secret-password']] as [$email, $password]) {
        login($email, $password)->assertRedirect('/admin/login')
            ->assertSessionHasErrors(['email' => 'Your login details are wrong. Check them and try again.'])
            ->assertSessionMissing('_old_input.password');
        assertGuest();
    }
});

it('holds a failed login as long as a slow one', function () {
    login()->assertRedirect('/admin/login');

    Sleep::assertSlept(fn (CarbonInterval $slept): bool => $slept->totalMilliseconds > 400);
});

it('asks for both fields, by the names that the form gives them', function () {
    from('/admin/login')->post('/admin/login', ['email' => ['x']])->assertSessionHasErrors(['email', 'password' => 'The password field is required.']);
});

it('refuses the right password after five failures of a login on a network', function () {
    Date::setTestNow(now());
    Event::fake([Lockout::class]);
    user();
    foreach (['ada@example.com', 'ADA@example.com', ' ada@example.com', 'àda@example.com', 'ada@example.com'] as $login) {
        login($login, 'wrong')->assertSessionHasErrors(['email' => 'Your login details are wrong. Check them and try again.']);
    }

    login()->assertSessionHasErrors(['email' => 'Too many attempts. Try again in 60 seconds.']);
    Event::assertDispatched(Lockout::class);
    login(ip: '198.51.100.7')->assertRedirect('/admin');
});

it('counts the failures of a network, whatever the login', function () {
    user();
    foreach (range(1, 5) as $guess) {
        login("nobody{$guess}@example.com", ip: "2001:db8:1:2::{$guess}");
    }

    login(ip: '2001:db8:1:2:ffff::1')->assertSessionHasErrors('email');
    login(ip: '2001:db8:1:3::1')->assertRedirect('/admin');
});

it('leaves a login that succeeds out of the count', function () {
    user();
    foreach (range(1, 7) as $attempt) {
        login()->assertRedirect('/admin');
        Auth::logout();
    }
});

it('logs out, and clears the pages that the browser keeps', function () {
    actingAs(user())->withSession(['secret' => 'kept'])->post('/admin/logout')->assertRedirect('/admin/login')->assertSessionMissing('secret');

    assertGuest();
    expect(pageOf(get('/admin/login')))->toHaveProperty('clearHistory', true);
    post('/admin/logout')->assertRedirect('/admin/login');
});

it('logs out a session whose password changed elsewhere', function () {
    $ada = user();
    actingAs($ada)->get('/admin')->assertOk();
    $ada->update(['password' => 'another-password']);

    get('/admin')->assertRedirect('/admin/login');
    assertGuest();
});

it('answers what a page sends once its session ended with a 401 that keeps the page', function (string $method, array $headers, int $status) {
    $headers['X_INERTIA_VERSION'] = version();
    call($method, '/admin/posts/1', server: array_combine(array_map(fn ($name) => "HTTP_{$name}", array_keys($headers)), $headers))
        ->assertStatus($status);
})->with([
    'a write' => ['PATCH', ['X_INERTIA' => 'true', 'SEC_FETCH_SITE' => 'cross-site'], 401],
    'a poll' => ['GET', ['X_INERTIA' => 'true', 'X_INERTIA_PARTIAL_COMPONENT' => 'Halogen/Resources/Index'], 401],
    'a request for JSON' => ['GET', ['ACCEPT' => 'application/json'], 401],
    'a visit' => ['GET', ['X_INERTIA' => 'true'], 302],
    'a search of the user' => ['GET', ['X_INERTIA' => 'true', 'X_INERTIA_PARTIAL_COMPONENT' => 'Halogen/Resources/Index', 'X_HALOGEN_SAVE_SESSION' => 'true'], 302],
]);

it('refuses a user whom the ability denies, with its words', function () {
    Event::fake([AuthorizationDenied::class]);
    $page = pageOf(actingAs($reader = user('reader'))->get('/admin')->assertForbidden());

    expect($page)->toHaveProperty('component', 'Halogen/Error')
        ->and(data_get($page, 'props.error'))->toEqual((object) ['message' => 'Readers stay on the site.', 'status' => 403]);
    Event::assertDispatched(fn (AuthorizationDenied $event): bool => $event->panel === 'admin' && $event->actor === $reader->id && $event->path === 'admin');
});

it('lets nobody in by an ability that no one defined', function () {
    $gate = Gate::getFacadeRoot();
    Gate::swap(new Illuminate\Auth\Access\Gate(app(), fn () => Auth::user()));

    actingAs(user())->get('/admin')->assertForbidden();
    Gate::swap($gate);
});

it("answers a page that it lacks with its own 404, and a guest's with the login", function () {
    get('/admin/nope')->assertRedirect('/admin/login');
    $page = pageOf(actingAs(user())->get('/admin/nope/2')->assertNotFound());

    expect($page)->toHaveProperty('component', 'Halogen/Error')->toHaveProperty('encryptHistory', true);
});

it('refuses a write from another site', function () {
    app()->detectEnvironment(fn () => 'local');
    actingAs(user());

    withHeaders(['Sec-Fetch-Site' => 'cross-site'])->post('/admin/logout')->assertForbidden()->assertHeader('X-CSRF-Error', 'token-mismatch');
    withHeaders(['Sec-Fetch-Site' => 'cross-site', 'X-Inertia' => 'true', 'Referer' => 'http://localhost/admin'])->post('/admin/logout')
        ->assertRedirect('/admin')->assertSessionHas('inertia.flash_data.toasts.0.status', 'danger');
    withHeaders(['Sec-Fetch-Site' => 'same-origin'])->post('/admin/logout')->assertRedirect('/admin/login');
});

it("keeps the session's flash and its cookies from a request that the page sends by itself", function (array $headers) {
    actingAs(user())->withSession(['_flash' => ['new' => [], 'old' => ['inertia.flash_data']], 'inertia.flash_data' => ['toasts' => [['title' => 'Saved']]]]);
    $answer = get('/admin', [...$headers, 'X-Inertia' => 'true', 'X-Inertia-Version' => version()])->assertOk();

    expect($answer->headers->getCookies())->toBe([])->and($answer->json('flash'))->toBeNull();
})->with([
    'a reload' => [['X-Inertia-Partial-Component' => 'Halogen/Dashboard', 'X-Inertia-Partial-Data' => 'panel']],
    'a prefetch' => [['Purpose' => 'prefetch']],
]);
