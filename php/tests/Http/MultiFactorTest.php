<?php

declare(strict_types=1);

use Halogen\Accounts\EmailAuthenticationCode;
use Halogen\Accounts\MultiFactor\AppFactor;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\MultiFactorAuthenticatable;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Events\SecondFactorChanged;
use Halogen\Events\SecondFactorFailed;
use Halogen\Testing\FakeAuthenticator;
use Halogen\Testing\FakeMultiFactorAuthenticationProvider;
use Halogen\Tests\Fixtures\Models\User;
use Halogen\Tests\Fixtures\Vault\Keeper;
use Halogen\Tests\Fixtures\Vault\ProfilePage;
use Halogen\Tests\Fixtures\Vault\Riddle;
use Halogen\Tests\VaultTestCase;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Auth\Events\Failed;
use Illuminate\Auth\Events\Login;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Http\UploadedFile;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Crypt;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use Laravel\Passkeys\Contracts\PasskeyUser;
use Laravel\Passkeys\Passkey;
use Laravel\Passkeys\PasskeyAuthenticatable;
use PHPUnit\Framework\ExpectationFailedException;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\call;
use function Pest\Laravel\delete;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\freezeTime;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\putJson;
use function Pest\Laravel\travel;
use function Pest\Laravel\withHeaders;
use function Pest\Laravel\withSession;

uses(VaultTestCase::class);

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function answers(string $path, array $input, string $ip = '192.0.2.1'): TestResponse
{
    return call('POST', "/vault/{$path}", $input, server: ['REMOTE_ADDR' => $ip, 'HTTP_ACCEPT' => 'application/json']);
}

/** @return TestResponse<Response> */
function passesPassword(bool $isRemembered = false): TestResponse
{
    return post('/vault/login', ['email' => 'ada@example.com', 'password' => 'secret-password', 'remember' => $isRemembered]);
}

function appCode(Keeper $keeper): string
{
    return VaultTestCase::appAuthenticationCode($keeper, 'vault');
}

function wrongCode(Keeper $keeper): string
{
    return appCode($keeper) === '000000' ? '111111' : '000000';
}

