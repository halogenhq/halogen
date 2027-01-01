<?php

declare(strict_types=1);

use GuzzleHttp\Handler\MockHandler;
use GuzzleHttp\HandlerStack;
use GuzzleHttp\Psr7\Response as Reply;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Accounts\EmailChangeNotice;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Accounts\ResetPasswordLink;
use Halogen\Accounts\SocialAccount;
use Halogen\Action\ImpersonateAction;
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Eloquent\Columns;
use Halogen\Events\AuthorizationDenied;
use Halogen\Events\EmailChanged;
use Halogen\Events\EmailChangeRequested;
use Halogen\Events\EmailChangeReverted;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Halogen\Events\Origin;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Harbour\ProfilePage;
use Halogen\Tests\Fixtures\Harbour\Sailor;
use Halogen\Tests\Fixtures\Harbour\SailorResource;
use Halogen\Tests\HarbourTestCase;
use Illuminate\Auth\Events\Failed;
use Illuminate\Auth\Events\Login;
use Illuminate\Notifications\AnonymousNotifiable;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Notification;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\Timebox;
use Illuminate\Support\Uri;
use Illuminate\Testing\TestResponse;
use Laravel\Socialite\Facades\Socialite;
use Laravel\Socialite\Two\User as SocialUser;
use Mockery\MockInterface;
use Symfony\Component\HttpFoundation\Response;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\assertGuest;
use function Pest\Laravel\call;
use function Pest\Laravel\delete;
use function Pest\Laravel\deleteJson;
use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\partialMock;
use function Pest\Laravel\patch;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;
use function Pest\Laravel\travel;

uses(HarbourTestCase::class);

const SAILOR_SECRET = 'JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP';

/** @return list<string> Those since the last call. */
function harbourToasts(): array
{
    /** @var list<array{title: string}> $toasts */
    $toasts = Session::pull('inertia.flash_data.toasts', []);

    return array_column($toasts, 'title');
}

describe('a login field', function () {
    it('takes the place of the address on the login page alone', function () {
        Sailor::join();
        $page = get('/harbour/login')->assertOk();
        propsOf($page, 'AuthLoginProps');
        expect($page->inertiaProps('panel.loginField'))->toBe('name')
            ->and($page->inertiaProps('form.components.0'))->toMatchArray(['name' => 'name', 'label' => 'Name', 'autocomplete' => 'username', 'required' => true]);

        postJson('/harbour/login', ['email' => 'ada@example.com', 'password' => 'secret-password'])->assertJsonValidationErrors(['name']);
        postJson('/harbour/login', ['name' => 'ada@example.com', 'password' => 'secret-password'])->assertJsonValidationErrors(['name' => 'login details']);
        postJson('/harbour/login', ['name' => 'ada', 'password' => 'secret-password'])->assertRedirect('/harbour');
        assertAuthenticatedAs(Sailor::query()->sole());
    });

    it('limits its failures and names them on the field', function () {
        foreach (range(1, 5) as $ignored) {
            postJson('/harbour/login', ['name' => 'ada', 'password' => 'wrong'])->assertJsonValidationErrors(['name' => 'login details']);
        }
        postJson('/harbour/login', ['name' => 'ADA', 'password' => 'wrong'])->assertJsonValidationErrors(['name' => 'Too many']);
    });

    it('is what the log names', function () {
        $log = Log::spy();
        post('/harbour/login', ['name' => 'ada', 'password' => 'wrong']);

        $log->shouldHaveReceived('warning')->once()->with('Panel login failed', ['panel' => 'harbour', 'login' => 'ada', 'ip' => '127.0.0.1']);
    });

    it('leaves a password reset to the address', function () {
        Notification::fake();
        $ada = Sailor::join();
        $form = get('/harbour/forgot-password')->assertOk();
        expect($form->inertiaProps('form.components.0'))->toMatchArray(['name' => 'email', 'autocomplete' => 'email']);
        post('/harbour/forgot-password', ['email' => 'ada@example.com']);
        Notification::assertSentTo($ada, ResetPasswordLink::class);
    });
});

