<?php

declare(strict_types=1);

use Halogen\Accounts\ResetPasswordLink;
use Halogen\Accounts\VerifyEmailLink;
use Halogen\Eloquent\Columns;
use Halogen\Events\AccountDeleted;
use Halogen\Events\PasswordChanged;
use Halogen\Events\PasswordConfirmationFailed;
use Halogen\Events\PasswordConfirmed;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Tests\Fixtures\Lounge\Greet;
use Halogen\Tests\Fixtures\Lounge\LoungePanelProvider;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\Fixtures\Lounge\PatronResource;
use Halogen\Tests\Fixtures\Lounge\ProfilePage;
use Halogen\Tests\LoungeTestCase;
use Illuminate\Auth\Events\PasswordReset;
use Illuminate\Auth\Events\PasswordResetLinkSent;
use Illuminate\Auth\Events\Registered;
use Illuminate\Auth\Events\Verified;
use Illuminate\Contracts\Mail\Mailable;
use Illuminate\Contracts\Notifications\Dispatcher;
use Illuminate\Notifications\Messages\MailMessage;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Hash;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Password;
use Illuminate\Support\Facades\Route;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Testing\Fakes\NotificationFake;
use Illuminate\Support\Timebox;
use Illuminate\Support\Uri;
use Illuminate\Testing\TestResponse;
use Mockery\MockInterface;
use Symfony\Component\HttpFoundation\Response;

use function Halogen\Form\field;
use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertDatabaseCount;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\call;
use function Pest\Laravel\delete;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\partialMock;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\putJson;
use function Pest\Laravel\travel;
use function Pest\Laravel\withCookie;

uses(LoungeTestCase::class);

/**
 * @param  array<string, mixed>  $input
 * @return TestResponse<Response>
 */
function visits(string $path, array $input, string $ip = '192.0.2.1'): TestResponse
{
    return call('POST', "/lounge/{$path}", $input, server: ['REMOTE_ADDR' => $ip, 'HTTP_ACCEPT' => 'application/json']);
}

function linkIn(MailMessage|Mailable $mail): string
{
    assert($mail instanceof MailMessage && $mail->actionUrl !== null);

    return $mail->actionUrl;
}

/** @return TestResponse<Response> Of the application's own login, which asks for no password. */
function social(): TestResponse
{
    $ada = Patron::join();
    // The model would hash an empty one.
    Patron::query()->update(['password' => '']);
    Route::middleware('web')->get('/social', fn () => Auth::loginUsingId($ada->id, remember: true) === false ? 'out' : 'in');

    return get('/social')->assertContent('in');
}