describe('the challenge at the login', function () {
    it('keeps the user out until their code passes, and logs them in with a session of its own', function () {
        $ada = keeper();
        Event::fake([Login::class, Failed::class]);
        get('/vault/profile')->assertRedirect('/vault/login');

        $before = Session::getId();
        passesPassword()->assertRedirect('/vault/multi-factor-authentication/challenge');
        assertGuest();
        Event::assertNotDispatched(Login::class);
        Event::assertNotDispatched(Failed::class);
        $pending = Session::getId();
        expect($pending)->not->toBe($before);
        get('/vault/profile')->assertRedirect('/vault/login');

        $props = propsOf(get('/vault/multi-factor-authentication/challenge'), 'AuthMultiFactorChallengeProps');
        expect(wire($props))->toMatchArray(['provider' => 'app', 'hasRecovery' => true, 'isLoggedIn' => false, 'resendUrl' => null])
            ->and(json_encode($props))->not->toContain(APP_SECRET)
            ->and(json_encode(Session::all()))->not->toContain((string) $ada->password);

        answers('multi-factor-authentication/challenge', ['code' => wrongCode($ada)])->assertJsonValidationErrors(['code' => 'Wrong or expired code. Try again.']);
        assertGuest();
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'app', 'code' => ' '.appCode($ada).' '])->assertRedirect('/vault/profile');
        assertAuthenticatedAs($ada);
        expect(Session::getId())->not->toBe($pending)->and(Session::has('halogen.multi_factor'))->toBeFalse();
        get('/vault/profile')->assertOk();
        get('/vault/multi-factor-authentication/challenge')->assertRedirect('/vault');
    });

    it('takes a code of the app once, a step off either way at most', function (int $seconds, bool $passes) {
        freezeTime();
        $ada = keeper();
        $code = appCode($ada);
        travel($seconds)->seconds();
        passesPassword();
        $answer = post('/vault/multi-factor-authentication/challenge', ['code' => $code]);
        $passes ? $answer->assertRedirect('/vault') : $answer->assertSessionHasErrors('code');
        if (! $passes) {
            return;
        }
        Auth::logout();
        passesPassword();
        post('/vault/multi-factor-authentication/challenge', ['code' => $code])->assertSessionHasErrors('code');
        assertGuest();
    })->with([[0, true], [30, true], [-30, true], [60, false], [-60, false]]);

    it('is over after ten minutes, once the password changed, and once the factor is off', function (Closure $change) {
        $ada = keeper();
        passesPassword();
        $code = appCode($ada);
        $change($ada);

        post('/vault/multi-factor-authentication/challenge', ['code' => $code])->assertRedirect('/vault/login');
        assertGuest();
        get('/vault/login')->assertOk();
        expect(Session::has('halogen.multi_factor'))->toBeFalse();
        get('/vault/multi-factor-authentication/challenge')->assertRedirect('/vault/login');
    })->with([
        'time' => [fn () => travel(601)->seconds()],
        'password' => [fn (Keeper $ada) => $ada->update(['password' => 'another-password'])],
        'factor' => [fn (Keeper $ada) => $ada->resetMultiFactorAuthentication()],
    ]);

    it('spends a recovery code once', function () {
        $ada = keeper();
        Event::fake([SecondFactorFailed::class]);
        passesPassword();
        post('/vault/multi-factor-authentication/challenge', ['recovery_code' => 'one-recovery-code'])->assertRedirect('/vault');
        assertAuthenticatedAs($ada);
        Auth::logout();
        passesPassword();
        expect(wire(propsOf(get('/vault/multi-factor-authentication/challenge'), 'AuthMultiFactorChallengeProps'))['hasRecovery'])->toBeFalse();
        post('/vault/multi-factor-authentication/challenge', ['recovery_code' => 'one-recovery-code'])
            ->assertSessionHasErrors(['recovery_code' => 'Wrong or used code. Try another one.']);
        Event::assertDispatched(SecondFactorFailed::class, fn (SecondFactorFailed $event): bool => $event->factor === 'recovery_code' && $event->actor === $ada->id);
    });

    it('takes five answers a minute of a user, whatever their network', function () {
        $ada = keeper();
        passesPassword();
        foreach (range(1, 5) as $at) {
            answers('multi-factor-authentication/challenge', ['code' => wrongCode($ada)], "192.0.2.{$at}")->assertUnprocessable();
        }
        answers('multi-factor-authentication/challenge', ['code' => appCode($ada)], '198.51.100.1')->assertTooManyRequests()->assertHeader('Retry-After');
        assertGuest();
    });

    it('asks a user who logged in without it, as a remembered one does', function () {
        $ada = keeper();
        actingAs($ada);

        get('/vault/profile?tab=1')->assertRedirect('/vault/multi-factor-authentication/challenge');
        getJson('/vault/profile')->assertForbidden()->assertJson(['message' => 'Confirm it\'s you to continue']);
        deleteJson('/vault/multi-factor-authentication/app')->assertForbidden();
        $props = propsOf(get('/vault/multi-factor-authentication/challenge'), 'AuthMultiFactorChallengeProps');
        expect(wire($props)['isLoggedIn'])->toBeTrue()->and(Arr::has(wire($props), 'panel.navigation'))->toBeFalse();
        post('/vault/multi-factor-authentication/challenge', ['code' => appCode($ada)])->assertRedirect('/vault/profile?tab=1');
        get('/vault/profile')->assertOk();

        // Another user of the same browser passes their own.
        Session::forget('password_hash_web');
        actingAs(keeper(email: 'bob@example.com'));
        get('/vault/confirm-password')->assertRedirect('/vault/multi-factor-authentication/challenge');
        get('/vault/profile')->assertRedirect('/vault/multi-factor-authentication/challenge');
    });

    it('keeps out a user whom the panel refuses, and refuses a factor that the user lacks', function () {
        $ada = keeper();
        passesPassword();
        answers('multi-factor-authentication/challenge', ['provider' => 'riddle', 'code' => appCode($ada)])->assertUnprocessable();
        answers('multi-factor-authentication/challenge/codes', ['provider' => 'email'])->assertNotFound();
        $ada->forceFill(['role' => 'barred'])->save();
        answers('multi-factor-authentication/challenge', ['code' => appCode($ada)])->assertForbidden();
        assertGuest();
    });
});

