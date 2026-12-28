# Users

Decide who may open your panel, and choose the login, account and store features your team needs.

## Introduction

This section is about the people who use your panel: how they log in, what each of them may do, and which records they see.

Your panel uses the users that your application already has. It logs them in through the default guard of `config/auth.php`. To use another one, name it with the panel's `guard` method. You say who may open the panel, then add the account pages that your team needs. Here, your team may also reset a forgotten password and edit their profile:

```php title="app/Providers/AdminPanelProvider.php" preview="The login form of the panel, with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."
use App\Admin\Pages\ProfilePage;

->passwordReset()
->profile(ProfilePage::class);
```

You don't have to write a login page. Every panel comes with one, and a guest sees it before any protected page. You may also [open some pages to guests](authorization.md#guest-access), or use [your application's login page](login.md#using-your-applications-login-page) instead.

### Users in a table of their own

What the panel keeps for a user, such as a saved view, has a foreign key to the table of your users.

The migrations take the table and the type of the key from the model of the panel's guard. If your admins have a guard and a table of their own, call `guard('admin')` on the panel before you run `php artisan migrate`.

If you change the guard later, the foreign key still points at the first table. The panel's test and `php artisan halogen:doctor` name each such key. [Drop it in a migration](../prologue/upgrade/0-9.md#checking-the-foreign-keys-to-your-users).

Drop the key too if two panels with users in different tables save their views. The rows then stay when you delete a user, so delete them in the same place.

Laravel's [notifications table](../panels/notifications.md#database) and the tables of the [access tokens](../ai-and-api/access-tokens.md) and of [OAuth](../ai-and-api/oauth.md) hold the model's name beside the key. If the keys are UUIDs, write `uuidMorphs` in place of `morphs` in their migrations.

## Panel access

A user of your application can't open the panel until you let them in. You decide who may, with an ability that you define on Laravel's gate. This one lets in the admins and the staff:

```php title="app/Providers/AppServiceProvider.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('open-admin', fn (User $user): bool => in_array($user->role, [Role::Admin, Role::Staff], true));
    }
}
```

Pass the name of the ability to `accessFor` when you create the panel:

```php title="app/Providers/AdminPanelProvider.php"
->accessFor('open-admin');
```

Halogen checks the rule at login and on every request to a protected page. If you take a colleague off the team, they lose the panel on their next click, even with the page open.

If your rule refuses someone at login, they read the same message as for a wrong password. This way the form never tells a stranger which accounts exist. While `APP_DEBUG` is on, the message says that your rule refused them. In production, you may read [the real reason](../reference/events.md#reading-why-a-login-failed) in your log.

### Explaining a refusal

Someone may already be logged in through another part of your application. If your rule refuses them, the panel answers with a `403` page. You may tell them why using `Response::deny`:

```php title="app/Providers/AppServiceProvider.php"
use App\Enums\Role;
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('open-admin', fn (User $user): Response => $user->role === Role::Admin
            ? Response::allow()
            : Response::deny('Only an admin may use this panel.'));
    }
}
```

To answer with another status, return `Response::denyWithStatus`, as in `Response::denyWithStatus(410)`. To hide that the panel exists, `Response::denyAsNotFound()` answers with a `404`.

### Opening a panel during development

While you build a panel, you may want to let in anyone with an account, but only in the local and testing environments. Check the environment in the rule. This one also asks for a verified email address:

```php title="app/Providers/AppServiceProvider.php"
use App\Models\User;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('open-admin', fn (User $user): bool => $this->app->environment('local', 'testing')
            && $user->email_verified_at !== null);
    }
}
```

### Testing the rule

Test this rule, as it guards the whole panel. Request a page as a member of the staff, then as a guest:

```php title="tests/Feature/PanelAccessTest.php"
use App\Enums\Role;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;

it('lets the whole team in', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();

    actingAs($staff)->get('/admin/orders')->assertOk();
});

it('sends a guest to the login page', function () {
    get('/admin/orders')->assertRedirect('/admin/login');
});
```

## Deciding what each user may do

Once a user is in, your policies decide what they may do. In a store, for example, the staff may ship an order while only an admin may change a product.

- [Authorization](authorization.md) shows how to limit the records, the fields and the actions that a user reaches.
- [Policies](policies.md) lists the method behind each operation, such as creating or deleting a record.

## Accounts

You turn on each account page with a method of the panel. Add the ones that your team needs:

- [Login](login.md): change the form and its limits, or use your application's own login page.
- [Registration](registration.md): let colleagues create their own account and verify their email address.
- [Password Reset](password-reset.md): email a link to someone who forgot their password.
- [Inviting Colleagues](inviting-colleagues.md): create an account for someone and email them an invitation.
- [Profile](profile.md): let users edit their details, change their password and delete their account.
- [Social Login](social-login.md): add buttons for GitHub, Google and other providers.
- [Company Login](company-login.md): use the accounts and the groups of your company.
- [Multi-Factor Authentication](multi-factor-authentication.md): ask for a code or a passkey as a second step.
- [Impersonation](impersonation.md): let an admin see the panel as a colleague does.

Without a registration page or an invitation, you create each account with the [`make:halogen-user` command](../getting-started/installation.md#creating-a-user) or in your own code.

## Several stores in one panel

If your users work for more than one store, [tenancy](tenancy.md) keeps the records of each store apart. You may then let users open a store themselves, give each store its own domain and [charge for it](tenant-domains-and-billing.md).

## Available methods

| Option | Method | Does |
|---|---|---|
| Access rule | `accessFor` | Decide who may open the panel. |
| Refusal | `Response::deny`, `Response::denyWithStatus`, `Response::denyAsNotFound` | Refuse a user with a reason. |