/** @param array<string, mixed> $raw */
function elsewhere(string $provider, ?string $email, array $raw = [], string $id = '1234'): void
{
    Socialite::fake($provider, SocialUser::fake(['id' => $id, 'email' => $email, 'name' => 'Ada'])->setRaw($raw));
}

/** @return TestResponse<Response> */
function returns(string $provider = 'github', string $ip = '192.0.2.1'): TestResponse
{
    return call('GET', "/harbour/auth/{$provider}/callback", ['code' => 'code', 'state' => 'state'], server: ['REMOTE_ADDR' => $ip]);
}

describe('a social login', function () {
    it('shows a button for each provider that has a client', function () {
        $page = get('/harbour/login');
        propsOf($page, 'AuthLoginProps');

        expect($page->inertiaProps('socialProviders'))->toBe([
            ['label' => 'GitHub', 'name' => 'github', 'url' => 'http://localhost/harbour/auth/github/redirect', 'icon' => 'git-branch'],
            ['label' => 'Google', 'name' => 'google', 'url' => 'http://localhost/harbour/auth/google/redirect'],
        ])->and($page->inertiaProps('iconNodes'))->toHaveKey('git-branch');
        foreach (['gitlab', 'nope'] as $provider) {
            get("/harbour/auth/{$provider}/redirect")->assertNotFound();
            get("/harbour/auth/{$provider}/callback")->assertNotFound();
        }
        expect(get('/pier/login')->inertiaProps())->not->toHaveKey('socialProviders');
    });

    it('returns to the panel with a state that the browser alone knows', function () {
        Sailor::join();
        $to = Uri::of((string) get('/harbour/auth/google/redirect')->headers->get('Location'));
        $query = $to->query()->all();
        expect($query)->toMatchArray(['client_id' => 'harbour', 'redirect_uri' => 'http://localhost/harbour/auth/google/callback', 'prompt' => 'select_account', 'hd' => 'example.com']);
        expect($query['state'] ?? null)->toBe(Session::get('state'))->toHaveLength(40);
        expect(Uri::of((string) get('/harbour/auth/github/redirect')->headers->get('Location'))->query()->get('scope'))->toBe('user:email,read:org');

        // The provider is never asked, so it has no answer.
        config(['services.github.guzzle' => ['handler' => new MockHandler]]);
        foreach (['', '?code=c', '?code=c&state=another', '?code=c&state[]=x'] as $answer) {
            get('/harbour/auth/github/redirect');
            get("/harbour/auth/github/callback{$answer}")->assertForbidden();
            assertGuest();
        }
    });

    it('takes a state once', function () {
        $ada = Sailor::join();
        $reply = fn (mixed $body): Reply => new Reply(200, [], (string) json_encode($body));
        get('/harbour/auth/github/redirect');
        config(['services.github.guzzle' => ['handler' => HandlerStack::create(new MockHandler([
            $reply(['access_token' => 'token']),
            $reply(['id' => 1234, 'node_id' => 'n', 'login' => 'ada', 'email' => 'bob@example.com', 'avatar_url' => null]),
            $reply([['email' => 'bob@example.com', 'primary' => false, 'verified' => false], ['email' => 'ada@example.com', 'primary' => true, 'verified' => true]]),
        ]))]]);
        $state = Session::get('state');
        assert(is_string($state));

        get("/harbour/auth/github/callback?code=c&state={$state}")->assertRedirect('/harbour');
        assertAuthenticatedAs($ada);
        post('/harbour/logout');
        get("/harbour/auth/github/callback?code=c&state={$state}")->assertForbidden();
        assertGuest();
    });

    it('logs in the account of a verified address alone', function (string $provider, ?string $email, array $raw, bool $isIn) {
        /** @var array<string, mixed> $raw */
        Sailor::join();
        elsewhere($provider, $email, $raw);

        returns($provider)->assertRedirect($isIn ? '/harbour' : '/harbour/login');
        expect(Auth::check())->toBe($isIn);
        if (! $isIn) {
            expect(harbourToasts())->toBe(['No account uses this login. Try another way to log in.']);
        }
        expect(Sailor::query()->count())->toBe(1);
    })->with([
        'GitHub, which gives no other' => ['github', 'ada@example.com', [], true],
        'GitHub without one' => ['github', null, ['email' => 'ada@example.com'], false],
        'Google, verified' => ['google', 'ada@example.com', ['email_verified' => true], true],
        'Google, unverified' => ['google', 'ada@example.com', ['email_verified' => false], false],
        'Google, as text' => ['google', 'ada@example.com', ['email_verified' => 'false'], false],
        'Google, silent' => ['google', 'ada@example.com', [], false],
        'nobody\'s' => ['github', 'bob@example.com', [], false],
    ]);

    it('hands the application all that the provider answered', function () {
        $user = SocialUser::fake(['id' => '1234', 'email' => 'ada@example.com', 'name' => 'Ada'])->setRaw(['email_verified' => true, 'groups' => ['crew', 'deck']]);

        expect(SocialAccount::of('okta', $user)->raw)->toBe(['email_verified' => true, 'groups' => ['crew', 'deck']]);
    });

    it('says the same of nobody and of a user whom the panel refuses, after the same time', function () {
        Event::fake([Failed::class, AuthorizationDenied::class]);
        partialMock(Timebox::class, function (MockInterface $timebox): void {
            $timebox->shouldReceive('call')->times(2)->with(Mockery::type(Closure::class), 600_000)->passthru();
            $timebox->shouldNotReceive('returnEarly');
        });
        Sailor::join(with: ['role' => 'barred']);
        foreach (['ada@example.com', 'nobody@example.com'] as $at => $email) {
            elsewhere('github', $email, id: "12{$at}");
            returns()->assertRedirect('/harbour/login');
            expect(harbourToasts())->toBe(['No account uses this login. Try another way to log in.']);
            assertGuest();
        }
        Event::assertDispatchedTimes(Failed::class, 2);
        Event::assertDispatchedTimes(AuthorizationDenied::class, 1);
    });

    it('asks for the second factor', function () {
        $ada = Sailor::join(with: ['app_authentication_secret' => SAILOR_SECRET]);
        elsewhere('github', 'ada@example.com');

        returns()->assertRedirect('/harbour/multi-factor-authentication/challenge');
        assertGuest();
        get('/harbour/sailors')->assertRedirect('/harbour/login');
        post('/harbour/multi-factor-authentication/challenge', ['code' => HarbourTestCase::appAuthenticationCode($ada, 'harbour')])->assertRedirect('/harbour/sailors');
        assertAuthenticatedAs($ada);
    });

    it('goes back when the user changes their mind', function () {
        get('/harbour/auth/github/callback?error=access_denied')->assertRedirect('/harbour/login');
        expect(harbourToasts())->toBe(['Login cancelled']);
    });

    it('is limited by the account elsewhere on a network', function () {
        elsewhere('github', null);
        foreach (range(1, 5) as $ignored) {
            returns();
        }
        expect(harbourToasts())->toBe(array_fill(0, 5, 'No account uses this login. Try another way to log in.'));
        returns();
        expect(harbourToasts())->toBe(['Too many attempts. Try again later.']);
        returns(ip: '192.0.2.2');
        expect(harbourToasts())->toBe(['No account uses this login. Try another way to log in.']);
    });
});