describe('codes by email', function () {
    it('go out as the challenge opens, once for each browser, in the user\'s language', function () {
        Notification::fake();
        $ada = Keeper::join(with: ['has_email_authentication' => true, 'locale' => 'vi']);
        passesPassword();
        withHeaders(['Purpose' => 'prefetch'])->get('/vault/multi-factor-authentication/challenge')->assertOk();
        Notification::assertNothingSent();
        withHeaders(['Purpose' => ''])->get('/vault/multi-factor-authentication/challenge');
        $props = wire(propsOf(get('/vault/multi-factor-authentication/challenge'), 'AuthMultiFactorChallengeProps'));
        expect($props['provider'])->toBe('email')->and($props['resendUrl'])->toBe('http://localhost/vault/multi-factor-authentication/challenge/codes');
        Notification::assertSentToTimes($ada, EmailAuthenticationCode::class, 1);
        $sent = Notification::sent($ada, EmailAuthenticationCode::class)->sole();
        assert($sent instanceof EmailAuthenticationCode);
        $mail = $sent->toMail($ada);
        expect($sent->code)->toMatch('/^\d{6}$/')->and($sent->locale)->toBe('vi')->and($sent->expiresInMinutes)->toBe(4)
            ->and(json_encode($mail->introLines))->toContain($sent->code);

        post('/vault/multi-factor-authentication/challenge', ['code' => $sent->code])->assertRedirect('/vault');
        assertAuthenticatedAs($ada);
    });

    it('tell of a later code with a toast at the login, whatever the request accepts, and to a script with the status alone', function () {
        Notification::fake();
        $ada = Keeper::join(with: ['has_email_authentication' => true]);
        passesPassword();
        get('/vault/multi-factor-authentication/challenge');
        answers('multi-factor-authentication/challenge/codes', ['provider' => 'email'])->assertInertiaFlash('toasts.0.title', 'New code sent');
        $sent = Notification::sent($ada, EmailAuthenticationCode::class)->last();
        assert($sent instanceof EmailAuthenticationCode);
        post('/vault/multi-factor-authentication/challenge', ['code' => $sent->code])->assertRedirect('/vault');
        Session::forget('inertia.flash_data');

        travel(1)->hours();
        answers('confirm-password/codes', ['provider' => 'email'])->assertAccepted()->assertContent('');
        expect(Session::has('inertia.flash_data.toasts'))->toBeFalse();
        post('/vault/confirm-password/codes', ['provider' => 'email'])->assertInertiaFlash('toasts.0.title', 'New code sent');
    });

    it('work once, for four minutes, in the browser that asked, and the last one alone', function (Closure $change) {
        Notification::fake();
        $ada = Keeper::join(with: ['has_email_authentication' => true]);
        passesPassword();
        get('/vault/multi-factor-authentication/challenge');
        $sent = Notification::sent($ada, EmailAuthenticationCode::class)->sole();
        assert($sent instanceof EmailAuthenticationCode);
        $change($sent->code);

        post('/vault/multi-factor-authentication/challenge', ['code' => $sent->code])->assertSessionHasErrors('code');
        assertGuest();
    })->with([
        'time' => [fn () => travel(241)->seconds()],
        'another browser' => [function (): void {
            Session::flush();
            Session::regenerate();
            passesPassword();
        }],
        'a later code' => [fn () => post('/vault/multi-factor-authentication/challenge/codes', ['provider' => 'email'])->assertRedirect()],
        'spent' => [function (string $code): void {
            post('/vault/multi-factor-authentication/challenge', ['code' => $code])->assertRedirect('/vault');
            Auth::logout();
            passesPassword();
        }],
    ]);

    it('go out twice a minute', function () {
        Notification::fake();
        $ada = confirmed(Keeper::join());
        foreach ([302, 302, 429] as $status) {
            expect(post('/vault/multi-factor-authentication/email/codes')->getStatusCode())->toBe($status);
        }
        Notification::assertSentToTimes($ada, EmailAuthenticationCode::class, 2);
        EmailAuthenticationCode::toMailUsing(fn (mixed $user, string $code, int $minutes): MailMessage => (new MailMessage)->line(($user instanceof Keeper ? $user->name : '').": {$code} for {$minutes}"));
        $sent = Notification::sent($ada, EmailAuthenticationCode::class)->last();
        assert($sent instanceof EmailAuthenticationCode);
        expect($sent->toMail($ada)->introLines)->toBe(["Ada Lovelace: {$sent->code} for 4"]);
        EmailAuthenticationCode::toMailUsing(null);

        post('/vault/multi-factor-authentication/email', ['code' => $sent->code])->assertRedirect();
        expect($ada->refresh()->has_email_authentication)->toBeTrue();
        delete('/vault/multi-factor-authentication/email');
        expect($ada->refresh()->has_email_authentication)->toBeFalse();
    });
});

describe('setting an app up', function () {
    it('asks who it is, keeps the key encrypted and the recovery codes hashed, and shows both once', function () {
        $ada = Keeper::join();
        actingAs($ada);
        Event::fake([SecondFactorChanged::class]);
        getJson('/vault/multi-factor-authentication/app/create')->assertStatus(423);
        postJson('/vault/multi-factor-authentication/app', ['code' => '123456'])->assertStatus(423);
        withHeaders(['Precognition' => 'true'])->postJson('/vault/multi-factor-authentication/app', ['code' => '123456'])->assertStatus(423);
        withHeaders(['Precognition' => ''])->from('/vault/profile')->post('/vault/confirm-password', ['password' => 'secret-password'])->assertRedirect();

        $created = getJson('/vault/multi-factor-authentication/app/create')->assertOk()->assertHeader('Cache-Control', 'no-store, private');
        $secret = $created->json('secret');
        assert(is_string($secret));
        expect($secret)->toMatch('/^[A-Z2-7]{32}$/')->and($created->json('url'))->toStartWith('otpauth://totp/Laravel:ada%40example.com?secret='.$secret)
            ->and($ada->refresh()->app_authentication_secret)->toBeNull();
        $typed = new Keeper(['app_authentication_secret' => $secret]);
        from('/vault/profile')->post('/vault/multi-factor-authentication/app', ['code' => wrongCode($typed)])->assertSessionHasErrors('code');
        from('/vault/profile')->post('/vault/multi-factor-authentication/app', ['code' => appCode($typed)])->assertRedirect('/vault/profile')->assertSessionHasNoErrors();

        /** @var array<string, string> $row */
        $row = (array) DB::table('users')->where('id', $ada->id)->first();
        $page = pageOf(get('/vault/profile')->assertOk());
        $codes = data_get(wire($page), 'flash.recoveryCodes');
        assert(is_array($codes) && is_string($codes[0]));
        expect($codes)->toHaveCount(8)->and($codes[0])->toMatch('/^[A-Za-z0-9]{10}-[A-Za-z0-9]{10}$/')
            ->and($row['app_authentication_secret'])->not->toContain($secret)
            ->and(Crypt::decryptString($row['app_authentication_secret']))->toBe($secret)
            ->and(json_decode(Crypt::decryptString($row['app_authentication_recovery_codes'])))->toBe(array_map(fn (mixed $code): string => AppFactor::hash(is_string($code) ? $code : ''), $codes))
            ->and(json_encode($ada->refresh()))->not->toContain('app_authentication');
        Event::assertDispatched(SecondFactorChanged::class, fn (SecondFactorChanged $event): bool => $event->factor === 'app' && $event->isEnabled);
        expect(data_get(wire($page), 'props.multiFactorAuthentication.app'))->toBe(['canRegenerateRecoveryCodes' => true, 'codeLength' => 6, 'isEnabled' => true, 'isRecoverable' => true, 'recoveryCodesRemaining' => 8]);
        expect(json_encode(pageOf(get('/vault/profile'))))->not->toContain($codes[0]);
        // The code that turned it on is spent.
        expect($ada->app_authentication_last_step)->not->toBeNull();
        getJson('/vault/multi-factor-authentication/app/create')->assertConflict();
        postJson('/vault/multi-factor-authentication/app', ['code' => appCode($typed)])->assertConflict();
    });

    it('forgets a key after ten minutes and in another browser', function (Closure $change) {
        confirmed(Keeper::join());
        $secret = getJson('/vault/multi-factor-authentication/app/create')->json('secret');
        $change();
        postJson('/vault/multi-factor-authentication/app', ['code' => appCode(new Keeper(['app_authentication_secret' => $secret]))])
            ->assertJsonValidationErrors(['code' => 'This setup key has expired. Start again.']);
    })->with([[fn () => travel(601)->seconds()], [fn () => Session::regenerateToken()]]);

    it('replaces the recovery codes, and turns off with them', function () {
        $ada = confirmed(keeper());
        post('/vault/multi-factor-authentication/app/recovery-codes')->assertRedirect();
        expect($ada->refresh()->app_authentication_recovery_codes)->toHaveCount(8)->and(json_encode($ada->app_authentication_recovery_codes))->not->toContain(AppFactor::hash('one-recovery-code'));
        delete('/vault/multi-factor-authentication/app')->assertRedirect();
        expect($ada->refresh()->app_authentication_secret)->toBeNull()->and($ada->app_authentication_recovery_codes)->toBeNull();
        post('/vault/multi-factor-authentication/app/recovery-codes')->assertForbidden();
    });
});

