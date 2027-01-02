# Profile

Let users edit their own details, change their password or email address, log out other devices, and delete their account.

## Introduction

A profile is the page where users edit their own account. You decide what it shows. Create one with this command:

```shell
php artisan make:halogen-page Profile --profile
```

It is a [page with a form](../panels/custom-pages.md). `mount` fills the form for the user who is logged in, and `submit` saves it. This one edits their name:

```php title="app/Admin/Pages/ProfilePage.php"
use App\Models\User;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\CurrentUser;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $data): Form
    {
        return Form::make([TextInput::make($data->name)->required()->maxLength(255)]);
    }

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name);
    }

    public function submit(ProfileData $data): Notification
    {
        $this->user?->forceFill(['name' => $data->name])->save();

        return Notification::make('Profile saved.')->status(Status::Success);
    }
}
```

```php title="app/Admin/Pages/ProfileData.php" preview="A profile form with one Name field holding Olivia Martin."
use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(public string $name) {}
}
```

Pass it to the panel's `profile` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;

->profile(ProfilePage::class);
```

The page becomes the first link of the user menu, and stays out of the sidebar.

Below your form, Halogen adds the sections that you don't have to write. Every profile has one to change the password, unless the panel is [without a password login](login.md#logging-in-without-a-password). [Second factors](multi-factor-authentication.md) and [account deletion](#delete-the-account) add theirs when you turn them on, and so does the switch of the [discussions' emails](../panels/collaboration.md#mute). A form of plain fields stands under the title "Your details". From three sections on, links at the top of the page lead to each one.

If your users connect scripts or AI clients, you may also add `AiAccess::make` to the form. It lists their [access tokens](../ai-and-api/access-tokens.md).

## Changing the password

In the "Update password" section, a user types their current password once and the one they want twice. The section has its own button, so it doesn't save the rest of the profile. The button sends a `PUT` request to `/admin/password`.

Changing the password logs the user out of their other devices. Pages outside the panel do the same if they use Laravel's `AuthenticateSession` middleware. Their access tokens and connected apps keep working. Only a [password reset](password-reset.md#access-tokens-and-connected-apps) ends those.

A user may try five times a minute, so nobody can guess the password at an unlocked computer.

## Logging out other devices

A user who lost a phone, or stayed logged in on a colleague's computer, may log it out from their profile. The "Devices" section lists where they are logged in. This device comes first, then the ones they used last. Each has its browser, its system, its IP address and the time it was last active. The section shows up to 50 devices and counts the rest.

The list reads Laravel's `sessions` table, so it needs the `database` session driver:

```ini {title=".env"}
SESSION_DRIVER=database
```

With another driver, the section has its button alone.

A session holds the ID of the user of your default guard. The list appears if the panel uses that guard and your other session guards have the same provider. Otherwise the section has its button alone.

**Log out other devices** asks for the user's password, then ends every session but this one. The tries count toward the five a minute of the password section. Pages outside the panel log the user out too if they use Laravel's `AuthenticateSession` middleware. Access tokens and connected apps keep working. A user without a password sees the list alone, and so does everyone if the panel is [without a password login](login.md#logging-in-without-a-password).

A few things about the list may surprise a user:

- A page that refreshes itself doesn't count as activity, so a device with an open tab may look idle.
- A device leaves the list when its session ends. If the user checked "Remember me" there, the browser logs them back in on the next visit. The button ends that too.
- Behind a load balancer, every device may have the same address. [Tell Laravel which proxies you trust](../production/deployment.md#trusting-your-proxy-and-hosts).
- A colleague who is [impersonating](impersonation.md) the user is one of the devices. They don't see the section themselves.

If a user finds a device that they don't know, they should change their password, which also logs out the other devices.

Halogen dispatches `OtherDevicesLoggedOut` when a user presses the button. It is in `Halogen\Events`.

### Hiding the devices

If several people share an account, each of them would see the others' addresses and could log them out. You may leave the section out using `withoutDevices`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;

->profile(ProfilePage::class)
->withoutDevices();
```

## Asking for the current password

You may ask for the password before some fields of your form change, such as the email address. Add a password field and call `currentPassword` on it. Halogen then compares what the user types with their password:

```php title="app/Admin/Pages/ProfilePage.php"
use App\Models\User;
use Halogen\Accounts\EmailChange;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Status;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\CurrentUser;

use function Halogen\Form\field;

/** @extends FormPage<ProfileData> */
final class ProfilePage extends FormPage
{
    protected string $data = ProfileData::class;

    public function __construct(#[CurrentUser] private readonly ?User $user) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
            TextInput::make($data->email)->email()->required()->maxLength(255),
            TextInput::make($data->input('current_password'))
                ->password()
                ->currentPassword()
                ->hint('Required to change your email')
                ->requiredWhen(field($data->email)->eq($this->user->email ?? '')->not()),
        ]);
    }

    public function mount(): ?ProfileData
    {
        return $this->user === null ? null : new ProfileData($this->user->name, $this->user->email);
    }

    public function submit(ProfileData $data): Notification
    {
        if ($this->user === null) {
            throw new AuthorizationException;
        }
        EmailChange::request($this->user, $data->email);
        $this->user->forceFill(['name' => $data->name])->save();

        return Notification::make('Profile saved.')->status(Status::Success);
    }
}
```

