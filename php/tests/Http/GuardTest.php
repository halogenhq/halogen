<?php

declare(strict_types=1);

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\SocialProvider;
use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\PanelChecks;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Testing\FakeMultiFactorAuthenticationProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lounge\SignUp;
use Halogen\Tests\Fixtures\Newsroom\Publication;
use Halogen\Tests\Fixtures\Portal\Customer;
use Halogen\Tests\Fixtures\Portal\Customers;
use Halogen\Tests\Fixtures\Vault\Riddle;
use Halogen\Tests\PortalTestCase;
use Illuminate\Auth\Events\Logout;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\call;
use function Pest\Laravel\get;

uses(PortalTestCase::class);

/**
 * A request of its own, where a test otherwise keeps the guard of the one before.
 *
 * @param  array<string, string|int>  $headers
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function sends(string $method, string $path, array $headers = [], array $input = []): TestResponse
{
    Auth::forgetGuards();
    $server = [];
    foreach ($headers as $name => $value) {
        $server['HTTP_'.strtoupper(str_replace('-', '_', $name))] = (string) $value;
    }

    return call($method, $path, $input, server: $server);
}

/**
 * @param  array<string, string|int>  $headers
 * @return TestResponse<Response>
 */
function reloadsOrders(array $headers = []): TestResponse
{
    return sends('GET', '/portal/orders', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('portal'), 'X-Inertia-Partial-Component' => 'Orders', 'X-Inertia-Partial-Data' => 'orders', ...$headers]);
}

/** @return TestResponse<Response> */
function closesOrders(?Customer $customer = null): TestResponse
{
    return sends('POST', '/portal/profile/actions/close-orders', ['Accept' => 'application/json', ...($customer === null ? [] : ['X-Customer' => $customer->id])]);
}

it('sends a guest to the login of the application, and back to the page that they asked for', function () {
    $ada = Customer::join();
    sends('GET', '/portal/orders')->assertRedirect('/login');
    sends('GET', '/portal/orders', ['X-Inertia' => 'true', 'X-Inertia-Version' => version('portal')])->assertConflict()->assertHeader('X-Inertia-Location', 'http://localhost/login');
    sends('POST', "/login/{$ada->id}")->assertRedirect('/portal/orders');
    sends('GET', '/portal/orders')->assertOk()->assertSee('Orders');
    sends('GET', '/portal/orders', ['X-Customer' => Customer::join('eve@example.com', ['role' => 'barred'])->id])->assertForbidden()->assertSee('The account is blocked.');
});

it('takes a user of the session guard for a guest', function () {
    $ada = Customer::join();
    Customer::query()->toBase()->update(['password' => '']);
    sends('POST', '/staff-login')->assertRedirect('/');
    sends('GET', '/portal/orders')->assertRedirect('/login');

    // Their login confirms nothing for the customer with their ID.
    closesOrders($ada)->assertStatus(423);
});

it('asks the guard on a reload, and keeps what the guard writes to the session', function () {
    sends('POST', '/login/'.Customer::join()->id);
    reloadsOrders()->assertOk()->assertSee('Orders');

    reloadsOrders(['X-Revoked' => '1'])->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.']);
    sends('GET', '/portal/orders')->assertRedirect('/login');
});

it('keeps the page of an expired write, and refuses a forged one', function () {
    app()->detectEnvironment(fn () => 'local');
    $ada = Customer::join();
    sends('POST', '/portal/orders', ['X-Inertia' => 'true', 'Sec-Fetch-Site' => 'cross-site'])->assertUnauthorized()->assertExactJson(['message' => 'Unauthenticated.']);
    sends('POST', '/portal/orders', ['X-Customer' => $ada->id, 'Sec-Fetch-Site' => 'cross-site'])->assertForbidden()->assertHeader('X-CSRF-Error', 'token-mismatch');
    sends('POST', '/portal/orders', ['X-Customer' => $ada->id, 'Sec-Fetch-Site' => 'same-origin'])->assertOk();
});

it('never asks the guard of a request held for maintenance', function () {
    $ada = Customer::join();
    config(['app.maintenance.driver' => 'cache', 'app.maintenance.store' => 'array']);
    Artisan::call('down');
    sends('GET', '/portal/orders', ['X-Customer' => $ada->id])->assertServiceUnavailable();
    expect(Customers::$asked)->toBe(0);
    Artisan::call('up');
    sends('GET', '/portal/orders', ['X-Customer' => $ada->id])->assertOk();
    expect(Customers::$asked)->toBe(1);
});