describe('a confirmation', function () {
    it("isn't the application's own login of who has a second factor and no password", function () {
        $ada = keeper();
        Keeper::query()->update(['password' => '']);
        Route::middleware('web')->get('/social', fn () => Auth::loginUsingId($ada->id) === false ? 'out' : 'in');
        get('/social')->assertContent('in');
        withSession(SecondFactorSession::passed('web', $ada->refresh()));

        deleteJson('/vault/multi-factor-authentication/app')->assertStatus(423);
    });

    it('asks for the second factor of who has one, and refuses their password', function () {
        $ada = keeper();
        actsAs($ada);
        $props = wire(propsOf(get('/vault/confirm-password'), 'AuthConfirmPasswordProps'));
        expect($props)->toMatchArray(['provider' => 'app', 'hasPassword' => true, 'hasRecovery' => true]);
        answers('confirm-password', ['password' => 'secret-password'])->assertJsonValidationErrors('code')->assertJsonMissingValidationErrors('password');
        deleteJson('/vault/multi-factor-authentication/app')->assertStatus(423);
        answers('confirm-password', ['code' => appCode($ada)])->assertCreated();
        deleteJson('/vault/multi-factor-authentication/app')->assertRedirect();
    });

    it('answers a script without a body, and leads an Inertia visit to a page though it accepts JSON', function () {
        $ada = keeper();
        actsAs($ada);
        $visit = ['X-Inertia' => 'true'];
        deleteJson('/vault/multi-factor-authentication/app', [], $visit)->assertRedirect('/vault/confirm-password');
        answers('confirm-password', ['recovery_code' => ''])->assertJsonValidationErrors('recovery_code')->assertJsonMissingValidationErrors('code');
        answers('confirm-password', ['code' => appCode($ada)])->assertCreated()->assertContent('');
        travel(31)->seconds();
        postJson('/vault/confirm-password', ['code' => appCode($ada)], $visit)->assertRedirect();
    });

    it('stands on the login of a user who has nothing else to show', function () {
        $ada = Keeper::join(with: ['password' => '']);
        DB::table('users')->update(['password' => '']);
        actingAs($ada->refresh());
        getJson('/vault/multi-factor-authentication/app/create')->assertStatus(423);
        Session::put('halogen.logged_in.web', ['user' => "web:{$ada->id}", 'at' => now()->getTimestamp()]);
        getJson('/vault/multi-factor-authentication/app/create')->assertOk();
        travel(4)->hours();
        getJson('/vault/multi-factor-authentication/app/create')->assertStatus(423);
    });
});

