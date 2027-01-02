<?php

declare(strict_types=1);

use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\PanelDefinition;
use Halogen\Testing\FakeAuthenticator;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Halogen\Tests\FortifyTestCase;
use Illuminate\Auth\Events\Login;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Laravel\Fortify\Contracts\RedirectsIfTwoFactorAuthenticatable;
use Laravel\Fortify\Events\TwoFactorAuthenticationChallenged;
use Laravel\Fortify\Fortify;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(FortifyTestCase::class);

/** @param array<string, mixed> $with */
function fortified(array $with = []): Keeper
{
    $keeper = Keeper::join();
    $keeper->forceFill(['two_factor_secret' => encrypt('secret'), 'two_factor_recovery_codes' => encrypt((string) json_encode(['recovery-code'])), 'two_factor_confirmed_at' => now(), ...$with])->save();

    return $keeper->refresh();
}

/**
 * @param  array<string, string>  $headers
 * @return TestResponse<Response>
 */
function sendsPassword(array $headers = [], bool $isRemembered = false): TestResponse
{
    return post('/vault/login', ['email' => 'ada@example.com', 'password' => 'secret-password', 'remember' => $isRemembered], $headers);
}

it('sends a user of Fortify\'s two-factor authentication to its challenge, which leads back to the page that they asked for', function () {
    $ada = fortified();
    get('/vault/profile')->assertRedirect('/vault/login');
    Event::fake([Login::class, TwoFactorAuthenticationChallenged::class]);

    sendsPassword()->assertRedirect('/two-factor-challenge');
    assertGuest();
    Event::assertNotDispatched(Login::class);
    Event::assertDispatchedOnce(TwoFactorAuthenticationChallenged::class);
    get('/vault/profile')->assertRedirect('/vault/login');

    get('/two-factor-challenge')->assertSee('The code of the application');
    post('/two-factor-challenge', ['recovery_code' => 'recovery-code'])->assertRedirect('/vault/profile')->assertCookieMissing(Auth::guard('web')->getRecallerName());
    assertAuthenticatedAs($ada);
    get('/vault/profile')->assertOk();
});

it('leaves the panel for the challenge, and has it remember the login', function () {
    fortified();

    sendsPassword(['X-Inertia' => 'true'], isRemembered: true)->assertConflict()->assertHeader('X-Inertia-Location', 'http://localhost/two-factor-challenge');

    post('/two-factor-challenge', ['recovery_code' => 'recovery-code'])->assertRedirect('/vault')->assertCookie(Auth::guard('web')->getRecallerName());
});

it('sends no one from the challenge to a page outside the panel', function () {
    fortified();
    Session::put('url.intended', 'http://localhost/shop');

    sendsPassword()->assertRedirect('/two-factor-challenge');

    post('/two-factor-challenge', ['recovery_code' => 'recovery-code'])->assertRedirect('/vault');
});

it('asks for the panel\'s own factor alone from a user who has both', function () {
    fortified(['app_authentication_secret' => 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP', 'app_authentication_recovery_codes' => [AppFactor::hash('one-recovery-code')]]);

    sendsPassword()->assertRedirect('/vault/multi-factor-authentication/challenge');

    post('/vault/multi-factor-authentication/challenge', ['recovery_code' => 'one-recovery-code'])->assertRedirect('/vault');
    get('/vault/profile')->assertOk();
});

it('asks a user who logs in with a passkey for nothing more', function () {
    $ada = fortified();
    actingAs($ada);
    Session::put('halogen.password_confirmed', ['user' => 'web:'.$ada->id, 'at' => now()->getTimestamp()]);
    $laptop = new FakeAuthenticator;
    $created = $laptop->create((string) getJson('/vault/multi-factor-authentication/passkeys/create')->getContent());
    postJson('/vault/multi-factor-authentication/passkeys', ['name' => 'Laptop', 'credential' => $created])->assertRedirect();
    Auth::logout();
    Session::invalidate();

    $credential = $laptop->get((string) getJson('/vault/login/passkey')->getContent());
    post('/vault/login/passkey', ['credential' => $credential])->assertRedirect('/vault');

    assertAuthenticatedAs($ada);
});

it('has a user set up the factor that the panel requires after Fortify\'s', function () {
    fortified(['role' => 'admin']);
    sendsPassword()->assertRedirect('/two-factor-challenge');
    post('/two-factor-challenge', ['recovery_code' => 'recovery-code'])->assertRedirect('/vault');

    get('/vault/profile')->assertRedirect('/vault/multi-factor-authentication/set-up');
});

it('logs in a user whom Fortify asks for no code', function (Closure $change) {
    $change(fortified());

    sendsPassword()->assertRedirect('/vault');

    assertAuthenticatedAs(Keeper::query()->sole());
})->with([
    'an unconfirmed secret' => [fn (Keeper $ada) => $ada->forceFill(['two_factor_confirmed_at' => null])->save()],
    'the feature off' => [fn () => config(['fortify.features' => []])],
    'another guard' => [fn () => config(['fortify.guard' => 'members'])],
    'an action of the host\'s that lets them pass' => [fn () => Fortify::redirectUserForTwoFactorAuthenticationUsing(TrustedOffice::class)],
]);

it('refuses a wrong password before any challenge', function () {
    fortified();

    post('/vault/login', ['email' => 'ada@example.com', 'password' => 'wrong'])->assertSessionHasErrors('email');

    get('/two-factor-challenge')->assertRedirect();
    assertGuest();
});

/** As on a page of the application's, which no panel serves. */
function logsInElsewhere(string $email = 'ada@example.com'): void
{
    app()->forgetInstance(PanelDefinition::class);
    post('/login', ['email' => $email, 'password' => 'secret-password'])->assertRedirect();
}

/** @return list<?string> */
function loggedIn(): array
{
    return array_values(ActivityLogEntry::query()->where('event', 'logged_in')->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): ?string => $entry->user_id)->all());
}

it('logs a login on Fortify\'s page once the user opens the panel', function () {
    $ada = Keeper::join();
    logsInElsewhere();
    expect(loggedIn())->toBe([]);

    get('/vault/profile')->assertOk();
    get('/vault/profile')->assertOk();
    expect(loggedIn())->toBe([(string) $ada->id]);

    post('/logout');
    logsInElsewhere();
    get('/vault/profile')->assertOk();
    expect(loggedIn())->toBe([(string) $ada->id, (string) $ada->id]);
});

it('logs no login elsewhere of a user whom the panel refuses or a test acts as', function () {
    Keeper::join(with: ['role' => 'barred']);
    logsInElsewhere();
    get('/vault/profile')->assertForbidden();
    Session::invalidate();
    Auth::forgetGuards();
    actingAs(Keeper::join('eve@example.com'));
    get('/vault/profile')->assertOk();

    expect(loggedIn())->toBe([]);
});

final class TrustedOffice implements RedirectsIfTwoFactorAuthenticatable
{
    public function handle($request, $next)
    {
        return $next($request);
    }
}