describe('a password reset', function () {
    it('answers the same whether an account has the address', function () {
        Notification::fake();
        // A box of one length that nobody leaves early. The time it sleeps depends on the machine.
        partialMock(Timebox::class, function (MockInterface $timebox): void {
            $timebox->shouldReceive('call')->times(4)->with(Mockery::type(Closure::class), 500_000)->passthru();
            $timebox->shouldNotReceive('returnEarly');
        });
        $ada = Patron::join();
        Patron::join('barred@example.com')->forceFill(['role' => 'barred'])->save();

        foreach (['ada@example.com', 'nobody@example.com', 'barred@example.com', 'ada@example.com'] as $at => $email) {
            $answer = call('POST', '/lounge/forgot-password', ['email' => $email], server: ['REMOTE_ADDR' => "192.0.2.{$at}", 'HTTP_REFERER' => 'http://localhost/lounge/forgot-password']);
            $answer->assertRedirect('/lounge/forgot-password')->assertSessionHasNoErrors();
            expect(Session::all())->not->toHaveKey('inertia.flash_data');
        }
        // The broker sends one a minute.
        Notification::assertCount(1);
        Notification::assertSentTo($ada, ResetPasswordLink::class);
    });

    it("sends through the application's own dispatcher", function () {
        app()->instance(Dispatcher::class, $own = new NotificationFake);
        $ada = Patron::join();
        visits('forgot-password', ['email' => 'ada@example.com'])->assertRedirect();

        $own->assertSentTo($ada, ResetPasswordLink::class);
    });

    it('says nothing of a mail that fails', function () {
        Patron::join();
        config(['mail.default' => 'none', 'queue.default' => 'sync']);

        visits('forgot-password', ['email' => 'ada@example.com'])->assertRedirect();
    });

    it('emails a link that sets a password once, and ends what the old one kept', function () {
        Notification::fake();
        Event::fake([PasswordResetLinkSent::class, PasswordReset::class]);
        $ada = Patron::join();
        $ada->setRememberToken('old');
        $ada->save();
        visits('forgot-password', ['email' => 'ada@example.com']);
        $mail = Notification::sent($ada, ResetPasswordLink::class)->sole();
        assert($mail instanceof ResetPasswordLink);
        $url = linkIn($mail->toMail($ada));
        expect($url)->toStartWith("http://localhost/lounge/reset-password/{$mail->token}?email=ada");

        $page = get($url)->assertOk();
        propsOf($page, 'AuthResetPasswordProps');
        expect($page->inertiaProps('isExpired'))->toBeFalse()->and($page->inertiaProps('email'))->toBe('ada@example.com');
        expect($page->inertiaProps('form.components.0'))->toMatchArray(['name' => 'email', 'readOnly' => true, 'required' => false]);

        $input = ['token' => $mail->token, 'email' => 'ada@example.com', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'];
        visits('reset-password', $input)->assertRedirect('/lounge/login');
        $ada->refresh();
        expect(Hash::check('a-new-password', $ada->password))->toBeTrue()->and($ada->getRememberToken())->not->toBe('old');
        assertGuest();
        Event::assertDispatched(PasswordResetLinkSent::class);
        Event::assertDispatched(PasswordReset::class);

        visits('reset-password', $input, '192.0.2.2')->assertJsonValidationErrors(['email' => 'This link has expired. Request a new one.']);
        expect(get($url)->inertiaProps('isExpired'))->toBeTrue();
    });

    it('refuses a link that is over, another\'s, or whose user the panel refuses', function (Closure $change) {
        $ada = Patron::join();
        Patron::join('bob@example.com');
        /** @var array<string, string> $input */
        $input = $change($ada, Password::createToken($ada));

        visits('reset-password', [...$input, 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'])
            ->assertJsonValidationErrors(['email' => 'This link has expired. Request a new one.']);
        expect(Hash::check('secret-password', $ada->refresh()->password))->toBeTrue();
    })->with([
        'over' => [function (Patron $ada, string $token): array {
            travel(61)->minutes();

            return ['token' => $token, 'email' => 'ada@example.com'];
        }],
        'another\'s' => [fn (Patron $ada, string $token): array => ['token' => $token, 'email' => 'bob@example.com']],
        'refused' => [function (Patron $ada, string $token): array {
            $ada->forceFill(['role' => 'barred'])->save();

            return ['token' => $token, 'email' => 'ada@example.com'];
        }],
    ]);

    it('is limited by network and by address', function () {
        foreach (['2001:db8::1', '2001:db8::2'] as $ip) {
            visits('forgot-password', ['email' => 'ada@example.com'], $ip)->assertRedirect();
        }
        visits('forgot-password', ['email' => 'bob@example.com'], '2001:db8::3')->assertJsonValidationErrors('email');
        visits('forgot-password', ['email' => 'bob@example.com'], '2001:db8:1::1')->assertRedirect();

        foreach (['192.0.2.1', '192.0.2.2'] as $ip) {
            visits('reset-password', ['email' => 'ada@example.com', 'token' => 'x', 'password' => 'a-new-password', 'password_confirmation' => 'a-new-password'], $ip);
        }
        visits('reset-password', ['email' => 'ADA@example.com'], '192.0.2.3')->assertJsonValidationErrors(['email' => 'Too many']);
    });
});

describe('a registration', function () {
    it('creates a user, who verifies their address before anything else', function () {
        Notification::fake();
        Event::fake([Registered::class, Verified::class]);
        $page = get('/lounge/register')->assertOk();
        propsOf($page, 'AuthRegisterProps');
        expect(array_column((array) $page->inertiaProps('form.components'), 'name'))->toBe(['name', 'email', 'captcha', 'password', 'password_confirmation']);

        Session::put('kept', 'a guest\'s');
        $session = Session::getId();
        visits('register', ['name' => 'Ada', 'email' => 'ada@example.com', 'role' => 'admin', 'password' => 'secret-password', 'password_confirmation' => 'secret-password'])->assertRedirect('/lounge/verify-email');
        $ada = Patron::query()->sole();
        assertAuthenticatedAs($ada);
        expect(Session::getId())->not->toBe($session)->and(Hash::check('secret-password', $ada->password))->toBeTrue()->and($ada->refresh()->role)->toBe('editor');
        Event::assertDispatched(Registered::class);
        Notification::assertCount(1);

        get('/lounge/patrons')->assertRedirect('/lounge/verify-email');
        getJson('/lounge/patrons')->assertForbidden()->assertJsonPath('message', 'Verify your email address to continue');
        post('/lounge/confirm-password', ['password' => 'secret-password'])->assertRedirect('/lounge/verify-email');
        $prompt = get('/lounge/verify-email')->assertOk();
        propsOf($prompt, 'AuthEmailVerificationPromptProps');
        expect($prompt->inertiaProps('email'))->toBe('ada@example.com');

        $mail = Notification::sent($ada, VerifyEmailLink::class)->sole();
        assert($mail instanceof VerifyEmailLink);
        get(linkIn($mail->toMail($ada)))->assertRedirect('/lounge/patrons');
        expect($ada->refresh()->hasVerifiedEmail())->toBeTrue();
        Event::assertDispatched(Verified::class);
        get('/lounge/patrons')->assertOk();
        get('/lounge/verify-email')->assertRedirect('/lounge');
    });

    it('names what each part of the form refuses', function () {
        visits('register', ['email' => 'nope'])->assertJsonValidationErrors(['name', 'email', 'password']);
        visits('register', ['name' => 'Ada', 'email' => 'ada@example.com', 'captcha' => 'robot', 'password' => 'secret-password', 'password_confirmation' => 'secret-password'])
            ->assertJsonValidationErrors(['captcha' => 'Are you a robot?']);
        visits('register', ['email' => 'bob@example.com'])->assertJsonValidationErrors(['email' => 'Too many']);
        assertDatabaseCount('users', 0);
    });
});

describe('a verification link', function () {
    it('works for the user and the address that it was sent to alone', function (Closure $change) {
        Notification::fake();
        $ada = Patron::join(isVerified: false);
        actingAs($ada);
        post('/lounge/verify-email')->assertRedirect('/lounge/verify-email');
        $mail = Notification::sent($ada, VerifyEmailLink::class)->sole();
        assert($mail instanceof VerifyEmailLink);
        // Shows the toast of the link that was sent.
        get('/lounge/verify-email')->assertOk();

        $url = $change($ada, $mail->url);
        assert(is_string($url));
        get($url)->assertRedirect('/lounge/verify-email')->assertInertiaFlash('toasts.0.title', 'This link no longer works. Send a new one.');
        expect(Patron::query()->whereNotNull('email_verified_at')->exists())->toBeFalse();
    })->with([
        'another user' => [function (Patron $ada, string $url): string {
            Session::flush();
            actingAs(Patron::join('bob@example.com', isVerified: false));

            return $url;
        }],
        'another address' => [function (Patron $ada, string $url): string {
            $ada->forceFill(['email' => 'ada@example.org'])->save();

            return $url;
        }],
        'too late' => [function (Patron $ada, string $url): string {
            travel(61)->minutes();

            return $url;
        }],
        'another signature' => [fn (Patron $ada, string $url): string => (string) Uri::of($url)->withQuery(['expires' => '9999999999'])],
        'no hash' => [fn (Patron $ada, string $url): string => '/lounge/verify-email/verify'],
    ]);

    it('changes nothing when it is opened again', function () {
        Notification::fake();
        Event::fake([Verified::class]);
        $ada = Patron::join(isVerified: false);
        actingAs($ada);
        post('/lounge/verify-email');
        $mail = Notification::sent($ada, VerifyEmailLink::class)->sole();
        assert($mail instanceof VerifyEmailLink);
        expect(rawurldecode($mail->url))->not->toContain($ada->email);

        get($mail->url)->assertRedirect('/lounge');
        get($mail->url)->assertRedirect('/lounge');
        Event::assertDispatchedTimes(Verified::class, 1);
    });

    it('is opened six times a minute at most', function () {
        actingAs(Patron::join(isVerified: false));

        foreach ([302, 302, 302, 302, 302, 302, 429] as $status) {
            get('/lounge/verify-email/verify')->assertStatus($status);
        }
    });

    it('is sent twice a minute at most', function () {
        Notification::fake();
        actingAs(Patron::join(isVerified: false));

        foreach ([302, 302, 429] as $status) {
            post('/lounge/verify-email')->assertStatus($status);
        }
        Notification::assertCount(2);
    });
});

describe('the profile', function () {
    it('leads the user menu, and stays out of the sidebar', function () {
        actingAs(Patron::join());
        $page = get('/lounge/profile')->assertOk();
        propsOf($page, 'PagesShowProps');

        expect($page->inertiaProps('isProfile'))->toBeTrue()
            ->and($page->inertiaProps('accountDeletion'))->toBe(['url' => 'http://localhost/lounge/profile'])
            ->and($page->inertiaProps('panel.userMenu.groups.0.0.url'))->toBe('/lounge/profile')
            ->and((string) json_encode($page->inertiaProps('panel.navigation')))->not->toContain('profile');
    });

    it('takes a new address with the current password, and has it verified', function () {
        Notification::fake();
        $ada = Patron::join();
        actingAs($ada);

        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'new@example.com'])->assertJsonValidationErrors('current_password');
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'new@example.com', 'current_password' => 'wrong'])->assertJsonValidationErrors('current_password');
        expect($ada->refresh()->email)->toBe('ada@example.com');
        patch('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com'])->assertSessionHasNoErrors();
        Notification::assertNothingSent();

        patch('/lounge/profile', ['name' => 'Ada', 'email' => 'new@example.com', 'current_password' => 'secret-password'])->assertRedirect('/lounge/profile');
        Notification::assertSentTo($ada->refresh(), VerifyEmailLink::class);
        get('/lounge/profile')->assertRedirect('/lounge/verify-email');
    });

    it('has a user without a password confirm a new address instead', function () {
        $ada = Patron::join();
        $ada->newQuery()->toBase()->where('id', $ada->id)->update(['password' => '']);
        actingAs($ada->refresh());
        $props = (string) json_encode(get('/lounge/profile')->assertOk()->inertiaProps());
        expect($props)->toContain('"name":"email"')
            ->and($props)->not->toContain('current_password');
        travel(4)->hours();

        patchJson('/lounge/profile', ['name' => 'Ada L.', 'email' => 'new@example.com'], ['Precognition' => 'true'])->assertNoContent();
        foreach ([[], ['current_password' => ''], ['current_password' => 'any']] as $given) {
            patch('/lounge/profile', ['name' => 'Ada L.', 'email' => 'new@example.com', ...$given])->assertRedirect('/lounge/confirm-password');
        }
        expect($ada->refresh()->only('name', 'email'))->toBe(['name' => 'Ada Lovelace', 'email' => 'ada@example.com']);
        patch('/lounge/profile', ['name' => 'Ada L.', 'email' => 'ada@example.com'])->assertRedirect('/lounge/profile');
        expect($ada->refresh()->name)->toBe('Ada L.');
    });

    it('keeps the files that the form uploads', function () {
        $ada = Patron::join();
        actingAs($ada);
        $token = fn (): mixed => post('/lounge/uploads?page=profile&field=avatar', ['file' => sent(png())], ['Accept' => 'application/json'])->assertOk()->json('token');

        $first = $token();
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com', 'avatar' => $first])->assertRedirect();
        $path = (string) $ada->refresh()->avatar;
        expect($path)->toMatch('#^avatars/.+\.png$#')->and($ada->avatar_name)->toBe('cover.png');
        $page = get('/lounge/profile');
        propsOf($page, 'PagesShowProps');
        expect($page->inertiaProps('fileUrls.avatar'))->toHaveKey($path);

        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com', 'avatar' => 'avatars/another.png'])->assertJsonValidationErrors('avatar');
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com', 'avatar' => $path, 'avatar_name' => 'mine.png'])->assertRedirect();
        expect($ada->refresh()->avatar)->toBe($path)->and($ada->avatar_name)->toBe('cover.png');

        ProfilePage::$fails = true;
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com', 'avatar' => $token()])->assertServerError();
        expect(Storage::disk('local')->allFiles('avatars'))->toBe([$path]);
        ProfilePage::$fails = false;
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'ada@example.com', 'avatar' => null])->assertRedirect();
        expect(Storage::disk('local')->allFiles('avatars'))->toBe([])->and($ada->refresh()->avatar_name)->toBeNull();
    });

    it('takes no upload for what is no field of the page', function (string $query) {
        actingAs(Patron::join());

        post("/lounge/uploads?{$query}", ['file' => sent(png())], ['Accept' => 'application/json'])->assertNotFound();
    })->with(['page=profile&field=name', 'page=door&field=avatar', 'page=profile&resource=patrons&field=avatar', 'page=profile&record=1&field=avatar', 'page=nope&field=avatar']);
});

