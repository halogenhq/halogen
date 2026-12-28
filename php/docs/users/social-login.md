# Social Login

Add GitHub, Google, Microsoft or another provider to your login page, and decide which user each account belongs to.

## Introduction

If your team already has accounts with GitHub, Google or Microsoft, you may let them log in with those. Pass the providers to the `socialLogin` method of your panel:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Accounts\SocialProvider;

->socialLogin([SocialProvider::make('github'), SocialProvider::make('google')]);
```

The [login page](login.md) then shows a button for each one, such as "Continue with GitHub". It must be the panel's own login page, so you can't combine social login with `withoutLogin`.

The buttons need [Laravel Socialite](https://laravel.com/docs/13.x/socialite), which you install with `composer require laravel/socialite`. Pass the name of a Socialite driver to `SocialProvider::make`, such as `github`, `google` or `gitlab`. You may also [add another one](#adding-another-provider).

Two things are left to do: register your application with the provider, and tell Halogen which user an account belongs to.

## Registering your application

The provider asks for the address that users return to, often called the callback URL. The name of the provider is part of it. For GitHub, a panel at `/admin` uses this one:

```text
https://shop.example.com/admin/auth/github/callback
```

The provider then gives you a client ID and a secret. Put them in your `.env` file:

```dotenv
GITHUB_CLIENT_ID=
GITHUB_CLIENT_SECRET=
```

Then give each provider its keys in your configuration:

```php title="config/services.php"
return [
    'github' => [
        'client_id' => env('GITHUB_CLIENT_ID'),
        'client_secret' => env('GITHUB_CLIENT_SECRET'),
        'redirect' => null,
    ],
    'google' => [
        'client_id' => env('GOOGLE_CLIENT_ID'),
        'client_secret' => env('GOOGLE_CLIENT_SECRET'),
        'redirect' => null,
    ],
];
```

Socialite needs the `redirect` key, and `null` is enough for the panel.

A button only shows once you set the client ID and the secret of its provider. You may leave them out on your own machine.

Halogen builds the callback URL itself, so `redirect` stays free for the rest of your application. If you have several panels, register the URL of each one with the provider.

## Finding the user

Halogen never creates an account from a social login. Your user model says which user the account belongs to. Implement `Halogen\Accounts\HasSocialLogin`. Its `findForSocialLogin` method receives the account as a `Halogen\Accounts\SocialAccount`:

```php title="app/Models/User.php"
use Halogen\Accounts\SocialAccount;

public static function findForSocialLogin(SocialAccount $account): ?self
{
    if ($account->verifiedEmail === null) {
        return null;
    }
    $user = self::query()->where('email', $account->verifiedEmail)->first();
    if ($user !== null && $user->email_verified_at === null) {
        $user->forceFill(['password' => null, 'email_verified_at' => now()])->save();
    }

    return $user;
}
```

The provider proves that the address belongs to the user. If your own application never verified it, the sample marks it as verified and removes the old password, so the `password` column may be empty.

If nobody matches, return `null`. The user goes back to the login page and reads "No account uses this login. Try another way to log in."

:::warning
Only match an address that the provider has verified, using `$account->verifiedEmail`. An unverified address may belong to someone else. The safest choice is to store the provider's name and its user ID on your user, and match those. `SocialAccount` has them as `provider` and `id`.
:::

For GitHub and Google, `verifiedEmail` holds the address that the provider has verified. For any other provider it is `null`, unless the provider's answer has `email_verified` set to `true`. Match the provider and the user ID there.

The provider may send more than the address, such as the groups of the user. You find everything it sent in `$account->raw`. [Company Login](company-login.md#giving-each-group-a-role) uses it to give each group a role.

The rest works like any other login. Your [access rule](index.md#panel-access) and [second factors](multi-factor-authentication.md) apply, and refused logins count toward the [same limits](login.md#limit-failed-logins). They count for the account at the provider, such as `github:1234`, in place of a login name.

## Changing a button

By default, a button shows the name of its provider and no icon. You may change the name using `label` and add an icon using `icon`. To ask the provider for more than it shares by default, use `scopes`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Accounts\SocialProvider;
use Halogen\Schema\Icon;

->socialLogin([
    SocialProvider::make('google')->label('Shop account')->icon(Icon::KeyRound),
    SocialProvider::make('gitlab')->label('GitLab')->scopes(['read_api']),
]);
```

These scopes are added to the ones that Socialite already asks for.

## Adding another provider

Socialite comes with drivers for GitLab, Bitbucket, Slack and others, and the community has [many more](https://socialiteproviders.com), such as Microsoft. Install the driver, add its keys to `config/services.php` and pass its name to `SocialProvider::make`. The driver must use OAuth 2.

To register a driver that you wrote yourself, use `Socialite::extend`, as the [Socialite docs](https://laravel.com/docs/13.x/socialite) explain.

If you don't set a label, the button shows the provider's name as you wrote it.

Name each provider once, in small letters with hyphens, such as `my-company`. With another kind of name, or with the same one twice, the panel's test fails, and the panel shows an error while `APP_DEBUG` is on. An empty list is always an error.

## Available methods

| Option | Method | Does |
|---|---|---|
| Providers | `socialLogin` | Add the buttons to the login page. |
| Built-in provider | `SocialProvider::make` | Use a provider that Laravel knows. |
| Other provider | `SocialProvider::make` | Use a provider that you registered. |
| Label | `label` | Name the provider on its button. |
| Icon | `icon` | Add an icon to the button. |
| Scopes | `scopes` | Ask the provider for more. |
| Provider name | `$provider->name` | Read the name of a provider. |
| Sent data | `$account->raw` | Read everything that the provider sent. |
| Matching user | `findForSocialLogin` | Find the user of an account. |