/** @return array{string, string} The new address's link and the old one's. */
function changeLinks(string $email = 'new@example.com', string $old = 'ada@example.com'): array
{
    $links = [];
    foreach ([EmailChangeLink::class => $email, EmailChangeNotice::class => $old] as $class => $address) {
        Notification::assertSentOnDemand($class, function (EmailChangeLink|EmailChangeNotice $mail, array $channels, AnonymousNotifiable $to) use ($address, &$links): bool {
            $links[$mail::class] = $mail->url;

            return $to->routes === ['mail' => $address];
        });
    }

    return [$links[EmailChangeLink::class], $links[EmailChangeNotice::class]];
}

describe('an email change', function () {
    beforeEach(function () {
        Notification::fake();
        Event::fake([EmailChangeRequested::class, EmailChanged::class, EmailChangeReverted::class]);
    });

    it('waits for the link, which works once, and tells the old address', function () {
        $ada = Sailor::join();
        actingAs($ada);

        patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password'])->assertRedirect('/harbour/profile');
        expect($ada->refresh()->email)->toBe('ada@example.com')->and(harbourToasts())->toContain('Open the link sent to new@example.com to finish the change');
        [$verify] = changeLinks();
        get($verify)->assertRedirect('/harbour');
        expect($ada->refresh()->email)->toBe('new@example.com')->and(harbourToasts())->toBe(['Your email address is now new@example.com']);

        get($verify)->assertRedirect('/harbour');
        expect(harbourToasts())->toBe(['This link has expired. Change your address again.']);
        Event::assertDispatchedTimes(EmailChangeRequested::class, 1);
        Event::assertDispatchedTimes(EmailChanged::class, 1);
    });

    it('needs the current password, or a confirmation of late', function () {
        $ada = Sailor::join();
        actingAs($ada);
        $input = ['name' => 'ada', 'email' => 'new@example.com'];

        patch('/harbour/profile', $input)->assertRedirect('/harbour/confirm-password');
        patchJson('/harbour/profile', [...$input, 'current_password' => 'wrong'])->assertJsonValidationErrors('current_password');
        Notification::assertNothingSent();
        patch('/harbour/profile', ['name' => 'Ada L.', 'email' => 'ada@example.com'])->assertRedirect('/harbour/profile');

        post('/harbour/confirm-password', ['password' => 'secret-password']);
        patch('/harbour/profile', $input)->assertRedirect('/harbour/profile');
        Notification::assertCount(2);
    });

    it('sends nothing for a save that fails', function () {
        actingAs(Sailor::join());
        ProfilePage::$fails = true;

        patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password'])->assertServerError();
        Notification::assertNothingSent();
        Event::assertNotDispatched(EmailChangeRequested::class);
    });

    it('is asked for twice a minute at most', function () {
        actingAs(Sailor::join());

        foreach ([302, 302, 429] as $at => $status) {
            patchJson('/harbour/profile', ['name' => 'ada', 'email' => "new{$at}@example.com", 'current_password' => 'secret-password'])->assertStatus($status);
        }
        Notification::assertCount(4);
    });

    it('is undone by the old address, without a login', function (bool $isChanged) {
        $ada = Sailor::join();
        actingAs($ada);
        patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password']);
        [$verify, $revert] = changeLinks();
        if ($isChanged) {
            get($verify);
            expect($ada->refresh()->email)->toBe('new@example.com');
        }
        post('/harbour/logout');

        get($revert)->assertRedirect('/harbour/login');
        expect($ada->refresh()->email)->toBe('ada@example.com')->and(harbourToasts())->toBe(['Your email address stays ada@example.com']);
        assertGuest();
        Event::assertDispatchedTimes(EmailChangeReverted::class, 1);
        harbourToasts();
        actingAs($ada);
        get($verify);
        expect($ada->refresh()->email)->toBe('ada@example.com')->and(harbourToasts())->toBe(['This link has expired. Change your address again.']);
    })->with(['before the change' => [false], 'after it' => [true]]);

    it('refuses a link that someone else opens, that is over or that was altered', function () {
        $ada = Sailor::join();
        actingAs($ada);
        patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password']);
        [$verify, $revert] = changeLinks();

        $altered = (string) Uri::of($verify)->withQuery(['email' => 'evil@example.com']);
        get($altered)->assertForbidden();
        // The signature covers the query alone, and a body beside it is read by nobody.
        call('GET', $verify, ['email' => 'evil@example.com'])->assertForbidden();
        call('GET', $verify, content: (string) json_encode(['email' => 'evil@example.com', 'user' => '99']), server: ['CONTENT_TYPE' => 'application/json'])->assertRedirect('/harbour');
        expect($ada->refresh()->email)->toBe('new@example.com');
        // A link of the one is none of the other.
        get(str_replace('/revert', '/verify', $revert))->assertForbidden();

        Session::invalidate();
        actingAs(Sailor::join('bob'));
        get($verify)->assertForbidden();
        post('/harbour/logout');
        get($verify)->assertRedirect('/harbour/login');
        travel(25)->hours();
        get($revert)->assertForbidden();
        expect($ada->refresh()->email)->toBe('new@example.com');
    });

    it('doesn\'t tell that another account has the address', function () {
        $ada = Sailor::join();
        Sailor::join('bob');
        actingAs($ada);

        patch('/harbour/profile', ['name' => 'ada', 'email' => 'bob@example.com', 'current_password' => 'secret-password'])->assertRedirect('/harbour/profile');
        expect(harbourToasts())->toBe(['Open the link sent to bob@example.com to finish the change', 'Saved']);
        get(changeLinks('bob@example.com')[0]);
        expect($ada->refresh()->email)->toBe('ada@example.com')->and(harbourToasts())->toBe(['This link has expired. Change your address again.']);
    });

    it('waits for the second factor', function () {
        $ada = Sailor::join(with: ['app_authentication_secret' => SAILOR_SECRET]);
        actingAs($ada)->withSession(SecondFactorSession::passed('web', $ada));
        patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password']);
        [$verify] = changeLinks();

        Session::invalidate();
        actingAs($ada);
        get($verify)->assertRedirect('/harbour/multi-factor-authentication/challenge');
        expect($ada->refresh()->email)->toBe('ada@example.com');
    });
});

