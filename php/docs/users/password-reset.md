# Password Reset

Email a link to someone who forgot their password, and change the two pages that lead to a new one.

## Introduction

If someone forgets their password, you may let them choose another one. Call the `passwordReset` method on your panel:

```php title="app/Providers/AdminPanelProvider.php" preview="A form with one Email address field, which asks for a password reset link."
->passwordReset();
```

The login page then shows a "Forgot password?" link, which opens this form at `/admin/forgot-password`. The user enters their email address and gets a link to a page where they set a new password.

Halogen keeps the tokens where Laravel's password broker does, in the `password_reset_tokens` table that comes with a Laravel application.

## Telling Halogen where to send the link

Halogen emails the user, so it needs their address. Laravel's own user model has everything for this. If yours is another class, implement `Illuminate\Contracts\Auth\CanResetPassword` on it, and use the `Notifiable` trait.

The email is queued. Set up your application's mail and [run a queue worker](../production/queues-and-files.md), or nothing arrives.

:::warning
The link takes its host from the request. Turn on Laravel's `trustHosts` in `bootstrap/app.php`, so that a forged request can't put another host in it.
:::

If your panel has a guard of its own, `auth.passwords` in `config/auth.php` needs a broker for that guard's provider.

## What the user sees

After a valid address, the form gives way to this answer: "If sam@example.com has an account, a reset link is on its way", with the address they entered. The answer is the same if no account has the address, or if your [access rule](index.md#panel-access) refuses the user. It also takes at least [the time you set for logins](login.md#make-every-attempt-take-as-long). The user may then send the link again, or enter another address.

The link works once, for 60 minutes. After that, the page offers to send another one. A user gets at most one email a minute, and each link replaces the one before it. You may change both times with `expire` and `throttle` in `config/auth.php`.

When the password is saved, the user is logged out of the panel on every device and returns to the login page. Pages outside the panel do the same if they use Laravel's `AuthenticateSession` middleware.

Both forms have a limit. One network may send each of them twice a minute, and the second form may only be sent twice a minute for one address.

### Access tokens and connected apps

A reset also ends the user's [access tokens](../ai-and-api/access-tokens.md) and disconnects their [connected apps](../ai-and-api/oauth.md). This covers every panel that these users log in to, not only the one with the reset page. A script or an app is refused at its next call, and it can't renew its access.

Why? People often reset a password because someone else got into their account. That person may have created a token of their own, which would keep working after the password changed.

If anything ended, the login page tells the user: "Your access tokens and connected apps have stopped working. Set up again the ones you still need." The [activity log](../resources/activity-log.md#changes-to-an-account) has an entry for each one.

[Changing the password](profile.md#changing-the-password) on the profile keeps them, because the user has just typed their old password.

:::warning
Halogen only does this for a reset on the panel's own page. If your application has another reset page, or lets an admin set a colleague's password, [revoke the tokens in your code](../ai-and-api/access-tokens.md#revoking-tokens-in-code).
:::

If a script must keep working whatever happens to a colleague's password, create its token as a user made for that script.

## Changing the forms

You may replace both pages, the same way you [change the login form](login.md#changing-the-login-form). Extend `RequestPasswordReset` for the first one. Its `email` method gives you the panel's own field:

```php title="app/Admin/Pages/ForgotPassword.php" preview="An information notice headed Use your work address, saying The link goes to the address you log in with, above the Email address field."
use Halogen\Accounts\RequestPasswordReset;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Schema\Status;

final class ForgotPassword extends RequestPasswordReset
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Callout::make('Use your work address')->description('The link goes to the address you log in with.')->status(Status::Info),
            $this->email($columns),
        ])->columns(1);
    }
}
```

Extend `ResetPassword` for the second one. Its `email`, `password` and `passwordConfirmation` methods give you the fields:

```php title="app/Admin/Pages/NewPassword.php" preview="A form with a read-only Email address, a New password field with the line Choose a strong password under it, and a Confirm password field."
use Halogen\Accounts\ResetPassword;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;

final class NewPassword extends ResetPassword
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->email($columns),
            $this->password($columns)->helperText('Choose a strong password.'),
            $this->passwordConfirmation($columns),
        ])->columns(1);
    }
}
```

The address comes from the link, so the user can't change it.

Then pass both pages to `passwordResetPages`. It turns password reset on, so you don't need `passwordReset` as well:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ForgotPassword;
use App\Admin\Pages\NewPassword;

->passwordResetPages(ForgotPassword::class, NewPassword::class);
```

Keep the email field on the first page, and both password fields on the second. Without them, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

### Checking the request first

Each page may refuse a request, as a [login page](login.md#checking-the-request-first) can. Use the page's `authenticate` method. This store only sends links to people in its office:

```php title="app/Admin/Pages/ForgotPassword.php"
use Halogen\Accounts\RequestPasswordReset;
use Halogen\Action\Input;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

final class ForgotPassword extends RequestPasswordReset
{
    private const string OFFICE = '203.0.113.10';

    public function authenticate(Request $request, Input $data): void
    {
        if ($request->ip() !== self::OFFICE) {
            throw ValidationException::withMessages(['email' => 'Ask for a link from the office.']);
        }
    }
}
```

On the first page, the check runs before Halogen looks for the account. On the second, it runs before Halogen checks the link.

Each page may also have [fields of its own](login.md#asking-for-something-else). The check reads their values from the request. Don't name one `email`, or on the second page `password`, `password_confirmation` or `token`, because the panel uses these names.

## Listening for resets

You may listen for Laravel's own events, which are in `Illuminate\Auth\Events`:

- `PasswordResetLinkSent` when a link goes out, so never for an unknown address.
- `PasswordReset` once a password is saved.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Password reset | `passwordReset` | Add the two pages and the link on the login page. |
| Pages of your own | `passwordResetPages` | Use your own forms. |

A page of your own has these:

| Option | Method | Does |
|---|---|---|
| First page | `RequestPasswordReset` | Declare the page that asks for a link. |
| Second page | `ResetPassword` | Declare the page that sets the password. |
| Extra fields | `$columns->input()` | Declare fields of your own. |
| Form | `form` | Arrange the fields. |
| Check | `authenticate` | Refuse a request first. |