it('answers with the guard\'s own error', function (bool $isDebugged) {
    config(['app.debug' => $isDebugged]);
    $headers = ['X-Customer' => Customer::join()->id, 'X-Unreachable' => '1'];
    sends('GET', '/portal/orders', $headers)->assertStatus(502);
    sends('POST', '/portal/orders', $headers)->assertStatus(502);
})->with([false, true]);

it('ends the session with a logout, and leaves a login that is elsewhere', function () {
    Event::fake([Logout::class]);
    $ada = Customer::join();
    sends('POST', "/login/{$ada->id}");
    sends('POST', '/portal/logout')->assertRedirect('/portal');
    expect(Session::has('customer'))->toBeFalse();
    Event::assertDispatched(Logout::class, fn (Logout $event): bool => $event->guard === 'customers' && $event->user->is($ada));
    sends('GET', '/portal/orders')->assertRedirect('/login');

    sends('POST', '/portal/logout', ['X-Customer' => $ada->id])->assertRedirect('/portal');
    sends('GET', '/portal/orders', ['X-Customer' => $ada->id])->assertOk();
});

it('logs a user whom the guard lets in once a session', function () {
    $log = Log::spy();
    [$ada, $eve] = [Customer::join(), Customer::join('eve@example.com')];
    foreach ([$ada, $ada, $eve, $eve] as $customer) {
        sends('GET', '/portal/orders', ['X-Customer' => $customer->id])->assertOk();
    }

    foreach ([$ada, $eve] as $customer) {
        $log->shouldHaveReceived('info')->with('Panel login', ['panel' => 'portal', 'actor' => $customer->id, 'ip' => '127.0.0.1'])->once();
    }
});

it('confirms a user with their password, or with the login that the application dispatched', function () {
    sends('POST', '/login/'.Customer::join()->id);
    closesOrders()->assertStatus(423);
    sends('POST', '/portal/confirm-password', ['Accept' => 'application/json'], ['password' => 'wrong'])->assertJsonValidationErrors('password');
    sends('POST', '/portal/confirm-password', input: ['password' => 'secret-password'])->assertRedirect();
    expect(closesOrders()->status())->not->toBe(423);

    Session::flush();
    $eve = Customer::join('eve@example.com');
    Customer::query()->toBase()->where('id', $eve->id)->update(['password' => '']);
    closesOrders($eve)->assertStatus(423);
    sends('POST', "/login/{$eve->id}");
    expect(closesOrders()->status())->not->toBe(423);
});

