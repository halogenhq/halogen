<?php

declare(strict_types=1);

use Halogen\Accounts\AccountPage;
use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\Accounts\Login;
use Halogen\Accounts\LoginData;
use Halogen\Accounts\Registration;
use Halogen\Accounts\ResetPassword;
use Halogen\Action\Input;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\InvalidDeclarations;
use Halogen\Panel;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Lounge\Guest;
use Halogen\Tests\Fixtures\Lounge\Patron;
use Halogen\Tests\Fixtures\Lounge\ProfileData;
use Halogen\Tests\Fixtures\Lounge\ProfilePage;
use Halogen\Tests\LoungeTestCase;
use Illuminate\Auth\GenericUser;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Mail\Transport\ArrayTransport;
use Illuminate\Support\Facades\Mail;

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

it('refuses settings that need another', function (Closure $panel) {
    $built = $panel();
    assert($built instanceof Panel);
    $built->definition();
})->with([
    [fn (): Panel => lounge()->accountDeletion()],
    [fn (): Panel => lounge()->profile(ProfilePage::class)->onAccountDeletion(fn (Patron $patron) => null)],
    [fn (): Panel => lounge()->passwordConfirmation(0)],
])->throws(LogicException::class);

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
