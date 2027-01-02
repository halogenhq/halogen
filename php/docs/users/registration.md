# Registration

Let colleagues create their own account, choose who may, and ask them to verify their email address.

## Introduction

By default, you create the accounts of your team yourself, or [invite each colleague](inviting-colleagues.md). To let colleagues sign up on their own, add a registration page to the panel. Create one with this command:

```shell
php artisan make:halogen-page Register --registration
```

The page has two parts: a form, and a method that creates the user. This one accepts anyone with a work address and gives them the staff role:

```php title="app/Admin/Pages/RegisterPage.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocomplete;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/** @extends Registration<RegisterData> */
final class RegisterPage extends Registration
{
    protected string $data = RegisterData::class;

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255)->autocomplete(Autocomplete::Name)->autofocus(),
            TextInput::make($data->email)
                ->label('Email address')
                ->email()
                ->required()
                ->maxLength(255)
                ->autocomplete(Autocomplete::Username)
                ->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->uniqueIn((new Columns(User::class))->email),
        ])->columns(1);
    }

    public function register(Input $data, string $password): User
    {
        if (! Str::endsWith($data->email, '@example.com')) {
            throw ValidationException::withMessages(['email' => 'Sign up with your work address.']);
        }
        $user = (new User)->forceFill(['name' => $data->name, 'email' => $data->email, 'password' => $password, 'role' => Role::Staff]);
        $user->save();

        return $user;
    }
}
```

```php title="app/Admin/Pages/RegisterData.php" preview="A sign-up form with Name, Email address, Password and Confirm password fields."
use Halogen\Action\Input;

final readonly class RegisterData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
    ) {}
}
```

Pass it to the panel's `registration` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\RegisterPage;

->registration(RegisterPage::class)
->emailVerification();
```

The page is at `/admin/register`, and a "Sign up" link on the login page leads there. Once the account exists, the user is logged in. In this example they then have to [verify their email address](#email-verification) before the panel opens.

If your panel uses your application's own login page, add the link there yourself.

## Building the form

Extend `Halogen\Accounts\Registration` and return your fields from the `form` method. Their values go into the class that you name as `$data`, so each of its parameters needs a field of the same name. Don't add the password. The panel puts it and its confirmation below your fields, and checks both.

Two accounts must not share an address. The form doesn't know your table, so tell it where to look using `uniqueIn`. Keep a unique index on the column too, in case two people sign up at the same moment.

The sample also turns the email address into lowercase before it checks and saves it, using `dehydrateStateUsing`. That way, `Ana@Example.com` and `ana@example.com` are one account. [Ignore capitals on the login page](login.md#lowercase-login) as well, so that a user can type either one.

### Asking for something else

You may add fields that aren't part of the account. Declare them in the page's data class, beside the name and the address.

Here colleagues must also accept the rules of the team, using `accepted`. The form itself refuses an address from outside, using `endsWith`:

```php title="app/Admin/Pages/RegisterPage.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\Registration;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Autocomplete;
use Illuminate\Support\Str;

/** @extends Registration<RegisterData> */
final class RegisterPage extends Registration
{
    protected string $data = RegisterData::class;

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255)->autocomplete(Autocomplete::Name)->autofocus(),
            TextInput::make($data->email)
                ->label('Email address')
                ->email()
                ->required()
                ->maxLength(255)
                ->autocomplete(Autocomplete::Username)
                ->helperText('Your work address, which receives the link to verify it.')
                ->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->endsWith('@example.com')
                ->uniqueIn((new Columns(User::class))->email),
            Checkbox::make($data->accepts_rules)->label('I\'ve read the team\'s rules for handling customers\' data')->accepted(),
        ])->columns(1);
    }

    public function register(Input $data, string $password): User
    {
        $user = (new User)->forceFill(['name' => $data->name, 'email' => $data->email, 'password' => $password, 'role' => Role::Staff]);
        $user->save();

        return $user;
    }
}
```

```php title="app/Admin/Pages/RegisterData.php" preview="A sign-up form with Name, Email address, a checkbox to accept the rules of the team, Password and Confirm password."
use Halogen\Action\Input;

