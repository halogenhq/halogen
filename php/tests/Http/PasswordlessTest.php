<?php

declare(strict_types=1);

use Halogen\Tests\Fixtures\Harbour\Sailor;
use Halogen\Tests\HarbourTestCase;
use Illuminate\Support\Facades\Hash;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\User as SocialUser;

use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\delete;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\putJson;
use function Pest\Laravel\travel;

uses(HarbourTestCase::class);

const BEACON_SECRET = 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP';

function comesFromGitHub(): void
{
    Socialite::fake('github', SocialUser::fake(['id' => '1234', 'email' => 'ada@example.com', 'name' => 'Ada'])->setRaw([]));
    get('/beacon/auth/github/callback?code=code&state=state');
}

it('shows the other buttons alone, before the bundle runs too', function () {
    $page = get('/beacon/login')->assertOk();
    propsOf($page, 'AuthLoginProps');

    expect($page->inertiaProps())->not->toHaveKeys(['form'])->not->toHaveKeys(['url'])
        ->and($page->inertiaProps('socialProviders.0.name'))->toBe('github')
        ->and((string) $page->getContent())->toContain('data-halogen-shell="auth" data-halogen-auth-page')->not->toContain('<form');
});

it('takes no password to log in', function () {
    Sailor::join();
    foreach (['post', 'put', 'patch'] as $method) {
        $this->{$method}('/beacon/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertMethodNotAllowed();
    }
    assertGuest();
});

it('takes no password to confirm that it is the user, who logs in again', function () {
    $ada = Sailor::join();
    comesFromGitHub();
    assertAuthenticatedAs($ada);
    get('/beacon')->assertOk();
    travel(4)->hours();

    delete('/beacon/profile')->assertRedirect('/beacon/confirm-password');
    expect(get('/beacon/confirm-password')->assertOk()->inertiaProps('hasPassword'))->toBeFalse();
    foreach (['secret-password', '', null] as $password) {
        postJson('/beacon/confirm-password', ['password' => $password])->assertJsonValidationErrors(['password']);
    }
    delete('/beacon/profile')->assertRedirect('/beacon/confirm-password');

    post('/beacon/logout');
    comesFromGitHub();
    delete('/beacon/profile')->assertRedirect('/beacon/login');
    expect(Sailor::query()->count())->toBe(0);
});

it('confirms with the second factor and never with the password', function () {
    $ada = Sailor::join(with: ['app_authentication_secret' => BEACON_SECRET]);
    comesFromGitHub();
    post('/beacon/multi-factor-authentication/challenge', ['code' => HarbourTestCase::appAuthenticationCode($ada, 'beacon')]);
    travel(4)->hours();

    postJson('/beacon/confirm-password', ['password' => 'secret-password'])->assertJsonValidationErrors(['code']);
    delete('/beacon/profile')->assertRedirect('/beacon/confirm-password');
});

it('neither shows nor saves a new password on the profile', function () {
    $ada = Sailor::join();
    comesFromGitHub();
    $page = get('/beacon/profile')->assertOk();
    propsOf($page, 'PagesShowProps');
    expect($page->inertiaProps('withoutPasswordLogin'))->toBeTrue();

    putJson('/beacon/password', ['current_password' => 'secret-password', 'password' => 'another-password', 'password_confirmation' => 'another-password'])->assertMethodNotAllowed();
    expect(Hash::check('secret-password', (string) $ada->refresh()->password))->toBeTrue();
    expect(get('/harbour/profile')->inertiaProps())->not->toHaveKey('withoutPasswordLogin');
});
