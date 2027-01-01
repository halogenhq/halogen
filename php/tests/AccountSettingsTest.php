<?php

declare(strict_types=1);

use Halogen\Accounts\AccountPage;
use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\Login;
use Halogen\Accounts\LoginData;
use Halogen\Accounts\Registration;
use Halogen\Accounts\ResetPassword;
use Halogen\Accounts\SocialProvider;
use Halogen\Action\Input;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Harbour\Sailor;
use Halogen\Tests\Fixtures\Harbour\SailorResource;
use Halogen\Tests\Fixtures\Lounge\Guest;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\Fixtures\Lounge\ProfileData;
use Halogen\Tests\Fixtures\Lounge\ProfilePage;
use Halogen\Tests\Fixtures\Lounge\SignUp;
use Halogen\Tests\LoungeTestCase;
use Illuminate\Auth\GenericUser;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Mail\Transport\ArrayTransport;
use Illuminate\Support\Facades\Mail;
use Illuminate\Support\Str;

use function Pest\Laravel\post;

uses(LoungeTestCase::class);

function lounge(): Panel
{
    return Panel::make('lounge')->renderer(PlainRenderer::class)->accessFor('open-lounge');
}

it('names what the users, the routes and the policies lack', function () {
    config(['auth.providers.users.model' => Guest::class, 'auth.passwords' => ['admins' => ['provider' => 'admins']]]);

    expect(AccountProblems::of(lounge()->passwordReset()->emailVerification()->withoutLogin()->profile(ProfilePage::class)->accountDeletionFor('vanish')->definition()))->toBe([
        "passwordReset(): No broker of `auth.passwords` resets the passwords of the [web] guard's users.",
        'passwordReset() and emailVerification() mail the user, and Halogen\Tests\Fixtures\Lounge\Guest doesn\'t use Illuminate\Notifications\Notifiable.',
        'emailVerification(): Halogen\Tests\Fixtures\Lounge\Guest doesn\'t implement Illuminate\Contracts\Auth\MustVerifyEmail, so it would let everyone in.',
        'withoutLogin(): the application has no route named [login], where a guest would log in.',
        'accountDeletionFor(): no gate and no policy of Halogen\Tests\Fixtures\Lounge\Guest has the ability [vanish].',
    ]);
});

it('names what the users lack for social logins, impersonation and email changes', function () {
    config(['auth.providers.users.model' => Guest::class]);
    $social = [...array_map(SocialProvider::make(...), ['github', 'github', 'My Company']), SocialProvider::make('google')->with(['state' => '1', 'prompt' => 'select_account'])];

    expect(AccountProblems::of(lounge()->emailChangeVerification()->impersonation()->socialLogin($social)->definition()))->toBe([
        'emailChangeVerification(): Halogen\Tests\Fixtures\Lounge\Guest doesn\'t implement Illuminate\Contracts\Auth\MustVerifyEmail, which marks the new address as verified.',
        'impersonation(): Halogen\Tests\Fixtures\Lounge\Guest doesn\'t implement Halogen\Accounts\HasImpersonation, which says who may act as whom.',
        'socialLogin() names [github] twice.',
        'socialLogin(): [My Company] is a part of a URL, so name the provider in kebab case.',
        'socialLogin() sends [state] to [google], and Socialite sets it itself: leave it out of `with()`, and ask for scopes with `scopes()`.',
        'socialLogin(): Halogen\Tests\Fixtures\Lounge\Guest doesn\'t implement Halogen\Accounts\HasSocialLogin, which finds the user of an account.',
    ]);
});

it('refuses a login page and a registration without the login field', function () {
    app()->instance(PanelDefinition::class, lounge()->loginField('username')->definition());
    $page = new class extends Login
    {
        public function form(Columns $columns): Form
        {
            return Form::make([$this->remember($columns)]);
        }
    };
    $problems = function (AccountPage $page): array {
        try {
            app(Declarations::class)->check([new AccountResource($page)]);
        } catch (InvalidDeclarations $invalid) {
            return array_map(fn (string $problem): string => Str::after($problem, $page::class), $invalid->problems);
        }

        return [];
    };

    expect($problems($page))->toBe(['::form() has no field [username], [password], which the panel logs users in with.'])
        ->and($problems(new SignUp))->toBe(['::form() has no field [username], which the panel logs users in with.'])
        ->and($problems(new Login))->toBe([]);
});

it('refuses to act as the rows of another resource, or without impersonation()', function () {
    $check = function (Panel $panel, string $users): void {
        config(['auth.providers.users.model' => $users]);
        app(Declarations::class)->check([new SailorResource], $panel->definition());
    };
    $panel = fn (): Panel => Panel::make('desk')->renderer(PlainRenderer::class)->accessFor('open-desk');
    $check($panel()->impersonation(), Sailor::class);

    foreach ([[$panel(), Sailor::class], [$panel()->impersonation(), Patron::class]] as [$other, $users]) {
        expect(fn () => $check($other, $users))->toThrow(InvalidDeclarations::class, 'acts as the user of a row: place it on the resource of the panel\'s users, in a panel with `impersonation()`.');
    }
});