final readonly class RegisterData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
        public bool $accepts_rules = false,
    ) {}
}
```

Your own values arrive with the others, in the page's data class. A form with mistakes shows all of them at once, also those of the password.

## Creating the user

The `register` method receives the values of the form and the password. Halogen has hashed the password, so save it as it is. Return the user you created. The method runs in a database transaction.

Set the user's role here and not in the form, so that nobody can choose their own. If you can't accept someone, throw a `ValidationException` with a message for a field, as the first sample does.

Your [access rule](index.md#panel-access) must let the user in. Don't ask for a verified address there, or a colleague who signs up can't reach the page that verifies it.

Each panel takes two attempts a minute from one network, and two for one login. A form with mistakes counts as an attempt too.

## Inviting someone

The registration page is open to anyone who finds its address, and your code decides who gets an account. It has no invitation links. To let in one particular person, [invite them](inviting-colleagues.md) instead: an admin creates the account, and the colleague gets an email and chooses a password.

You may use both in one panel. Colleagues with a work address sign up on their own, and an admin invites a freelancer who has another address.

An invited colleague has an account already, so the registration page refuses their address as taken. They choose their password through "Forgot password?" on the login page.

## Email verification

Anyone can type an address that isn't theirs. Use `emailVerification` to keep a user out of the panel until they open a link sent to them:

```php title="app/Providers/AdminPanelProvider.php"
->emailVerification();
```

This works without a registration page too. A user you created yourself then has to verify their address after their first login.

Until then, every page of the panel leads to `/admin/verify-email`. There they may ask for another link, twice a minute. A JSON request gets a `403`.

Halogen sends the link from the queue, so [run a worker](../production/queues-and-files.md) and set up the mail of your application.

### Preparing the user

The panel needs to know who has verified their address. Implement Laravel's `Illuminate\Contracts\Auth\MustVerifyEmail` on your user model, as in `class User extends Authenticatable implements MustVerifyEmail`. It reads the `email_verified_at` column.

The model also needs the `Notifiable` trait, which the `User` model of Laravel's skeleton has. If one of the two is missing, the panel's test fails, and the panel shows an error while `APP_DEBUG` is on.

### Opening the link

The link opens a page of the panel, `/admin/verify-email/verify`. It saves the time in `email_verified_at` and brings the user back to the page they first asked for. If they aren't logged in, they log in first.

The link works for 60 minutes, or for the minutes in `auth.verification.expire`. It only works in this panel, for the user it was sent to, while they still have that address. Any other link leads back to `/admin/verify-email`, with a message that it doesn't work. A user may open six links a minute.

To verify an address that a user changes later, see [email changes](profile.md#email-change).

## Testing registration

Send the form as a colleague would, then look at the user. This test checks that the account exists and that its address isn't verified yet:

```php title="tests/Feature/RegistrationTest.php"
use App\Models\User;

use function Pest\Laravel\post;

it('signs a colleague up with an unverified address', function () {
    post('/admin/register', [
        'name' => 'Ana Lima',
        'email' => 'Ana@example.com',
        'password' => 'correct horse battery staple',
        'password_confirmation' => 'correct horse battery staple',
    ])->assertRedirect('/admin/verify-email');

    $ana = User::query()->where('email', 'ana@example.com')->firstOrFail();
    expect($ana->hasVerifiedEmail())->toBeFalse();
});
```

Halogen dispatches Laravel's own `Registered` event after a sign-up, and `Verified` once the address is verified. Listen for them to welcome a colleague or tell an admin.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Registration page | `registration` | Let people create an account. |
| Email verification | `emailVerification` | Ask for a verified email address. |

The page uses these:

| Option | Method | Does |
|---|---|---|
| Page | `Registration` | Declare the page. |
| Extra fields | `$data` | Name the type that holds your fields. |
| Form | `form` | Arrange the fields. |
| Account | `register` | Create the user. |
