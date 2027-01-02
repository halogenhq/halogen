# Multi-Factor Authentication

Ask your team for a second step at login, with an authenticator app, a code by email, a passkey or a provider of your own.

## Introduction

A password may leak. With multi-factor authentication (MFA or 2FA), logging in also takes something that only the user has, such as their phone.

You offer it by passing the factors to your panel's `multiFactorAuthentication` method. In this example, the `app` method lets each user turn on an authenticator app:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()),
);
```

Users turn a factor on from a section of their [profile](profile.md). A panel without a profile page can't offer one, so it fails to boot. It also does if you offer no factor. If two of your factors have the same ID, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

You may choose between three built-in factors, and offer more than one:

- **Authenticator app**: a code from an app on the user's phone.
- **Email code**: a code that the panel mails when it asks for it.
- **Passkey**: a fingerprint, a face or a security key.

## Preparing the user model

Halogen saves each user's factors in columns of your users table. Add the columns in a migration, for the factors that you offer:

```php title="database/migrations/2026_12_10_015000_add_second_factors_to_users_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('users', function (Blueprint $table): void {
            $table->text('app_authentication_secret')->nullable();
            $table->unsignedBigInteger('app_authentication_last_step')->nullable();
            $table->text('app_authentication_recovery_codes')->nullable();
            $table->boolean('has_email_authentication')->default(false);
            $table->json('halogen_passkeys')->nullable();
        });
    }
};
```

Next, add the `MultiFactorAuthenticatable` trait to your user model:

```php title="app/Models/User.php"
use Halogen\Accounts\MultiFactorAuthenticatable;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Notifications\Notifiable;

final class User extends Authenticatable
{
    use MultiFactorAuthenticatable, Notifiable;
}
```

The secret and the recovery codes are encrypted. The trait also hides them, so they never appear in a response.

## Logging in with a second factor

Once a user turns a factor on, their password alone doesn't log them in. The panel sends them to a page that asks for the second step. If they turned on several factors, they may switch between them there.

The user has ten minutes to answer, and five tries per minute across all their factors. If they are already logged in elsewhere in your application, the panel still asks for the second step.

:::note
The page is at `{panel}/multi-factor-authentication/challenge`. A JSON request gets a `403` until the user has answered.
:::

Your application may also have the [two-factor authentication of Laravel Fortify](https://laravel.com/docs/fortify#two-factor-authentication), as Laravel's starter kits do. After a password, a user answers one challenge and not two:

- If they turned on a factor of the panel, the panel asks for it.
- If they only turned on Fortify's, the panel sends them to your application's challenge page. The right code leads them back to the panel.

This needs Fortify's `twoFactorAuthentication` feature, and the same guard in `config/fortify.php` as your panel's.

Fortify only asks after a password. A user who logs in with a [passkey](#sign-in-with-a-passkey) or a [social account](social-login.md) isn't asked for its code, and it doesn't count if the panel requires a factor. If they need a second step after a social login too, [require a factor of the panel](#requiring-a-second-factor).

## Requiring a second factor

By default, each user decides whether to turn a factor on. If everyone must have one, use the `required` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->recoverable())
        ->required(),
);
```

A user without a factor may log in, but only sees a page that asks them to set one up. The page is at `{panel}/multi-factor-authentication/set-up`. The rest of the panel opens as soon as they finish.

### Requiring it for some users

You may ask only some of your users, such as the admins, using the `requiredFor` method. It takes the name of an ability, which you define as a [gate](authorization.md):

```php title="app/Providers/AdminPanelProvider.php"
->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->recoverable())
        ->requiredFor('require-second-factor'),
);
```

Everyone else may still turn a factor on themselves.

## Using an authenticator app

The app shows a six-digit code that changes every 30 seconds. To set it up, the user scans a QR code on their profile and types the first code. In case the phone's clock is a little off, Halogen also accepts the code just before and the one just after. A code works once, and using it ends the codes before it.

### Naming your panel in the app