it('refuses settings that need another', function (Closure $panel) {
    $built = $panel();
    assert($built instanceof Panel);
    $built->definition();
})->with([
    [fn (): Panel => lounge()->accountDeletion()],
    [fn (): Panel => lounge()->profile(ProfilePage::class)->onAccountDeletion(fn (Patron $patron) => null)],
    [fn (): Panel => lounge()->passwordConfirmation(0)],
    [fn (): Panel => lounge()->idleTimeout(119)],
    [fn (): Panel => lounge()->loginLifetime(119)],
    [fn (): Panel => lounge()->socialLogin([SocialProvider::make('github')])->withoutLogin()],
])->throws(LogicException::class);

it('refuses an idle timeout that the session would not live to', function () {
    config(['session.lifetime' => 15]);

    expect(AccountProblems::of(lounge()->idleTimeout(900)->definition()))->toBe([])
        ->and(AccountProblems::of(lounge()->idleTimeout(901)->definition()))->toBe(['idleTimeout(): the session ends after 15 minutes, before the limit. Raise SESSION_LIFETIME or lower the limit.']);
});

it('reads a session lifetime that the environment gives as text', function () {
    config(['session.lifetime' => '15']);

    expect(AccountProblems::of(lounge()->idleTimeout(900)->definition()))->toBe([])
        ->and(AccountProblems::of(lounge()->idleTimeout(901)->definition()))->toHaveCount(1);
});

it('refuses a panel without a password login beside what needs one, and says what to leave out', function (Closure $panel, string $setter) {
    $built = $panel(lounge()->socialLogin([SocialProvider::make('github')])->withoutPasswordLogin());
    assert($built instanceof Panel);
    expect(fn () => $built->definition())
        ->toThrow(LogicException::class, "leave out `{$setter}`");
})->with([
    [fn (Panel $panel): Panel => $panel->passwordReset(), 'passwordReset()'],
    [fn (Panel $panel): Panel => $panel->registration(SignUp::class), 'registration()'],
    [fn (Panel $panel): Panel => $panel->login((new class extends Login {})::class), 'login()'],
]);

it('refuses a panel without a password login that nobody could log in to', function () {
    expect(fn () => lounge()->withoutPasswordLogin()->definition())->toThrow(LogicException::class, 'add `socialLogin()` or `passkeyLogin()`')
        ->and(fn () => lounge()->withoutPasswordLogin()->withoutLogin()->definition())->toThrow(LogicException::class, 'leave out `withoutPasswordLogin()` or `withoutLogin()`')
        ->and(lounge()->socialLogin([SocialProvider::make('github')])->withoutPasswordLogin()->definition()->accounts->pages())->toBe([]);
});

it('refuses a form that asks more of a guest than its page answers', function () {
    $page = new /** @extends Registration<ProfileData> */ class extends Registration
    {
        protected string $data = ProfileData::class;

        public function form(Columns $columns): Form
        {
            return Form::make([
                TextInput::make($columns->name)->required()->afterStateUpdated(fn () => null),
                TextInput::make($columns->email)->required(),
                FileUpload::make($columns->avatar),
                TextInput::make($columns->input('password')),
            ]);
        }

        public function register(Input $data, string $password): Authenticatable
        {
            return new GenericUser([]);
        }
    };
    $problems = [];
    try {
        app(Declarations::class)->check([new AccountResource($page)]);
    } catch (InvalidDeclarations $invalid) {
        $problems = array_map(fn (string $problem): string => str_replace($page::class, 'SignUp', $problem), $invalid->problems);
    }

    expect($problems)->toBe([
        'SignUp::form(): TextInput [name] asks the panel for more while a guest fills it in, which this page doesn\'t answer: give it its choices and keep it from running anything.',
        'SignUp::form(): FileUpload [avatar] uploads a file, which only a user who logged in can.',
        'SignUp::form() has [password], which the panel asks for itself below the form.',
    ]);
});

it('leaves the login to the application', function () {
    $panel = lounge()->withoutLogin()->definition();

    expect($panel->loginUrl())->toBe('http://localhost/lounge')->and($panel->accounts->pages())->toBe([]);
});

it('shows the button that reveals a password, unless told not to', function () {
    $fields = fn (AccountPage $page): array => array_map(fn (object $field): mixed => $field->toSchema()->revealable ?? null, $page->resolveForm()->fields);

    expect($fields(new Login)[1])->toBeTrue()->and($fields(new ResetPassword)[1])->toBeTrue()->and((new Login)->data())->toBe(LoginData::class);
});

it('sends one mail to a user who registers, though the application has no page of Laravel\'s for it', function () {
    config(['mail.default' => 'array', 'queue.default' => 'sync']);
    post('/lounge/register', ['name' => 'Ada', 'email' => 'ada@example.com', 'password' => 'secret-password', 'password_confirmation' => 'secret-password'])->assertRedirect('/lounge/verify-email');

    $sent = Mail::getSymfonyTransport();
    assert($sent instanceof ArrayTransport);
    expect($sent->messages())->toHaveCount(1);
});