it('words both mails of an email change in the reader\'s language', function (string $locale, string $subject, string $action) {
    Notification::fake();
    $ada = Sailor::join(with: ['locale' => $locale]);
    actingAs($ada);
    patch('/harbour/profile', ['name' => 'ada', 'email' => 'new@example.com', 'current_password' => 'secret-password']);
    Notification::assertSentOnDemand(EmailChangeLink::class, function (EmailChangeLink $mail) use ($subject, $action, $locale): bool {
        $message = $mail->toMail();

        return $message->subject === $subject && $message->actionText === $action && $message->actionUrl === $mail->url && $mail->locale === $locale && str_contains((string) $message->render(), 'new@example.com');
    });
})->with([['en', 'Verify your new email address', 'Verify new email address'], ['vi', 'Xác minh địa chỉ email mới của bạn', 'Xác minh địa chỉ email mới']]);

/** @return TestResponse<Response> The panel's home, as the other. */
function actAs(Sailor $other): TestResponse
{
    $location = post("/harbour/sailors/{$other->id}/actions/impersonate", [], ['X-Inertia' => 'true'])->assertStatus(409)->headers->get('X-Inertia-Location');

    return get((string) $location);
}

function captain(): Sailor
{
    $ada = Sailor::join(with: ['role' => 'admin', 'app_authentication_secret' => SAILOR_SECRET]);
    actingAs($ada)->withSession(SecondFactorSession::passed('web', $ada));

    return $ada;
}