The app lists your panel under its brand name. You may show another name using the `brandName` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->brandName('Shop admin')),
);
```

### Giving recovery codes

A user who loses their phone may still log in with another factor, or with a recovery code. You may give out these codes using the `recoverable` method. Each code works once:

```php title="app/Providers/AdminPanelProvider.php"
->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->recoverable()->recoveryCodeCount(10)),
);
```

The user gets eight codes, unless you set another number using `recoveryCodeCount`, which must be at least one. The panel shows them once, as the app is set up, with buttons to copy and download them.

A user may ask for a fresh set on their profile, and the old codes then stop working. To remove that button, use the `withoutRecoveryCodeRegeneration` method:

```php title="app/Providers/AdminPanelProvider.php"
->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->recoverable()->withoutRecoveryCodeRegeneration()),
);
```

## Sending codes by email

To mail a six-digit code, pass an `EmailAuthentication` to the `email` method. A code lasts four minutes, and you may change that using `codeExpiry`, in seconds:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->email(EmailAuthentication::make()->codeExpiry(seconds: 10 * 60)),
);
```

Halogen sends the code when the page that asks for it first opens. If the user has several factors, it waits until they choose this one. A reload doesn't send another.

Your user needs Laravel's `Notifiable` trait. Add a `routeNotificationForMail` method to choose where the code goes. The mail is queued, so make sure a [queue worker](../production/queues-and-files.md) is running.

A user may ask for another code. Halogen sends at most two per minute, counting the first one. Only the last code works, and only in the browser that asked for it.

## Offering passkeys

A passkey lets the user confirm with their fingerprint, their face or a security key. You may offer it using the `passkeys` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->passkeys(),
);
```

Users may add several, such as one for their laptop and one for their phone, and give each a name. When the panel asks for a passkey, the user has five minutes and one try. After that, the page asks again.

Browsers only allow passkeys over HTTPS or on `localhost`. Set `APP_URL` to the address where your team opens the panel. Passkeys also need a package:

```shell
composer require web-auth/webauthn-lib
```

:::warning
A passkey belongs to the host in `APP_URL`. If you move your panel to another host, the old passkeys stop working. The same happens if you rename the table of your users. Give your users another factor before you do either.
:::

### Logging in without a password

You may also let users log in with a passkey alone, using the panel's `passkeyLogin` method:

```php title="app/Providers/AdminPanelProvider.php"
->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->passkeys(),
)
->passkeyLogin();
```

The login page then has a **Log in with a passkey** button. The device already checks who the user is, so the panel asks for no password and no second step. The panel's [limit on failed logins](login.md#limit-failed-logins) still applies to the network.

This method needs passkeys and the panel's own login page. Password managers may find where users manage their passkeys at `/.well-known/passkey-endpoints`.

## Changing a factor

Before a user turns a factor on or off, or replaces their recovery codes, the panel asks them to [confirm who they are](profile.md). A JSON request without a recent confirmation gets a `423`.

If the panel requires a factor, a user who logged in recently may set up their first one without confirming. Recently means within the panel's [confirmation time](profile.md). A login on your application's own page counts too, if it uses Laravel's `Auth`.

## Writing your own factor

If your team uses another device or service, you may write a provider for it. In this example, some of the team carry a key fob that shows a code, and a service checks it. The shop saves the fob's number on the user, in a `key_fob_serial` column:

```php title="app/Admin/KeyFobs.php"
use App\Admin\Actions\ReportLostFob;
use App\Models\User;
use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Accounts\MultiFactorChallenge;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Facades\Http;
use SensitiveParameter;

final class KeyFobs implements MultiFactorAuthenticationProvider
{
    public function id(): string
    {
        return 'key-fob';
    }

    public function label(): string
    {
        return 'Key fob';
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return $user instanceof User && $user->key_fob_serial !== null;
    }

    public function codeLength(): int
    {
        return 6;
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        return false;
    }

    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        return $challenge->user instanceof User && Http::asForm()
            ->post('https://fobs.example.com/verify', ['user' => $challenge->user->email, 'code' => $answer])
            ->successful();
    }

    public function actions(): array
    {
        return [ReportLostFob::class];
    }
}
```

When a user logs in, Halogen asks each provider whether they turned it on. If they turned on several, they only need to pass one. Every try counts toward the five per minute.

Here is what each method does:

| Method | Does |
|---|---|
| `id` | Names the provider in URLs. Use a name in kebab case that no other factor has. |
| `label` | Gives the name that the user reads. |
| `isEnabled` | Says whether the user has turned this factor on. |
| `codeLength` | Says how many characters a code has. |

| `sendCode` | Gets ready to ask, for example by sending a code. |
| `verify` | Checks the answer. |

| `actions` | Adds buttons to the user's profile. |

If your provider sends a code, return `true` from `sendCode`. The page then offers to send another. To make the user wait, throw a `TooManyRequestsHttpException` with the seconds left.

:::warning
Accept each code only once. If you save a code yourself, save it in the cache under `$challenge->key('key-fob')`, which belongs to one user, panel and session.
:::

### Managing the factor on the profile

Your provider may add buttons to the profile, such as one to set the factor up. Return them from its `actions` method. Each is a [panel action](../actions/index.md), and Halogen asks the user to confirm who they are before it runs:

```php title="app/Admin/Actions/ReportLostFob.php"
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\PageAction;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Http;