describe('a new password', function () {
    it('takes the current one, and ends the other sessions', function () {
        Event::fake([PasswordChanged::class]);
        $ada = Patron::join();
        $ada->setRememberToken('old');
        $ada->save();
        actingAs($ada);
        get('/lounge/profile');
        $old = Session::get('password_hash_web');
        $session = Session::getId();
        $input = ['password' => 'a-new-password', 'password_confirmation' => 'a-new-password'];

        putJson('/lounge/password', [...$input, 'current_password' => 'wrong'])->assertJsonValidationErrors(['current_password' => 'The password is incorrect.']);
        putJson('/lounge/password', ['current_password' => 'secret-password', 'password' => 'short', 'password_confirmation' => 'short'])->assertJsonValidationErrors('password');
        Event::assertNotDispatched(PasswordChanged::class);
        putJson('/lounge/password', [...$input, 'current_password' => 'secret-password'])->assertRedirect();

        expect(Hash::check('a-new-password', $ada->refresh()->password))->toBeTrue()->and($ada->getRememberToken())->not->toBe('old')->and(Session::getId())->not->toBe($session);
        Event::assertDispatched(PasswordChanged::class);
        get('/lounge/profile')->assertOk();
        // Another device still has the hash that its login left there.
        Session::put('password_hash_web', $old);
        get('/lounge/profile')->assertRedirect('/lounge/login');
    });

    it('is tried five times a minute, with the form\'s current password', function () {
        actingAs(Patron::join());
        $input = ['password' => 'a-new-password', 'password_confirmation' => 'a-new-password'];
        patchJson('/lounge/profile', ['name' => 'Ada', 'email' => 'new@example.com', 'current_password' => 'wrong']);
        foreach (range(2, 5) as $ignored) {
            putJson('/lounge/password', [...$input, 'current_password' => 'wrong'])->assertUnprocessable();
        }
        putJson('/lounge/password', [...$input, 'current_password' => 'secret-password'])->assertTooManyRequests();
    });
});

