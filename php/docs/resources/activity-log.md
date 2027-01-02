# Activity Log

Keep a history of who changed each record, show it on the record's page and restore earlier values.

## Introduction

The activity log keeps a history of what your team does in the panel. Each entry says who changed which record, when, and which values they changed. An order shows its history on its View page, so your team can answer "who changed this total?" without asking around.

The log covers these events:

- creating, updating, deleting and restoring a record
- attaching and detaching records in a [relation manager](managing-relationships.md)
- [reordering](../tables/reordering.md) the records of a list
- saving a [page with a form](../panels/custom-pages.md)
- running an action, on a record or on a whole page
- starting and finishing an import, and downloading an export
- failing to delete the files of a record that's gone
- being refused access, if the user is signed in
- signing in and out, a failed second step, and every [change to how a user signs in](#changes-to-an-account)

An entry says what happened, such as "Deleted" or "Restored". For an action of your own, it says "Ran Cancel order", or the words that you give with [`pastLabel`](../actions/index.md#naming-what-it-did).

While an admin [acts as a colleague](../users/impersonation.md), each entry names both: "Sam Rivera, by Minh Nguyen".

An entry also keeps the [title of its record](labels-and-urls.md#name-individual-records), such as "Order 1042". The title stays readable after someone deletes the record.

An entry names the resource by its whole slug. A resource in a [cluster](../panels/navigation.md) has the cluster's slug first, as in `catalog/products`. A [nested resource](nested-resources.md) has its parent's, as in `orders/order-items`.

Each write leaves one entry. When someone deletes ten selected records, each record has an entry of its own that says "Deleted with 9 other records". When someone moves a record in a list, only that record has an entry, and not the ones that made room for it.

If a write is inside a database transaction that is undone, it leaves no entry.

### Items and related records

Many forms edit more than the record itself. An order has items, and a post has tags. When someone saves the order, the entry says what they did to each item:

- "Item 2: Quantity 5 → 8", when they change a value of an item
- "Added Desk lamp" or "Removed Desk lamp", when they add or remove an item
- "Changed the order", when they only move items

An item goes by its label in the form, or else by its place in the list. An entry shows up to ten changed items, and a button shows the others.

A field that chooses related records shows their titles: "Added Rust, Go" for tags, and "Lan Phan → Minh Nguyen" for a reviewer. The entry keeps the titles, so you can still read what a deleted tag was called.

A [relation manager](managing-relationships.md) works the same way. When someone attaches two tags to a post, the post's history says "Added Rust, Go" under the manager's title, "Tags". Detaching them says "Removed Rust, Go". Each attach is one entry, however many records it adds, and so is detaching several selected records. The tags' own histories don't change.

The history covers relationships with a join table. If the related records hold the key of their owner, as an order's payments do, associating one changes that record, so the entry is in its own history. The history doesn't tell the values of the join table's other columns.

### Changes to an account

Someone who takes over an account often changes its password or adds a passkey of their own. The log tells you what changed, when and from which IP address, so an admin can answer "who turned off my second factor?":

| Entry | Written when | Also holds |
|---|---|---|
| Changed their password | A user sets a new password on their [profile](../users/profile.md). | |
| Reset their password | A user sets one through a [reset link](../users/password-reset.md). | |
| Turned on two-factor authentication, Turned off two-factor authentication | A user changes their [second factors](../users/multi-factor-authentication.md). | Which factor |
| Failed the second step of a login | Someone gives the right password and then a wrong code or passkey. Further wrong answers in the same login add no entry. | Which factor |
| Replaced their recovery codes | A user asks for a fresh set. | |
| Added a passkey, Removed a passkey | A user changes their passkeys. | |
| Asked to change their email address | The new address gets its link. | |
| Changed their email address | The user opens that link. | |
| Undid an email address change | Someone opens the link that the old address got. | |
| Started acting as another user, Stopped acting as another user | An admin [acts as a colleague](../users/impersonation.md). The entry is the admin's. | The colleague's ID |
| An account was deleted | A user deletes their own account. | The account's ID |
| Created an access token, Revoked an access token | A user changes their [access tokens](../ai-and-api/access-tokens.md), or an admin revokes one. A password reset revokes them all. | The token's name, and its scopes or whose it was |
| Connected an app, Disconnected an app, Gave an app more access | A user changes their [connected apps](../ai-and-api/oauth.md), or an admin disconnects one. A password reset disconnects them all. | The app's name and ID, and its scopes or whose it was |

No entry holds a password, a code, a token or another secret.

## Setting up the log

The entries need a table. Publish its migration, then create it:

```sh
php artisan vendor:publish --tag=halogen-activity-log-migrations
php artisan migrate
```

If you don't have a panel yet, `php artisan halogen:install --activity-log` writes one with its log.

Then turn it on for the panel using the `activityLog` method:

```php title="app/Providers/AdminPanelProvider.php"
->activityLog()
->activityLogPageFor('view-activity')
->activityLogRetention(days: 365);
```

The other two methods are optional. One adds [a page with every entry](#adding-the-activity-page), which you may also let people [export](#exporting-the-entries). The other [deletes old entries](#deleting-old-entries). `activityLogPageFor` takes the name of an ability, which you [define as a gate](../users/authorization.md).

Several panels may share one table. Each panel only shows its own entries. To keep the entries elsewhere, such as in another database, extend the `ActivityLogEntry` model and pass your class to `activityLog`.

### Leaving a resource out

If a resource changes often and nobody needs its history, you may leave it out using `hasActivityLog`:

```php title="app/Admin/CategoryResource.php"
public function hasActivityLog(): bool
{
    return false;
}
```

A nested resource, a resource in a cluster and a [page with a form](../panels/custom-pages.md) have the same option. If the panel shows one model in two resources, each has its own log, so leave out each of them.

## Deciding who can read a record's history

By default, everyone who can view a record can read its history. You may ask for another permission by adding `viewActivity` to the policy:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;

public function viewActivity(User $user, Order $order): bool
{
    return $user->isAdmin();
}
```

The history shows each reader what the form shows them:

- If a field is hidden from the reader, the history hides its changes too. This also covers entries from before you hid the field.
- An item shows the fields that the reader's form has. If a save only changed other fields of an item, the reader doesn't see that change.
- A related record shows its title if the reader can list its resource and the resource's query includes that record. Otherwise, they see its ID.
- What a relation manager attached or detached shows if the reader can list its resource and the manager is visible on the record.
- A deleted record shows the title that the entry keeps, if the reader can list its resource. If the resource or the field narrows its query with `query`, they see its ID, because Halogen can't tell whether they could see the record.

The title of the entry's own record follows the form too. If it is a column that the reader can't see, they see the record's ID instead, and the search doesn't find the title for them. If you compose the title yourself with `recordTitleUsing`, Halogen can't tell which columns you read. A reader from whom any field is hidden then sees the ID.

## Recording more changes

### Recording what an action changed

The log records that an action ran and what it changed on the record. It can't see what your code wrote elsewhere. In this example, a product's reorder point is in another table, so the handler reports the change using `changed`:

```php title="app/Admin/Actions/SetReorderPoint.php"
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Illuminate\Support\Facades\DB;

/** @extends Action<Product, ReorderPointInput> */
final class SetReorderPoint extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->schema(ReorderPointInput::class, fn (Columns $input): array => [
            TextInput::make($input->reorder_below)->required(),
        ]);
    }

    public function handle(Product $product, ReorderPointInput $input): ActionResult
    {
        $points = DB::table('stock_alert_reorder_points');
        $old = $points->clone()->where('product_id', $product->id)->value('reorder_below');
        $points->updateOrInsert(['product_id' => $product->id], ['reorder_below' => $input->reorder_below]);
        $this->changed(ActionChange::make('reorder_below', 'Reorder point', $old, $input->reorder_below));

        return ActionResult::success('Reorder point set.');
    }
}
```

`ActionChange::make` takes a name, a label for the reader, and the values before and after. It only works while an action runs on a record. A bulk action reports the changes of each record in turn.

### Keeping a secret out of the log

If a value is secret, the entry says that it changed, without showing it. Halogen does this for a password field and for a column that the model leaves out of its JSON. A column with an encrypted or a hashed cast is masked too.

Halogen can't tell whether a change you report is private. Mark it using `secret`:

```php title="app/Admin/Actions/RotateKey.php"
use App\Models\Order;
use App\Services\CarrierKeys;

public function handle(Order $order): ActionResult
{
    [$old, $new] = CarrierKeys::rotate($order);
    $this->changed(ActionChange::make('carrier_key', 'Carrier key', $old, $new)->secret());

    return ActionResult::success('Key rotated.');
}
```

:::warning
Everyone who can read the history can read a reported value that isn't marked as a secret. The same goes for a column that holds one. If the column isn't hidden, encrypted or hashed, add it to the model's `#[Hidden]`.
:::

A title is kept in the same way. If the title comes from one secret column, the entry has no title.

:::warning
The log saves a title that you compose yourself as you return it. Never put a secret in it.
:::

### Recording work outside the panel

The panel doesn't see what a queued job writes, so the job records its own entry. Call `ActivityLog::record` with the panel, the record and the person who started the work. Name the resource by its whole slug, such as `products` or `orders/order-items`:

```php title="app/Jobs/RequestProductIndex.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\ActivityLog\ActivityLog;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Foundation\Queue\Queueable;

final class RequestProductIndex implements ShouldQueue
{
    use Queueable;

    public function __construct(private readonly Product $product, private readonly User $actor) {}

    public function handle(ActivityLog $log): void
    {
        $log->record('index_requested', ProductResource::class, $this->product, $this->actor->id, panel: 'admin');
    }
}
```

If the panel has [tenants](../users/tenancy.md), pass the tenant too. Otherwise, its members won't see the entry.

## Restoring an earlier value

You may let your team put back a value from the history. Turn this on for a resource using `isRestorable`:

```php title="app/Admin/OrderResource.php"
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;

public function version(Columns $order): Column
{
    return $order->lock_version;
}

public function isRestorable(): bool
{
    return true;
}
```

A user who can update the order then sees **Restore** beside an entry, for one field or for all of them. A preview compares the earlier values with the current ones, and the user chooses which to put back. Entries about creating or deleting a record hold no earlier value, so they have no **Restore**.

Restoring is a normal save. It needs permission to update the record, and it runs the validation and the [hooks](lifecycle-hooks.md). If someone edits the record after the preview opens, the user has to open it again. The restore becomes an entry of its own, which links to the entry it came from.

Some values can't be restored:

- a field that isn't on the Edit form, or that the user can't edit
- a masked value
- a file, a link to another record or the items of a relationship
- what a relation manager attached or detached
- a change that an action reported, since it isn't a form field

A change of a page with a form can't be restored either.

For a translated field, only the language that changed is restored.

A resource needs its log for this. If you also leave the resource out, `assertPanelBoots` fails.

## Adding the Activity page

The Activity page lists the entries of every resource in the panel. Pass an ability to `activityLogPageFor` to add it, as the setup above does. Then link to it from the sidebar:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\ActivityLog\ActivityLog;
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Icon;

->activityLog()
->activityLogPageFor('view-activity')
->navigationItems([
    NavigationItem::make('Activity')
        ->urlUsing(fn (): string => ActivityLog::url())
        ->icon(Icon::Activity)
        ->group('Sales')
        ->sort(3)
        ->visibleFor('view-activity'),
]);
```

The item is a normal link, so pass the page's ability to `visibleFor`. Otherwise, everyone sees a link that some of them can't open.

A row says what happened, such as "Marked as spam". It names the record, such as "Comment by Arjun Mehta", with its kind under it, then the person and the time. A click on the row opens the record, as long as it exists and the user may view it. If the entry changed fields that the user may see, an arrow at the start of the row shows their values before and after.

A bulk action writes an entry for each record. Each names its own record and counts the others, such as "Approved with 2 other records".

### Finding an entry

The search looks for a record by its title or its ID. The title is the one that the record had when the entry was written, so you can still find a record that is gone. After a rename, each entry keeps the title of its time.

The filters narrow the list by person, by resource, by event and by date.

Your team signs in every day, and these entries would hide the others. By default, the page opens with the **Logins** filter on **Hidden**. To see the logins too, remove the filter. To see nothing else, choose **Only logins**. A [link to one person's entries](#linking-to-one-persons-entries) sets a filter of its own, so it includes their logins.

### Deciding who sees which entries

Someone who opens the page doesn't see every entry:

- For a record, they must be able to list the resource, view that record and [read its history](#deciding-who-can-read-a-records-history).
- For a record in the trash, the same rules hold.
- For a record that is deleted for good, permission to list the resource is enough.
- For a page with a form, they need access to that page.

A login or a [change to an account](#changes-to-an-account) belongs to no record, so everyone who opens the page can read those. Only give the page's ability to people who may.

If the panel has [tenants](../users/tenancy.md), the page belongs to one of them. A login, a password reset or a change to an account only appears if its user may open that tenant. It doesn't appear once the user leaves the tenant or their account is deleted. The filter by person offers the same users.

If a resource uses a [custom data source](custom-data-sources.md), the source must be able to [tell a deleted record from a private one](custom-data-sources.md#telling-a-deleted-record-from-a-private-one). Otherwise, the page leaves those entries out.

### Exporting the entries

By default, nobody can export the page. To add an **Export** button, pass an ability to `activityLogExportFor`:

```php title="app/Providers/AdminPanelProvider.php"
->activityLog()
->activityLogPageFor('view-activity')
->activityLogExportFor('export-activity');
```

The button appears for a user whom both this ability and the page's allow. They choose the columns, then download a CSV file of the entries that the page shows them with its search and filters, from every page of the list.

The file has a row for each field that an entry changed, with its value before and after. An entry without changes has one row. A secret value says only that it changed. The time of an entry is in the reader's time zone.

A person may export ten times a minute, and the file must be ready within five minutes. For a long log, filter it by date first.

Each export is an entry of the log too, with **Activity** as its resource.

### Linking to one person's entries

You may link to the page with a filter for one person using `ActivityLog::url`. This example gives each admin a link to their own changes:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\User;

->activityLog()
->activityLogPageFor('view-activity')
->navigationItems([
    NavigationItem::make('My changes')
        ->urlUsing(fn (User $user): string => ActivityLog::url($user))
        ->icon(Icon::ScrollText)
        ->visibleFor('view-activity'),
]);
```

Pass more people to include their entries too.

## Deleting old entries

By default, the log keeps every entry. You may set how long to keep them using `activityLogRetention`, as in the setup above. It takes a number of days. The [`halogen:prune`](../production/queues-and-files.md#schedule-halogenprune) command then deletes older ones.

Run the command every hour from your application's schedule:

```php title="routes/console.php"
use Illuminate\Support\Facades\Schedule;

Schedule::command('halogen:prune')->hourly();
```

## Testing the log

A test may check who made a change and which field it was:

```php title="tests/Feature/OrderHistoryTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Halogen\ActivityLog\ActivityLogEntry;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('keeps a new country in the order\'s history', function () {
    /** @var TestCase $this */
    actingAs($staff = User::query()->where('role', Role::Staff)->firstOrFail());
    $order = Order::query()->firstOrFail();

    $orders = $this->panel()->resource(OrderResource::class);
    $input = $orders->edit($order)->prop('record');

    $orders->update($order, [...$input, 'shipping_country' => 'Canada'])->assertSaved();

    $this->assertActivityLogged('updated', $order, by: $staff);
    expect(ActivityLogEntry::query()->latest('id')->firstOrFail()->changed('shipping_country'))->toBeTrue();
});
```

## What an entry holds

If you read the table yourself, each entry has these parts:

| Part | Holds |
|---|---|
| Panel, resource and record key | Where the record is. A page with a form has its own name in place of the resource. An action without a record has only the resource or the page. An action of the whole panel has neither. |
| Record title | What the record was called when the entry was written. It is empty for an entry without a record, and for a title that is secret. |
| Actor | The person who made the change. While an admin acts as a colleague, it is the colleague. |
| Origin | Whether the change came from the panel, the API, the assistant or an MCP client. While an admin acts as a colleague, it has the admin's ID. |
| Batch | A key shared by the entries of one bulk action. |
| Tenant | The tenant in which the change was made. |
| Changes | Each field with its value before and after, and the titles of the related records that it names. In a list of related records, a record that the save didn't change is only its key. For a login or a change to an account, what the entry [also holds](#changes-to-an-account), such as `ip`. |

## Available methods

These methods keep the log and decide who reads it.

| Option | Method | Does |
|---|---|---|
| Log | `activityLog`, `ActivityLogEntry` | Record events and show timelines. |
| Page | `activityLogPageFor` | Add a page with every entry. |
| Export | `activityLogExportFor` | Let people export the page. |
| Age | `activityLogRetention` | Set how long entries are kept. |
| Off | `hasActivityLog` | Leave out a resource or a page. |
| Permission | `viewActivity` | Decide who reads a record's history. |
| Page link | `NavigationItem::make`, `visibleFor` | Link to the page from the sidebar. |
| Page address | `ActivityLog::url` | Link to the entries of some people. |
| Restore | `isRestorable` | Let your team put back earlier values. |
| Action's change | `changed`, `ActionChange::make` | Report a value that an action wrote. |
| Secret | `ActionChange::secret` | Hide the values of a reported change. |
| Own entry | `ActivityLog::record` | Record work outside the panel. |