/** @extends PageAction<Input> */
final class ReportLostFob extends PageAction
{
    public function ability(): string
    {
        return 'report-lost-fob';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(): ActionResult
    {
        Http::asForm()->throw()->post('https://fobs.example.com/replace', ['user' => Auth::user()?->email]);

        return ActionResult::success('A new fob is on its way.');
    }
}
```

A user only sees the actions that its `ability` allows. This means you may show **Set up** while the factor is off, and **Turn off** while it is on. For the code itself, use a [one-time code input](../forms/text-input.md), and check it before you save.

### Adding the factor to your panel

To offer your factor with the built-in ones, use the `provider` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\KeyFobs;
use App\Admin\Pages\ProfilePage;
use Halogen\Accounts\AppAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;

->profile(ProfilePage::class)
->multiFactorAuthentication(
    MultiFactorAuthentication::make()
        ->app(AppAuthentication::make()->recoverable())
        ->provider(KeyFobs::class),
);
```

## Asking for a code in your own pages

For an action of the panel, call `requiresPasswordConfirmation` on it, as the [profile page](profile.md#password-confirmation) shows. Before the action runs, a dialog asks for the user's factor, or for their password if they have none. The user may choose another of their factors in the dialog, or use a recovery code.

For a page of your own outside the panel, use Laravel's [`password.confirm` middleware](https://laravel.com/docs/authentication#password-confirmation), which asks for the password.

## Helping a user who lost their device

If a user has no phone and no recovery codes left, an admin has to clear their factors. This [record action](../actions/index.md) does so:

```php title="app/Admin/Actions/ResetSecondFactors.php"
use App\Models\User;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;

/** @extends Action<User> */
final class ResetSecondFactors extends Action
{
    public function ability(): string
    {
        return 'resetSecondFactors';
    }

    public function definition(Definition $action): Definition
    {
        return $action->requiresConfirmation();
    }

    public function handle(User $user): ActionResult
    {
        $user->resetMultiFactorAuthentication();

        return ActionResult::success("{$user->name} logs in with their password alone.");
    }
}
```

Only let admins run it, using the `resetSecondFactors` method of your user's policy. If you wrote a provider, clear what it saved too. The user then logs in with their password alone. If the panel requires a factor, they have to set one up again before they see anything else.

## Testing the login

In a test, you may go through the whole login by reading the code from the mail. If the login isn't what you test, you may say that the user already passed it:

```php title="tests/Feature/MultiFactorAuthenticationTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailAuthenticationCode;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('logs an admin in with an emailed code', function () {
    Notification::fake();
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    $challenge = '/admin/multi-factor-authentication/challenge';

    post('/admin/login', ['email' => $olivia->email, 'password' => 'password'])->assertRedirect($challenge);
    get($challenge)->assertOk();
    $code = Notification::sent($olivia, EmailAuthenticationCode::class)->value('code');
    post($challenge, ['provider' => 'email', 'code' => $code])->assertRedirect('/admin');

    get('/admin/orders')->assertOk();
});

it('opens the orders after the second step', function () {
    /** @var TestCase $this */
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $olivia->forceFill(['has_email_authentication' => true])->save();
    actingAs($olivia);

    $this->withSecondFactorPassed($olivia)->get('/admin/orders')->assertOk();
});
```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Factors | `multiFactorAuthentication` | Choose the factors to offer. |
| Passkey login | `passkeyLogin` | Let users log in without a password. |

These belong to the factors that you pass:

| Option | Method | Does |
|---|---|---|
| Authenticator app | `app` | Offer codes from an app. |
| Email | `email` | Offer codes by email. |
| Passkeys | `passkeys` | Offer passkeys. |
| Your own | `provider` | Offer a factor that you wrote. |
| Required | `required`, `requiredFor` | Ask everyone, or some users, to have one. |
| App's name | `brandName` | Name your panel in the app. |
| Recovery codes | `recoverable`, `recoveryCodeCount` | Give codes for a lost phone. |
| Fresh codes | `withoutRecoveryCodeRegeneration` | Remove the button that replaces them. |
| Code's life | `codeExpiry` | Choose how long an emailed code lasts. |