describe('a panel that requires a second factor', function () {
    it('sends who has none to set one up, from their login alone, and on to where they went', function () {
        $ada = Keeper::join(with: ['role' => 'admin']);
        get('/vault/profile');
        passesPassword()->assertRedirect('/vault/profile');
        get('/vault/profile')->assertRedirect('/vault/multi-factor-authentication/set-up');
        getJson('/vault/profile')->assertForbidden()->assertJson(['message' => 'Set up two-factor authentication to continue']);
        $props = wire(propsOf(get('/vault/multi-factor-authentication/set-up'), 'AuthSetUpRequiredMultiFactorAuthenticationProps'));
        expect(data_get($props, 'multiFactorAuthentication.isRequired'))->toBeTrue()->and($props['continueUrl'])->toBeNull()->and(Arr::has($props, 'panel.navigation'))->toBeFalse();

        $secret = getJson('/vault/multi-factor-authentication/app/create')->assertOk()->json('secret');
        from('/vault/multi-factor-authentication/set-up')->post('/vault/multi-factor-authentication/app', ['code' => appCode(new Keeper(['app_authentication_secret' => $secret]))])
            ->assertRedirect('/vault/multi-factor-authentication/set-up');
        foreach ([1, 2] as $_) {
            expect(wire(propsOf(get('/vault/multi-factor-authentication/set-up'), 'AuthSetUpRequiredMultiFactorAuthenticationProps'))['continueUrl'])->toBe('http://localhost/vault/profile');
        }
        get('/vault/profile')->assertOk();
        // From here on, a change asks for the factor.
        deleteJson('/vault/multi-factor-authentication/app')->assertStatus(423);
        expect($ada->refresh()->app_authentication_secret)->not->toBeNull();
    });

    it('asks a login of long ago for the password first', function () {
        Keeper::join(with: ['role' => 'admin']);
        passesPassword();
        travel(4)->hours();
        getJson('/vault/multi-factor-authentication/app/create')->assertStatus(423);
    });
});

describe('whoever has not finished with the second factor', function () {
    dataset('unfinished', [
        'a login that has not passed the challenge' => [fn () => actingAs(keeper()), 'Enter the code of your second factor'],
        'a user who has to set one up' => [fn () => actingAs(Keeper::join(with: ['role' => 'admin'])), 'Set up two-factor authentication to continue'],
    ]);

    it('sends no file', function (Closure $logIn) {
        $logIn();
        postJson('/vault/uploads?resource=profile&field=name', ['file' => UploadedFile::fake()->image('key.png')])->assertForbidden()->assertJsonMissingPath('token');
        Session::invalidate();
        actsAs(keeper(email: 'grace@example.com'));
        postJson('/vault/uploads?resource=profile&field=name')->assertNotFound();
    })->with('unfinished');

    it('listens to no channel', function (Closure $logIn) {
        $logIn();
        postJson('/vault/broadcasting/auth', ['channel_name' => 'private-halogen-user.'.Auth::id(), 'socket_id' => '1.2'])->assertForbidden()->assertJsonMissingPath('auth');
        Session::invalidate();
        actsAs($grace = keeper(email: 'grace@example.com'));
        postJson('/vault/broadcasting/auth', ['channel_name' => 'private-halogen-user.'.$grace->id, 'socket_id' => '1.2'])->assertOk()->assertJsonStructure(['auth']);
    })->with('unfinished');

    it('reaches no route of the application\'s own', function (Closure $logIn) {
        $logIn();
        getJson('/vault/keys.csv')->assertForbidden();
        get('/vault/keys.csv')->assertRedirectContains('/vault/multi-factor-authentication/');
        Session::invalidate();
        actsAs(keeper(email: 'grace@example.com'));
        get('/vault/keys.csv')->assertOk()->assertContent('key');
    })->with('unfinished');

    it('has no job go on while the panel waits for its set-up', function () {
        $ada = Keeper::join(with: ['role' => 'admin']);
        $run = fn (): mixed => app(PanelSession::class)->resume(new Origin('vault', $ada->id, ProfilePage::class, null, null, null, null, null, 'en', 'UTC'), fn (): string => 'ran');

        expect($run)->toThrow(AuthorizationException::class);
        $ada->forceFill(['app_authentication_secret' => APP_SECRET])->save();
        expect($run())->toBe('ran');
        // A role without the ability needs none.
        $ada->forceFill(['app_authentication_secret' => null, 'role' => 'reader'])->save();
        expect($run())->toBe('ran');
    });
});

describe('a provider of the application\'s own', function () {
    it('is set up by its actions, which ask for a confirmation, and asked for at the login', function () {
        $ada = Keeper::join();
        actingAs($ada);
        $state = data_get(wire(propsOf(get('/vault/profile'), 'PagesShowProps')), 'multiFactorAuthentication.providers.0');
        expect($state)->toMatchArray(['id' => 'riddle', 'label' => 'Riddle', 'isEnabled' => false])
            ->and(data_get($state, 'actions.0'))->toMatchArray(['name' => 'learn-riddle', 'requiresPasswordConfirmation' => true]);
        postJson('/vault/multi-factor-authentication/riddle/actions/learn-riddle')->assertStatus(423);
        confirmed($ada);
        from('/vault/profile')->post('/vault/multi-factor-authentication/riddle/actions/learn-riddle')->assertRedirect('/vault/profile');
        Auth::logout();
        passesPassword()->assertRedirect('/vault/multi-factor-authentication/challenge');
        expect(wire(propsOf(get('/vault/multi-factor-authentication/challenge'), 'AuthMultiFactorChallengeProps'))['providers'])->toBe([['id' => 'riddle', 'input' => ['type' => 'code', 'length' => 4], 'label' => 'Riddle']]);
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'riddle', 'code' => 'wolf'])->assertRedirect('/vault');
    });
});