describe('a password confirmation', function () {
    it('stands before the action, and leads back to it', function () {
        Event::fake([PasswordConfirmed::class, PasswordConfirmationFailed::class]);
        $ada = Patron::join();
        actingAs($ada);
        $list = get('/lounge/patrons')->assertOk();
        expect($list->inertiaProps('resource.table.recordActions.0.requiresPasswordConfirmation'))->toBeTrue()
            ->and($list->inertiaProps('panel.passwordConfirmationUrl'))->toBe('http://localhost/lounge/confirm-password');

        postJson("/lounge/patrons/{$ada->id}/actions/promote")->assertStatus(423)->assertJsonPath('message', 'Confirm your password to continue');
        from('http://localhost/lounge/patrons?search=ada')->post("/lounge/patrons/{$ada->id}/actions/promote")->assertStatus(303)->assertRedirect('/lounge/confirm-password');
        $page = get('/lounge/confirm-password')->assertOk();
        propsOf($page, 'AuthConfirmPasswordProps');
        $back = "http://localhost/lounge/patrons?search=ada&action=promote&record={$ada->id}";
        expect($page->inertiaProps('cancelUrl'))->toBe($back)->and($page->inertiaProps('hasPassword'))->toBeTrue();

        postJson('/lounge/confirm-password', ['password' => 'wrong'])->assertJsonValidationErrors(['password' => 'This password is incorrect']);
        post('/lounge/confirm-password', ['password' => 'secret-password'])->assertRedirect($back);
        Event::assertDispatchedTimes(PasswordConfirmed::class);
        Event::assertDispatchedTimes(PasswordConfirmationFailed::class);
        post("/lounge/patrons/{$ada->id}/actions/promote")->assertInertiaFlash('toasts.0.title', 'Promoted Ada Lovelace.');

        travel(3)->hours();
        postJson("/lounge/patrons/{$ada->id}/actions/promote")->assertStatus(423);
    });

    it('stands before an action of a selection and of a page, after its policy', function () {
        $ada = Patron::join();
        actingAs($ada);
        postJson('/lounge/patrons/bulk-actions/promote-all', ['keys' => [$ada->id]])->assertStatus(423);
        postJson('/lounge/door/actions/greet')->assertStatus(423);
        $ada->forceFill(['role' => 'mute'])->save();
        Auth::forgetGuards();
        actingAs($ada->refresh());
        postJson('/lounge/door/actions/greet')->assertForbidden();
        expect(Greet::$runs)->toBe(0);
    });

    it('is the login of a user without a password', function () {
        social();
        post('/lounge/door/actions/greet')->assertInertiaFlash('toasts.0.title', 'Hello.');

        travel(3)->hours();
        postJson('/lounge/door/actions/greet')->assertStatus(423);
        expect(get('/lounge/confirm-password')->inertiaProps('hasPassword'))->toBeFalse();
    });

    it('goes by the values that a form saves', function (bool $byRole, string $query, array $sent, int $status) {
        app()->instance(PatronResource::class, new class($byRole) extends PatronResource
        {
            public function __construct(private readonly bool $byRole) {}

            public function form(Columns $columns): Form
            {
                return Form::make([
                    TextInput::make($columns->name)->required(),
                    TextInput::make($columns->role)->editableFor('delete'),
                    TextInput::make($columns->input('current_password'))->password()->currentPassword()
                        ->requiredWhen($this->byRole ? field($columns->role)->eq('admin') : field($columns->name)->eq('Admiral')),
                ])->saveButtons([SaveButton::make('commission')->set($columns->name, 'Admiral')]);
            }
        });
        social();
        Patron::query()->update(['role' => 'admin']);
        Auth::forgetGuards();
        $ada = Patron::query()->sole();
        travel(3)->hours();

        patchJson("/lounge/patrons/{$ada->id}{$query}", $sent)->assertStatus($status);
        expect($ada->refresh()->name)->toBe($status === 423 ? 'Ada Lovelace' : $sent['name']);
    })->with([
        'a value that asks for nothing' => [false, '', ['name' => 'Ada'], 302],
        'a value that the user typed' => [false, '', ['name' => 'Admiral'], 423],
        'a value that a button sets' => [false, '?_button=commission', ['name' => 'Ada'], 423],
        'a value that the user may only read' => [true, '', ['name' => 'Ada', 'role' => 'editor'], 423],
    ]);

    it('is no login that a cookie remembered', function () {
        $name = Auth::guard()->getRecallerName();
        withCookie($name, (string) social()->getCookie($name)?->getValue());
        Session::flush();
        Auth::forgetGuards();

        get('/lounge/patrons')->assertOk();
        post('/lounge/door/actions/greet')->assertRedirect('/lounge/confirm-password');
    });

    it('is another user\'s no more', function () {
        actingAs(Patron::join());
        post('/lounge/confirm-password', ['password' => 'secret-password']);
        switchTo(Patron::join('bob@example.com'));

        postJson('/lounge/door/actions/greet')->assertStatus(423);
    });

    it('leads to no page outside the panel', function (string $referrer) {
        actingAs(Patron::join());

        from($referrer)->post('/lounge/door/actions/greet')->assertStatus(303);
        expect(get('/lounge/confirm-password')->inertiaProps('cancelUrl'))->toBe('http://localhost/lounge');
    })->with(['https://evil.example/lounge/x', 'http://localhost/lounges', 'http://localhost/lounge/../shop', 'http://localhost/lounge/%2e%2e/shop', 'http://localhost/lounge\\@evil.example', 'http://localhost.evil.example/lounge']);

    it('is tried five times a minute', function () {
        actingAs(Patron::join());
        foreach (range(1, 5) as $ignored) {
            postJson('/lounge/confirm-password', ['password' => 'wrong'])->assertJsonValidationErrors(['password' => 'incorrect']);
        }
        postJson('/lounge/confirm-password', ['password' => 'secret-password'])->assertJsonValidationErrors(['password' => 'Too many']);
    });
});