```php title="app/Admin/Pages/ProfileData.php" preview="A profile form with Name holding Olivia Martin, Email holding admin@example.com and an empty Current password field with the hint Required to change your email"
use Halogen\Action\Input;

final readonly class ProfileData implements Input
{
    public function __construct(
        public string $name,
        public string $email,
    ) {}
}
```

A user who only edits their name can leave the field empty. When the address changes, `requiredWhen` requires it. These checks share the five tries a minute with the password section.

Someone without a password doesn't see this field, and neither does anyone if the panel is [without a password login](login.md#logging-in-without-a-password). They [confirm it's them](#what-counts-as-a-confirmation) in another way: Halogen sends them to `/admin/confirm-password`, which leads back to the form.

To check a password in your own code, use Laravel's `current_password` validation rule.

## Email changes

The sample above doesn't save the address at once. It calls `EmailChange::request`, and the user keeps their old address until they prove that the other one is theirs. Turn this on using `emailChangeVerification`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;

->profile(ProfilePage::class)
->emailChangeVerification();
```

Halogen sends two emails from the queue, so [run a worker](../production/queues-and-files.md):

- The address that the user asked for gets a link that confirms the change. It works for one hour, and only for the user who asked.
- The old address gets a link that cancels the change, or undoes it. It works for 24 hours, without logging in. If someone else asked for the change, the owner of the account can take the old address back.

A user may ask for two changes a minute. The links may be opened six times a minute for one user, and six times from one network. Keep a unique index on the column. If a colleague already has the address, the request gets the same answer and the link then says that it has expired, so nobody learns who has an account.

The request needs the password that the user has just typed in the form, as in the sample, or a [recent confirmation](#password-confirmation).

Once the user opens the link, Halogen saves the address and the time it was verified, so your user model needs no method for it.

The emails are the `EmailChangeLink` and `EmailChangeNotice` notifications in `Halogen\Accounts`. To write your own, pass a closure to their `toMailUsing` method.



The model must [say who is verified](registration.md#preparing-the-user).

:::warning
Save the verification time together with the address. If you ever change an address without this flow, empty `email_verified_at` in the same write. Otherwise the user counts as verified for an address that nobody checked.
:::

If the panel uses [email verification](registration.md#email-verification) and you save an unverified address yourself, the user gets a verification link right away.

### Testing an email change

Your test may open both links. This one checks that the address changes only after the link is opened:

```php title="tests/Feature/ConfirmedAddressTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Accounts\EmailChangeLink;
use Halogen\Events\EmailChanged;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Notification;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\patch;

it('keeps the old address until the link is opened', function () {
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    Notification::fake();
    Event::fake([EmailChanged::class]);
    actingAs($sam);

    patch('/admin/profile', ['name' => $sam->name, 'email' => 'sam@shop.test', 'current_password' => 'password'])
        ->assertRedirect('/admin/profile');
    expect($sam->refresh()->email)->not->toBe('sam@shop.test');

    Notification::assertSentOnDemand(EmailChangeLink::class, function (EmailChangeLink $mail): bool {
        get($mail->url)->assertRedirect('/admin');

        return $mail->email === 'sam@shop.test';
    });
    expect($sam->refresh()->email)->toBe('sam@shop.test');
    Event::assertDispatched(fn (EmailChanged $event): bool => $event->actor === $sam->id);
});
```

Halogen dispatches `EmailChangeRequested`, `EmailChanged` and `EmailChangeReverted`. They are in `Halogen\Events`.

## Asking for the password before an action

Before something that can't be undone, you may want to be sure who is at the computer. `requiresConfirmation` only asks whether to go on. To make the user prove who they are, call `requiresPasswordConfirmation`:

```php title="app/Admin/Actions/CancelOrder.php" preview="A Cancel order confirmation for order 10265, saying The order will be marked as cancelled, with Cancel and red Cancel order buttons."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

/** @extends Action<Order, NoInput> */
final class CancelOrder extends Action
{
    public function ability(): string
    {
        return 'cancel';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::CircleX)
            ->color(Color::Danger)
            ->requiresConfirmation()
            ->modalDescription('The order will be marked as cancelled.')
            ->requiresPasswordConfirmation();
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Cancelled])->save();

        return ActionResult::success("Order #{$order->number} cancelled.");
    }
}
```

When the user presses **Cancel order**, a dialog asks for their password where they are. A right password closes the dialog and runs the action, with what they typed in its form and the records they selected. A wrong one shows its error in the dialog. If they close the dialog, the action doesn't run and its form stays as it was.

The server checks the confirmation again on every run, after the action's policy. If the confirmation ran out before the action arrived, it sends the user to the page at `/admin/confirm-password`, which leads back to the action. Changing a second factor, [connecting an AI client](../ai-and-api/oauth.md) and an action in a [notification](../panels/notifications.md) use this page too. A JSON request gets a `423`.

### What counts as a confirmation

Halogen asks each user for the strongest proof they have:

- A user with a [second factor](multi-factor-authentication.md) uses it.
- A user without one enters their password.
- A user with neither, such as one who came through [social login](social-login.md), needs a recent login. So does everyone without a second factor if the panel is [without a password login](login.md#logging-in-without-a-password).

"Remember me" doesn't count as a login here. Neither does [impersonating](impersonation.md) the user.

A user may try five times a minute from one network, and 20 times in ten minutes from all networks together. A right answer clears both counts. Wrong answers also count for the network as a whole. This count is separate from its [failed logins](login.md#limit-failed-logins), but has the same limit.

### Changing how long it lasts

By default, a confirmation lasts three hours in the same session. You may change that using `passwordConfirmation` on the panel, or for the whole application with `password_timeout` in `config/auth.php`. Here it lasts 15 minutes:

```php title="app/Providers/AdminPanelProvider.php"
->passwordConfirmation(seconds: 15 * 60);
```

The shortest time is one second. With less, the method throws an exception.

### Testing a confirmation

Halogen dispatches `PasswordConfirmed` and `PasswordConfirmationFailed` from `Halogen\Events`. This test confirms a password and looks for the event:

```php title="tests/Feature/ConfirmPasswordTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\PasswordConfirmed;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\post;