it('answers for a provider with a fake', function () {
    /** @var VaultTestCase $this */
    app()->instance(Riddle::class, $fake = new FakeMultiFactorAuthenticationProvider('riddle', code: '2468'));
    $ada = Keeper::join();
    $fake->enable($ada)->assertNothingPrepared();

    passesPassword()->assertRedirect('/vault/multi-factor-authentication/challenge');
    get('/vault/multi-factor-authentication/challenge')->assertOk();
    $fake->assertPreparedFor($ada);
    expect(fn () => $fake->assertVerifiedFor($ada))->toThrow(ExpectationFailedException::class);
    post('/vault/multi-factor-authentication/challenge', ['provider' => 'riddle', 'code' => '0000'])->assertSessionHasErrors('code');
    post('/vault/multi-factor-authentication/challenge', ['provider' => 'riddle', 'code' => '2468'])->assertRedirect('/vault');
    $fake->assertVerifiedFor($ada);
});

it('has a user confirm their password before the test', function () {
    /** @var VaultTestCase $this */
    actingAs($ada = Keeper::join());
    postJson('/vault/multi-factor-authentication/riddle/actions/learn-riddle')->assertStatus(423);
    $this->withPasswordConfirmed($ada)->post('/vault/multi-factor-authentication/riddle/actions/learn-riddle', [], ['Referer' => 'http://localhost/vault/profile'])->assertRedirect('/vault/profile');
});