describe('an account', function () {
    it('goes with its user\'s word and password', function () {
        Event::fake([AccountDeleted::class]);
        $ada = Patron::join();
        actingAs($ada);
        deleteJson('/lounge/profile')->assertStatus(423);
        from('http://localhost/lounge/profile')->delete('/lounge/profile')->assertStatus(303)->assertRedirect('/lounge/confirm-password');
        post('/lounge/confirm-password', ['password' => 'secret-password'])->assertRedirect('http://localhost/lounge/profile?delete_account=1');
        delete('/lounge/profile')->assertStatus(303)->assertRedirect('/lounge/login')->assertInertiaFlash('toasts.0.status', 'success');

        assertGuest();
        assertDatabaseCount('users', 0);
        expect(LoungePanelProvider::$deleted)->toBe(['ada@example.com']);
        Event::assertDispatched(fn (AccountDeleted $event): bool => $event->actor === $ada->id && $event->panel === 'lounge');
    });

    it('stays where its policy says so, whose reason the profile gives', function () {
        $ada = Patron::join();
        $ada->forceFill(['role' => 'staff'])->save();
        actingAs($ada);

        expect(get('/lounge/profile')->inertiaProps('accountDeletion.denial'))->toBe('An admin closes a staff account.');
        deleteJson('/lounge/profile')->assertForbidden()->assertJsonPath('message', 'An admin closes a staff account.');
        assertDatabaseCount('users', 1);
    });
});

it('boots', function () {
    LoungeTestCase::assertPanelBoots('lounge');
});