it('reads an impersonation through the test kit', function () {
    /** @var HarbourTestCase $this */
    [$ada, $bob] = [Sailor::join(with: ['role' => 'admin']), Sailor::join('bob')];
    actingAs($ada);
    $this->assertNotImpersonating('harbour');
    $url = $this->panel('harbour')->resource(SailorResource::class)->callAction(ImpersonateAction::class, $bob)->impersonationUrl();
    get($url)->assertRedirect('/harbour');
    $this->assertImpersonatedBy($ada, 'harbour');

    Session::flush();
    actingAs($bob);
    $this->impersonatedBy($ada, 'harbour')->panel('harbour')->get('')->assertProp('auth.impersonation.stopUrl', 'http://localhost/harbour/impersonation');
    $this->assertImpersonatedBy($ada, 'harbour');
    delete('/harbour/impersonation')->assertRedirect('/harbour');
    $this->assertNotImpersonating('harbour');
});

describe('an impersonation', function () {
    it('opens the panel as the other user, and returns', function () {
        Event::fake([ImpersonationStarted::class, ImpersonationStopped::class, Login::class]);
        $ada = captain();
        $bob = Sailor::join('bob', ['app_authentication_secret' => SAILOR_SECRET]);
        $session = Session::getId();
        $list = get('/harbour/sailors')->assertOk();
        expect(array_column((array) $list->inertiaProps('resource.table.recordActions'), 'name'))->toContain('impersonate');

        actAs($bob)->assertRedirect('/harbour');
        assertAuthenticatedAs($bob);
        expect(Session::getId())->not->toBe($session);
        $page = get('/harbour/sailors')->assertOk();
        propsOf($page, 'ResourcesIndexProps');
        expect($page->inertiaProps('auth.impersonation'))->toBe(['stopUrl' => 'http://localhost/harbour/impersonation'])->and($page->inertiaProps('auth.user.name'))->toBe('bob');
        // The second factor that covers Bob here isn't his in another panel, whose page still leads back.
        get('/pier/profile')->assertRedirect('/pier/multi-factor-authentication/challenge');

        delete('/harbour/impersonation')->assertRedirect('/harbour');
        assertAuthenticatedAs($ada);
        expect(harbourToasts())->toBe(['Back in your own account']);
        expect(get('/harbour/sailors')->assertOk()->inertiaProps('auth'))->not->toHaveKey('impersonation');
        deleteJson('/harbour/impersonation')->assertNotFound();
        Event::assertDispatched(ImpersonationStarted::class, fn (ImpersonationStarted $event): bool => [$event->actor, $event->impersonated] === [$ada->id, $bob->id]);
        Event::assertDispatched(ImpersonationStopped::class, fn (ImpersonationStopped $event): bool => [$event->actor, $event->impersonated] === [$ada->id, $bob->id]);
        Event::assertNotDispatched(Login::class);
        expect(ActivityLogEntry::query()->where('event', 'logged_in')->exists())->toBeFalse();
    });

    it('is the origin of what the impersonator does as the other user', function () {
        $ada = captain();
        $bob = Sailor::join('bob');
        actAs($bob);
        $log = Log::spy();
        $during = null;
        Event::listen(function (AuthorizationDenied $event) use (&$during): void {
            $during = Origin::current();
        });
        post("/harbour/sailors/{$ada->id}/actions/impersonate")->assertForbidden();
        delete('/harbour/impersonation')->assertRedirect('/harbour');

        $origins = ActivityLogEntry::query()->pluck('origin', 'event');
        expect($during)->toEqual(Origin::ofImpersonation((string) $ada->id))
            ->and(Origin::current())->toBeNull()
            ->and($origins['authorization_denied'])->toBe(['kind' => 'impersonation', 'impersonator' => (string) $ada->id])
            ->and($origins['impersonation_started'])->toBeNull()
            ->and($origins['impersonation_stopped'])->toBeNull();
        $log->shouldHaveReceived('warning')->once()->with('Panel authorization denied', [
            'panel' => 'harbour', 'actor' => $bob->id, 'method' => 'POST', 'path' => "harbour/sailors/{$ada->id}/actions/impersonate", 'origin' => 'impersonation', 'impersonator' => (string) $ada->id,
        ]);
    });

    it('is logged, and starts though a listener of it fails', function () {
        Exceptions::fake();
        $log = Log::spy();
        $ada = captain();
        $bob = Sailor::join('bob');
        Event::listen(ImpersonationStarted::class, fn () => throw new RuntimeException('The mast is down.'));

        actAs($bob)->assertRedirect('/harbour');
        assertAuthenticatedAs($bob);
        delete('/harbour/impersonation')->assertRedirect('/harbour');
        Exceptions::assertReported(RuntimeException::class);
        $log->shouldHaveReceived('warning')->once()->with('Panel impersonation started', ['panel' => 'harbour', 'actor' => $ada->id, 'impersonated' => $bob->id, 'ip' => '127.0.0.1']);
        $log->shouldHaveReceived('info')->once()->with('Panel impersonation stopped', ['panel' => 'harbour', 'actor' => $ada->id, 'impersonated' => $bob->id, 'ip' => '127.0.0.1']);
    });

    it('is refused to whom may not, and on whom may not be acted as', function () {
        $ada = captain();
        $bob = Sailor::join('bob');
        $eve = Sailor::join('eve', ['role' => 'admin']);
        $kim = Sailor::join('kim', ['role' => 'barred']);
        foreach ([$ada, $eve, $kim] as $other) {
            postJson("/harbour/sailors/{$other->id}/actions/impersonate")->assertForbidden();
        }
        actAs($bob);
        postJson("/harbour/sailors/{$kim->id}/actions/impersonate")->assertForbidden()->assertJsonPath('message', "You can't act as other users");
        delete('/harbour/impersonation');

        $link = (string) post("/harbour/sailors/{$bob->id}/actions/impersonate", [], ['X-Inertia' => 'true'])->headers->get('X-Inertia-Location');
        get(str_replace("/impersonation/{$bob->id}", "/impersonation/{$kim->id}", $link))->assertForbidden();
        $bob->forceFill(['role' => 'barred'])->save();
        get($link)->assertForbidden();
        $bob->forceFill(['role' => 'editor'])->save();
        Session::invalidate();
        actingAs($eve);
        get($link)->assertForbidden();
        assertAuthenticatedAs($eve);
        travel(2)->minutes();
        Session::invalidate();
        actingAs($ada)->withSession(SecondFactorSession::passed('web', $ada));
        get($link)->assertForbidden();
        assertAuthenticatedAs($ada);
    });

    it('neither confirms nor changes what is the other\'s own', function () {
        Notification::fake();
        captain();
        post('/harbour/confirm-password', ['password' => 'secret-password', 'code' => HarbourTestCase::appAuthenticationCode(Sailor::query()->sole(), 'harbour')]);
        $bob = Sailor::join('bob', ['password' => 'another-password']);
        actAs($bob);

        deleteJson('/harbour/profile')->assertForbidden()->assertJsonPath('message', 'Return to your account to delete it');
        patch('/harbour/profile', ['name' => 'bob', 'email' => 'ada2@example.com'])->assertRedirect('/harbour/confirm-password');
        getJson('/harbour/multi-factor-authentication/app/create')->assertStatus(423);
        Notification::assertNothingSent();
        expect($bob->refresh()->email)->toBe('bob@example.com');
    });

    it('ends once the impersonator could no longer start it', function (Closure $change) {
        $ada = captain();
        actAs(Sailor::join('bob'));
        get('/harbour/sailors')->assertOk();

        $change($ada);
        get('/harbour/sailors')->assertRedirect('/harbour/login');
        assertGuest();
        expect(Session::has('halogen.impersonation'))->toBeFalse();
    })->with([
        'another role' => [fn (Sailor $ada) => $ada->forceFill(['role' => 'editor'])->save()],
        'another password' => [fn (Sailor $ada) => $ada->forceFill(['password' => 'changed-password'])->save()],
        'no account' => [fn (Sailor $ada) => $ada->delete()],
        'no access' => [fn (Sailor $ada) => Gate::define('enter-harbour', fn (Sailor $user): bool => ! $user->is($ada))],
    ]);

    it('stops for a user whom the panel refuses meanwhile', function () {
        $ada = captain();
        $bob = Sailor::join('bob');
        actAs($bob);
        $bob->forceFill(['role' => 'barred'])->save();

        Auth::forgetGuards();
        get('/harbour/sailors')->assertForbidden();
        delete('/harbour/impersonation')->assertRedirect('/harbour');
        assertAuthenticatedAs($ada);
    });

    it('logs out without the other user\'s other sessions', function () {
        captain();
        $bob = Sailor::join('bob', ['remember_token' => 'kept']);
        actAs($bob);

        post('/harbour/logout')->assertRedirect('/harbour/login');
        assertGuest();
        expect($bob->refresh()->getRememberToken())->toBe('kept');
        get('/harbour/sailors')->assertRedirect('/harbour/login');
    });

    it('writes the cells of a list with the rights of the other user', function () {
        Gate::before(fn (Sailor $user, string $ability, array $on): ?bool => $ability === 'update' && ($on[0] ?? null) instanceof Sailor ? $user->role === 'admin' || $user->is($on[0]) : null);
        app()->instance(SailorResource::class, new /** @extends resource<Sailor> */ class extends Resource
        {
            protected string $model = Sailor::class;

            public function slug(): string
            {
                return 'sailors';
            }

            public function form(Columns $sailor): Form
            {
                return Form::make([TextInput::make($sailor->name)->required()]);
            }

            public function table(Columns $sailor): Table
            {
                return Table::make([TextInputColumn::make($sailor->name)])->recordActions([ImpersonateAction::make()]);
            }
        });
        $ada = captain();
        [$bob, $kim] = [Sailor::join('bob'), Sailor::join('kim')];
        $write = fn (Sailor $other, string $name): int => patch("/harbour/sailors/{$other->id}/columns/name", ['value' => $name], ['X-Inertia' => 'true'])->getStatusCode();
        expect($write($kim, 'Kim'))->toBe(303);

        actAs($bob);
        expect([$write($kim, 'Taken'), $write($bob, 'Bob')])->toBe([403, 303])
            ->and([$kim->refresh()->name, $bob->refresh()->name])->toBe(['Kim', 'Bob'])
            ->and(get('/harbour/sailors')->assertOk()->inertiaProps('auth.impersonation'))->not->toBeNull();

        delete('/harbour/impersonation')->assertRedirect('/harbour');
        expect($write($kim, 'Kimberley'))->toBe(303)
            ->and(ActivityLogEntry::query()->where('event', 'updated')->orderBy('id')->pluck('user_id')->all())->toBe([(string) $ada->id, (string) $bob->id, (string) $ada->id]);
    });
});

it('smoke tests a resource past the second factor', function () {
    /** @var HarbourTestCase $this */
    $ada = Sailor::join(with: ['app_authentication_secret' => SAILOR_SECRET]);
    Gate::before(fn (): bool => true);
    // The form asks for the name alone.
    Sailor::creating(fn (Sailor $sailor) => $sailor->forceFill(['email' => "{$sailor->name}@example.com", 'password' => 'secret-password']));

    $this->panel('harbour')->resource(SailorResource::class)->assertWorks($ada, fn (): Sailor => Sailor::join('bob'));
    expect(Sailor::query()->pluck('name')->all())->toBe(['ada', 'bob']);
});

it('leaves the devices out of a profile that has none', function () {
    actingAs(Sailor::join('ada'));

    expect(get('/harbour/profile')->assertOk()->inertiaProps())->toHaveKey('devices')
        ->and(get('/pier/profile')->assertOk()->inertiaProps())->not->toHaveKey('devices');
    deleteJson('/pier/devices', ['password' => 'secret-password'])->assertMethodNotAllowed();
});