it('confirms the logged-in user with their password', function () {
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([PasswordConfirmed::class]);
    actingAs($staff);

    post('/admin/confirm-password', ['password' => 'password'])->assertRedirect('/admin');

    Event::assertDispatched(fn (PasswordConfirmed $event): bool => $event->actor === $staff->id);
});
```

## Deleting the account

You may let users delete their own account from their profile using `accountDeletion`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ProfilePage;

->profile(ProfilePage::class)
->accountDeletion();
```

The profile then has a "Delete account" section. Before it deletes anything, Halogen asks "Delete your account?" and for a [confirmation of who they are](#what-counts-as-a-confirmation). Afterwards the user is logged out and returns to the login page.

The panel needs a profile for this. Without one, the panel shows an error.

:::warning
Deleting a user also deletes every record whose foreign key cascades. Check your own tables before you turn this on.
:::

Halogen [erases the user from its own tables](../production/personal-data.md#removing-a-user): it deletes what is theirs, such as their notifications and access tokens, empties their messages in the discussions, and takes their ID out of the activity log.

If a foreign key refuses the deletion, the account stays and the user reads that it is still in use.

### Choosing who may delete their account

Use `accountDeletionFor` instead to let a policy decide. Name an ability of the user model's policy, or a gate. In this store the staff may leave, but an admin has to ask another admin:

```php title="app/Providers/AdminPanelProvider.php"
->profile(ProfilePage::class)
->accountDeletionFor('deleteOwnAccount');
```

```php title="app/Policies/UserPolicy.php"
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class UserPolicy
{
    public function deleteOwnAccount(User $user): Response
    {
        return $user->isAdmin()
            ? Response::deny('Ask another admin to close your account.')
            : Response::allow();
    }
}
```

A user who may not delete their account sees your reason in place of the button. If they send the request anyway, they get a `403`. So does anyone who is impersonating another user.

### Cleaning up first

You may want to keep what the user worked on. Pass a closure to `onAccountDeletion`, which runs before Halogen deletes the user. The panel still needs `accountDeletion` or `accountDeletionFor`. This one hands the user's orders to another admin:

```php title="app/Providers/AdminPanelProvider.php"
use App\Enums\Role;
use App\Models\Order;

->profile(ProfilePage::class)
->accountDeletion()
->onAccountDeletion(function (User $user): void {
    $admin = User::query()->where('role', Role::Admin)->whereKeyNot($user->id)->firstOrFail();
    Order::query()->whereBelongsTo($user)->update(['user_id' => $admin->id]);
});
```

Everything runs in one database transaction. If your code throws an exception, the account stays and so do the orders. That also happens here when there is no other admin.

Halogen dispatches `Halogen\Events\AccountDeleted` once the account is gone.

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Profile page | `profile` | Choose the page where users edit their account. |
| Email change | `emailChangeVerification` | Keep the old address until the other one is confirmed. |
| Confirmation time | `passwordConfirmation` | Set how long a confirmation lasts. |
| Devices | `withoutDevices` | Leave out the devices that the user is logged in on. |
| Account deletion | `accountDeletion`, `accountDeletionFor` | Let users delete their account, or let a policy decide. |
| Cleanup | `onAccountDeletion` | Run your code before the user is deleted. |

You use these on the form, on an action, on your user model or in your own code:

| Option | Method | Does |
|---|---|---|
| Password field | `currentPassword` | Compare a field with the user's password. |

| Address request | `EmailChange::request` | Send the two links. |

| Action | `requiresPasswordConfirmation` | Ask for the password before an action. |

| Access tokens | `AiAccess` | List the user's tokens and AI clients. |