describe('passkeys', function () {
    function enrolled(FakeAuthenticator $laptop, ?Keeper $ada = null): Keeper
    {
        $ada = confirmed($ada ?? Keeper::join());
        $options = (string) getJson('/vault/multi-factor-authentication/passkeys/create')->assertOk()->getContent();
        postJson('/vault/multi-factor-authentication/passkeys', ['name' => 'Work laptop', 'credential' => $laptop->create($options)])->assertRedirect();

        return $ada->refresh();
    }

    function challengeOptions(): string
    {
        return (string) json_encode(wire(propsOf(get('/vault/multi-factor-authentication/challenge?provider=passkey'), 'AuthMultiFactorChallengeProps'))['passkeyOptions']);
    }

    it('are listed by name and removed by their ID', function () {
        $ada = enrolled(new FakeAuthenticator);
        $id = bin2hex('halogen-fake-authenticator');
        $state = data_get(wire(propsOf(get('/vault/profile'), 'PagesShowProps')), 'multiFactorAuthentication.passkeys');
        assert(is_array($state) && is_array($state[0]));
        expect($state)->toHaveCount(1)->and($state[0])->toMatchArray(['id' => $id, 'name' => 'Work laptop'])->and(array_keys($state[0]))->toBe(['createdAt', 'id', 'name']);
        expect(getJson('/vault/multi-factor-authentication/passkeys/create')->json('publicKey.excludeCredentials.0.id'))->not->toBeNull();
        deleteJson('/vault/multi-factor-authentication/passkeys/abc')->assertNotFound();
        deleteJson("/vault/multi-factor-authentication/passkeys/{$id}")->assertRedirect();
        expect($ada->refresh()->halogen_passkeys)->toBeNull();
    });

    it('leave the relation of Laravel\'s own passkeys its name', function () {
        $ada = new class extends User implements PasskeyUser
        {
            use MultiFactorAuthenticatable, PasskeyAuthenticatable;
        };
        $ada->setRelation('passkeys', $keys = new Collection([new Passkey(['name' => 'Phone'])]));

        expect($ada->passkeys)->toBe($keys)->and($ada->getHidden())->not->toContain('passkeys');
    });

    it('register once, for one user', function () {
        enrolled($laptop = new FakeAuthenticator);
        $options = (string) getJson('/vault/multi-factor-authentication/passkeys/create')->getContent();
        postJson('/vault/multi-factor-authentication/passkeys', ['name' => 'Again', 'credential' => $laptop->create($options)])->assertJsonValidationErrors('credential');
        Session::invalidate();
        confirmed(Keeper::join('bob@example.com'));
        $options = (string) getJson('/vault/multi-factor-authentication/passkeys/create')->getContent();
        postJson('/vault/multi-factor-authentication/passkeys', ['name' => 'Bob', 'credential' => $laptop->create($options)])->assertJsonValidationErrors('credential');
    });

    it('refuse a registration that doesn\'t answer the ceremony', function (Closure $change) {
        $ada = confirmed(Keeper::join());
        $laptop = new FakeAuthenticator;
        $options = (string) getJson('/vault/multi-factor-authentication/passkeys/create')->getContent();
        $credential = $change($laptop, $options);
        postJson('/vault/multi-factor-authentication/passkeys', ['name' => 'Laptop', 'credential' => $credential])->assertJsonValidationErrors(['credential' => 'Couldn\'t check this passkey. Try again.']);
        expect($ada->refresh()->halogen_passkeys)->toBeNull();
    })->with('answers to another ceremony');

    it('pass the challenge once', function () {
        enrolled($laptop = new FakeAuthenticator);
        Auth::logout();
        passesPassword()->assertRedirect('/vault/multi-factor-authentication/challenge');
        $credential = $laptop->get(challengeOptions());
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $credential])->assertRedirect('/vault');
        Auth::logout();
        passesPassword();
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $credential])->assertSessionHasErrors('code');
        challengeOptions();
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $credential])->assertSessionHasErrors('code');
        assertGuest();
    });

    it('refuse an answer to another ceremony at the challenge, which that ends', function (Closure $change) {
        enrolled($laptop = new FakeAuthenticator);
        Auth::logout();
        passesPassword();
        $options = challengeOptions();
        $credential = $change($laptop, $options, 'get');
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $credential])->assertSessionHasErrors('code');
        assertGuest();
        [$laptop->origin, $laptop->relyingParty, $laptop->isUserVerified] = [null, null, true];
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $laptop->get($options)])->assertSessionHasErrors('code');
        assertGuest();
    })->with('answers to another ceremony');

    it('refuse a copied device, whose counter stands still', function () {
        enrolled($laptop = new FakeAuthenticator);
        $laptop->counter = 6;
        Auth::logout();
        passesPassword();
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $laptop->get(challengeOptions())])->assertRedirect('/vault');
        Auth::logout();
        passesPassword();
        $laptop->counter = 6;
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'passkey', 'code' => $laptop->get(challengeOptions())])->assertSessionHasErrors('code');
    });

    it('log their user in from the login page, past the second factor', function () {
        $ada = enrolled($laptop = new FakeAuthenticator, keeper());
        Auth::logout();
        Session::invalidate();
        get('/vault/profile');
        expect(wire(propsOf(get('/vault/login'), 'AuthLoginProps'))['passkeyLoginUrl'])->toBe('http://localhost/vault/login/passkey');
        $options = getJson('/vault/login/passkey')->assertOk()->assertHeader('Cache-Control', 'no-store, private');
        expect($options->json('mediation'))->toBe('conditional')->and($options->json('publicKey.rpId'))->toBe('localhost')->and($options->json('publicKey.allowCredentials') ?? [])->toBe([]);
        $credential = $laptop->get((string) $options->getContent());
        $session = Session::getId();
        post('/vault/login/passkey', ['credential' => $credential])->assertRedirect('/vault/profile');
        assertAuthenticatedAs($ada);
        expect(Session::getId())->not->toBe($session)->and($ada->refresh()->halogen_passkeys)->not->toBeNull();
        get('/vault/profile')->assertOk();
        expect(data_get(wire(propsOf(get('/vault/profile'), 'PagesShowProps')), 'multiFactorAuthentication.passkeys.0'))->toHaveKey('lastUsedAt');

        Auth::logout();
        post('/vault/login/passkey', ['credential' => $credential])->assertSessionHasErrors(['credential' => 'This passkey couldn\'t log you in. Try again.']);
    });

    it('log in nobody whom the panel refuses, whose passkey is gone or whose handle isn\'t theirs', function (Closure $change) {
        $ada = enrolled($laptop = new FakeAuthenticator);
        Auth::logout();
        $options = (string) getJson('/vault/login/passkey')->getContent();
        Event::fake([Failed::class]);
        $credential = $change($ada, $laptop, $options);
        post('/vault/login/passkey', ['credential' => $credential])->assertSessionHasErrors(['credential' => 'This passkey couldn\'t log you in. Try again.']);
        assertGuest();
        Event::assertDispatched(Failed::class);
    })->with([
        'refused' => [function (Keeper $ada, FakeAuthenticator $laptop, string $options): string {
            $ada->forceFill(['role' => 'barred'])->save();

            return $laptop->get($options);
        }],
        'gone' => [function (Keeper $ada, FakeAuthenticator $laptop, string $options): string {
            $ada->resetMultiFactorAuthentication();

            return $laptop->get($options);
        }],
        'no handle' => [function (Keeper $ada, FakeAuthenticator $laptop, string $options): string {
            /** @var array{response: array<string, string>} $credential */
            $credential = json_decode($laptop->get($options), true);
            unset($credential['response']['userHandle']);

            return (string) json_encode($credential);
        }],
        'nonsense' => [fn (): string => '[1, "\u0000"]'],
    ]);

    it('count failed logins against the network', function () {
        foreach (range(1, 5) as $_) {
            answers('login/passkey', ['credential' => '{}'])->assertJsonValidationErrors(['credential' => 'This passkey couldn\'t log you in. Try again.']);
        }
        expect(answers('login/passkey', ['credential' => '{}'])->json('errors.credential.0'))->toStartWith('Too many attempts.');
        expect(answers('login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->json('errors.email.0'))->toStartWith('Too many attempts.');
        answers('login/passkey', ['credential' => '{}'], '198.51.100.1')->assertJsonValidationErrors(['credential' => 'This passkey couldn\'t log you in. Try again.']);
    });

    it('are managed where the password managers are told', function () {
        getJson('/.well-known/passkey-endpoints')->assertExactJson(['enroll' => 'http://localhost/vault/profile', 'manage' => 'http://localhost/vault/profile']);
    });
});

