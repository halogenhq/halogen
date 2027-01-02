# Impersonation

Let an admin open the panel as a colleague, and return to their own account when they are done.

## Introduction

A colleague says that a button is missing. Instead of asking for a screenshot, an admin may open the panel as that colleague and look for themselves.

Impersonation is off by default. You turn it on using the panel's `impersonation` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\TeamResource;

->impersonation()
->resources([TeamResource::class]);
```

You also need to say who may do it, and to add a button to your list of users. The next two sections show how.

## Choosing who may impersonate

You decide this on your user model, by implementing `Halogen\Accounts\HasImpersonation`. In this example, only the admins may act as someone else:

```php title="app/Models/User.php"
use App\Enums\Role;

public function canImpersonate(): bool
{
    return $this->role === Role::Admin;
}
```

The interface has a second method, `canBeImpersonated`, which the next section shows. If impersonation is on and your user doesn't implement the interface, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

### Protecting some users

The `canBeImpersonated` method says whether others may act as this user. Return `false` for everyone who may impersonate, so that an admin can't act as another admin.

In this example, only the staff may be impersonated, whatever roles you add later:

```php title="app/Models/User.php"
public function canBeImpersonated(): bool
{
    return $this->role === Role::Staff;
}
```

Three rules always apply:

- The colleague must be allowed to [open the panel](index.md#panel-access).
- A user can't act as themselves.
- Nobody may start a second impersonation during the first.

## Adding the button

Add the `ImpersonateAction` to the resource of your panel's users, beside its other actions:

```php title="app/Admin/TeamResource.php"
use App\Models\User;
use Halogen\Action\EditAction;
use Halogen\Action\ImpersonateAction;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<User> */
#[Slug('team')]
final class TeamResource extends Resource
{
    protected string $model = User::class;

    public function recordTitle(Columns $user): Column
    {
        return $user->name;
    }

    public function form(Columns $user): Form
    {
        return Form::make([TextInput::make($user->name)->required()->maxLength(255)]);
    }

    public function table(Columns $user): Table
    {
        return Table::make([
            TextColumn::make($user->name)->searchable(),
            TextColumn::make($user->email),
        ])->recordActions([EditAction::make(), ImpersonateAction::make()]);
    }
}
```

```php title="app/Policies/UserPolicy.php" preview="A team list with a mask button in each row, which logs in as that member."
use App\Models\User;

/** Admins look after the team, whose members join and leave elsewhere. */
final class UserPolicy
{
    public function viewAny(User $user): bool
    {
        return $user->isAdmin();
    }

    public function view(User $user, User $member): bool
    {
        return $user->isAdmin();
    }

    public function create(User $user): bool
    {
        return false;
    }

    public function update(User $user, User $member): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, User $member): bool
    {
        return false;
    }
}
```

The action only works on this resource, as it needs a user of the panel. If you add it to another resource, or if impersonation is off, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

A click opens the panel as the colleague, through a signed link. The link works for one minute, and only for the admin who pressed the button. Halogen checks every rule again as it opens. Each admin may open six of these links per minute, and so may all the admins on one network together.

## Working as a colleague

While an admin acts as a colleague, a banner on every page says **Acting as Sam Rivera**. The panel shows what the colleague sees: their policies, their records and their menu.

The admin isn't asked for the colleague's [second factor](multi-factor-authentication.md) in the panel where they started. An action that [asks who the user is](profile.md) still asks for the colleague's second factor, or for their password if they have none, so the admin can't run it. The admin also can't see or log out the colleague's [devices](profile.md#devices), delete the colleague's account, [allow an app](../ai-and-api/oauth.md) or use the [assistant](../ai-and-api/index.md).

To go back, the admin presses **Return to your account** in the banner, which leads back to the panel where they started. Logging out instead ends the whole session.

Halogen also checks the admin's own account on every request. If their password changes, or they may no longer impersonate or open the panel where they started, the session ends. This also applies while they work in another panel.

## Keeping a record

Halogen dispatches an `ImpersonationStarted` event and an `ImpersonationStopped` event. Both hold the ID of the admin as `actor` and of the colleague as `impersonated`, and the [events page](../reference/events.md) lists their other fields.

The [activity log](../resources/activity-log.md) keeps who acted as whom. What the admin does as the colleague is in the log under both names, such as "Sam Rivera, by Minh Nguyen". In your own code, [the origin](../reference/events.md#reading-the-origin) of an event holds the admin's ID.

Neither switch counts as a login, so Laravel's `Login` event isn't dispatched.

## Testing it

You may write a test that acts as a colleague, goes back, and checks that the events were dispatched:

```php title="tests/Feature/ImpersonationTest.php"
use App\Enums\Role;
use App\Models\User;
use Halogen\Events\ImpersonationStarted;
use Halogen\Events\ImpersonationStopped;
use Illuminate\Support\Facades\Event;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertAuthenticatedAs;
use function Pest\Laravel\delete;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('returns an admin from the account of a colleague', function () {
    $olivia = User::query()->where('role', Role::Admin)->firstOrFail();
    $sam = User::query()->where('role', Role::Staff)->firstOrFail();
    Event::fake([ImpersonationStarted::class, ImpersonationStopped::class]);
    actingAs($olivia);

    $link = (string) post("/admin/team/{$sam->id}/actions/impersonate")->headers->get('Location');
    get($link)->assertRedirect('/admin');
    assertAuthenticatedAs($sam);
    Event::assertDispatched(fn (ImpersonationStarted $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);

    delete('/admin/impersonation')->assertRedirect('/admin');
    assertAuthenticatedAs($olivia);
    Event::assertDispatched(fn (ImpersonationStopped $event): bool => $event->actor === $olivia->id && $event->impersonated === $sam->id);
});
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Turn it on | `impersonation` | Let users of the panel act as others. |
| Who may | `canImpersonate` | Choose who may act as someone else. |
| As whom | `canBeImpersonated` | Choose the users they may act as. |

| Button | `ImpersonateAction` | Start from the list of users. |