it('leaves the password and the devices out of the profile', function () {
    keepsSessions();
    $headers = ['X-Customer' => Customer::join()->id];
    $profile = sends('GET', '/portal/profile', $headers)->assertOk();
    expect($profile->inertiaProps('withoutPasswordLogin'))->toBeTrue()->and($profile->inertiaProps('devices'))->toBeNull();
    sends('PUT', '/portal/password', $headers, ['current_password' => 'secret-password', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'])->assertNotFound();
    sends('DELETE', '/portal/devices', $headers, ['password' => 'secret-password'])->assertNotFound();
});

it('deletes the account of the guard\'s user, and ends the session', function () {
    $ada = Customer::join();
    sends('POST', "/login/{$ada->id}");
    sends('POST', '/portal/confirm-password', input: ['password' => 'secret-password']);
    sends('DELETE', '/portal/profile')->assertRedirect('/portal');
    expect($ada->fresh())->toBeNull()->and(Session::has('customer'))->toBeFalse();
    sends('GET', '/portal/orders')->assertRedirect('/login');
});

it('asks the guard\'s user to verify their address', function () {
    $ada = Customer::join(with: ['email_verified_at' => null]);
    sends('POST', "/login/{$ada->id}");
    sends('GET', '/portal/orders')->assertRedirect('/portal/verify-email');
    sends('GET', '/portal/verify-email')->assertOk();
});

it('lets in whom a test acts as, without the guard', function () {
    actingAs(Customer::join(), 'customers');
    get('/portal/orders')->assertOk();
    expect(Customers::$asked)->toBe(0);
});

it('asks for the second factor after the guard', function () {
    $ada = Customer::join();
    app()->instance(Riddle::class, (new FakeMultiFactorAuthenticationProvider('riddle'))->enable($ada));
    sends('GET', '/portal/multi-factor-authentication/challenge')->assertRedirect('/portal');
    sends('POST', "/login/{$ada->id}");
    sends('GET', '/portal/orders')->assertRedirect('/portal/multi-factor-authentication/challenge');
    sends('GET', '/portal/multi-factor-authentication/challenge')->assertOk();
    sends('POST', '/portal/multi-factor-authentication/challenge', input: ['provider' => 'riddle', 'code' => '123456'])->assertRedirect('/portal/orders');
    sends('GET', '/portal/orders')->assertOk();
});

it('leaves nothing in the session for the next user of the guard', function () {
    [$ada, $eve] = [Customer::join(), Customer::join('eve@example.com')];
    app()->instance(Riddle::class, (new FakeMultiFactorAuthenticationProvider('riddle'))->enable($ada)->enable($eve));
    $challenge = '/portal/multi-factor-authentication/challenge';
    $passes = fn (Customer $customer, string $at): TestResponse => sends('POST', $at, ['X-Customer' => $customer->id], ['provider' => 'riddle', 'code' => '123456']);

    sends('GET', '/portal/orders', ['X-Customer' => $ada->id])->assertRedirect($challenge);
    $passes($ada, $challenge)->assertRedirect('/portal/orders');
    $passes($ada, '/portal/confirm-password')->assertSessionHasNoErrors();
    expect(closesOrders($ada)->status())->not->toBe(423);
    [$id, $token] = [Session::getId(), Session::token()];

    sends('GET', '/portal/orders', ['X-Customer' => $eve->id])->assertRedirect($challenge);
    expect(Session::getId())->not->toBe($id)->and(Session::token())->not->toBe($token);
    $passes($eve, $challenge)->assertRedirect('/portal/orders');
    closesOrders($eve)->assertStatus(423);
    sends('GET', '/portal/orders', ['X-Customer' => $ada->id])->assertRedirect($challenge);
});

it('keeps the guard\'s user to their tenants', function () {
    $ada = Customer::join();
    $shops = Publication::unguarded(fn (): array => [Publication::query()->create(['name' => 'Compiler', 'slug' => 'compiler']), Publication::query()->create(['name' => 'Linker', 'slug' => 'linker'])]);
    $ada->publications()->attach($shops[0]);
    sends('GET', '/store/compiler')->assertRedirect('/login');
    sends('GET', '/store/compiler', ['X-Customer' => $ada->id])->assertOk();
    sends('GET', '/store/linker', ['X-Customer' => $ada->id])->assertNotFound();
});

it('finds nothing wrong with the panels of a guard', function (string $panel) {
    $definition = app(Panels::class)->get($panel);
    app(PanelChecks::class)->run($definition, PanelResources::build($definition, app()));
})->with(['portal', 'store'])->throwsNoExceptions();

it('refuses beside a guard what needs the session guard', function () {
    $panel = fn (string $guard): Panel => Panel::make('club')->renderer(PlainRenderer::class)->accessFor('open-portal')->guard($guard);
    config(['auth.guards.visitors' => ['driver' => 'customers']]);
    $refusals = fn (Panel $panel): array => array_values(array_filter(AccountProblems::of($panel->definition()), fn (string $problem): bool => str_starts_with($problem, 'guard()')));

    $programs = Panel::make('programs')->accessFor('open-portal')->guard('customers')->withoutUi()->accessTokens()->api(Api::make());

    expect($refusals($panel('customers')->withoutLogin()))->toBe([])
        ->and($refusals($programs))->toBe([])
        ->and($refusals($panel('web')->impersonation()))->toBe([])
        ->and($refusals($panel('customers')->passwordReset()->registration(SignUp::class)->impersonation()->idleTimeout(900)->loginLifetime(28800)))->toBe([
            "guard(): the login page logs users in to Laravel's session guard, which [customers] isn't. Add `withoutLogin()`, which sends guests to the application's own.",
            "guard(): `passwordReset()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
            "guard(): `registration()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
            "guard(): `impersonation()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
            "guard(): `idleTimeout()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
            "guard(): `loginLifetime()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
        ])
        ->and($refusals($panel('customers')->socialLogin([SocialProvider::make('github')])->withoutPasswordLogin()))->toContain(
            "guard(): `socialLogin()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
            "guard(): `withoutPasswordLogin()` needs Laravel's session guard, which [customers] isn't. Leave out one of the two.",
        )
        ->and($refusals($panel('visitors')->withoutLogin()))->toBe(['guard(): [visitors] names no `provider` in `config/auth.php`, which finds the user again in a queued job.'])
        ->and($refusals($panel('nobody')->withoutLogin()))->toBe(['guard(): Auth guard [nobody] is not defined.']);
});