dataset('answers to another ceremony', [
    'another origin' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        $laptop->origin = 'https://evil.example';

        return $with === 'create' ? $laptop->create($options) : $laptop->get($options);
    }],
    'another port' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        $laptop->origin = 'http://localhost:8080';

        return $with === 'create' ? $laptop->create($options) : $laptop->get($options);
    }],
    'another domain' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        $laptop->relyingParty = 'evil.example';

        return $with === 'create' ? $laptop->create($options) : $laptop->get($options);
    }],
    'an unverified user' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        $laptop->isUserVerified = false;

        return $with === 'create' ? $laptop->create($options) : $laptop->get($options);
    }],
    'another challenge' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        /** @var array{publicKey: array<string, mixed>} $other */
        $other = json_decode($options, true);
        $other['publicKey']['challenge'] = 'AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA';

        return $with === 'create' ? $laptop->create((string) json_encode($other)) : $laptop->get((string) json_encode($other));
    }],
    'the other ceremony' => [fn (FakeAuthenticator $laptop, string $options, string $with = 'create'): string => $with === 'create' ? $laptop->get($options) : $laptop->create($options)],
    'a mangled answer' => [function (FakeAuthenticator $laptop, string $options, string $with = 'create'): string {
        /** @var array{response: array<string, string>} $credential */
        $credential = json_decode($with === 'create' ? $laptop->create($options) : $laptop->get($options), true);
        $part = $with === 'create' ? 'attestationObject' : 'signature';
        $credential['response'][$part] = substr($credential['response'][$part], 0, 40);

        return (string) json_encode($credential);
    }],
]);

it('logs who came in and who left, with the address that they came from', function () {
    $keeper = Keeper::join('ada@example.com');
    passesPassword()->assertSessionHasNoErrors();
    post('/vault/logout');
    post('/vault/login', ['email' => 'ada@example.com', 'password' => 'wrong']);

    expect(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->user_id, $entry->changes])->all())->toEqual([
        ['logged_in', (string) $keeper->id, [['field' => 'ip', 'old' => null, 'new' => '127.0.0.1']]],
        ['logged_out', (string) $keeper->id, []],
    ]);
});

it('logs the first wrong answer to the second step of a login', function () {
    $ada = keeper();
    foreach (range(1, 2) as $_) {
        passesPassword();
        post('/vault/multi-factor-authentication/challenge', ['provider' => 'app', 'code' => wrongCode($ada)])->assertSessionHasErrors('code');
        post('/vault/multi-factor-authentication/challenge', ['recovery_code' => 'another-code'])->assertSessionHasErrors('recovery_code');
    }

    $entry = ['second_factor_failed', (string) $ada->id, [['field' => 'factor', 'old' => null, 'new' => 'app'], ['field' => 'ip', 'old' => null, 'new' => '127.0.0.1']]];
    expect(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->user_id, $entry->changes])->all())->toEqual([$entry, $entry]);
});

it('logs what a user changes of their own way in, and none of its secrets', function () {
    $log = Log::spy();
    $ada = Keeper::join();
    actingAs($ada);
    post('/vault/confirm-password', ['password' => 'secret-password']);
    $secret = getJson('/vault/multi-factor-authentication/app/create')->json('secret');
    post('/vault/multi-factor-authentication/app', ['code' => appCode(new Keeper(['app_authentication_secret' => $secret]))])->assertSessionHasNoErrors();
    post('/vault/multi-factor-authentication/app/recovery-codes')->assertRedirect();
    putJson('/vault/password', ['current_password' => 'secret-password', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'])->assertRedirect();
    delete('/vault/multi-factor-authentication/app')->assertRedirect();
    $ip = ['field' => 'ip', 'old' => null, 'new' => '127.0.0.1'];
    $app = ['field' => 'factor', 'old' => null, 'new' => 'app'];

    expect(ActivityLogEntry::query()->orderBy('id')->get()->map(fn (ActivityLogEntry $entry): array => [$entry->event, $entry->user_id, $entry->changes])->all())->toEqual([
        ['second_factor_enabled', (string) $ada->id, [$app, $ip]],
        ['recovery_codes_regenerated', (string) $ada->id, [$ip]],
        ['password_changed', (string) $ada->id, [$ip]],
        ['second_factor_disabled', (string) $ada->id, [$app, $ip]],
    ]);
    $log->shouldHaveReceived('info')->with('Panel recovery codes regenerated', ['panel' => 'vault', 'actor' => $ada->id, 'ip' => '127.0.0.1']);
});

it('holds the session for a factor that may ask who it is first, and comes back to the page after it', function () {
    actingAs(Keeper::join());
    getJson('/vault/multi-factor-authentication/app/create', ['Referer' => 'http://localhost/vault/profile'])->assertStatus(423)->assertHeaderMissing('Retry-After');
    expect(session('halogen.password_confirmation_return'))->toBe('http://localhost/vault/profile');
    post('/vault/confirm-password', ['password' => 'secret-password'])->assertRedirect('/vault/profile');

    holdSession();
    getJson('/vault/multi-factor-authentication/app/create')->assertStatus(423)->assertHeader('Retry-After', '1');
    getJson('/vault/multi-factor-authentication/passkeys/create')->assertStatus(423)->assertHeader('Retry-After', '1');
    get('/vault/multi-factor-authentication/challenge')->assertStatus(423)->assertHeader('Retry-After', '1');
});

it('starts a passkey login beside another request of the session, and holds the session to finish it', function () {
    holdSession();

    getJson('/vault/login/passkey')->assertOk();
    post('/vault/login/passkey', ['credential' => '{}'])->assertStatus(423)->assertHeader('Retry-After', '1');
});
