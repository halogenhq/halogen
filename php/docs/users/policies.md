# Policies

See every question that a policy may answer, and what Halogen does when you leave one out.

## Introduction

A policy says what a user may do with one kind of record. It answers one question at a time, and each question is called an ability. Most policies answer these four:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class OrderPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Order $order): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Order $order): bool
    {
        return true;
    }

    public function ship(User $user, Order $order): Response
    {
        return $order->status->isOpen()
            ? Response::allow()
            : Response::deny('Only a pending or processing order ships.');
    }

    public function delete(User $user, Order $order): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin deletes an order.');
    }
}
```

This page lists every ability that Halogen asks about, and what happens when your policy doesn't have it. If you haven't written a policy yet, start with [Authorization](authorization.md). That page also shows how to give a reason, how to limit the records that a user sees, and how to use [Spatie's roles and permissions](authorization.md#roles-and-permissions).

## Abilities of a resource

### Listing, creating, editing and deleting

- `viewAny` opens the list. It also decides whether the resource appears in the sidebar, in the search, and in the selects of other forms. A bulk action needs it too. Everyone it allows sees the title of each record in the list, even of one they can't open.
- `create` adds a record, also from the form of a select.
- `update` changes a record, also from an editable column of the table.
- `delete` deletes a record. When a user deletes several, Halogen asks about each one.

Every resource with a model needs `viewAny` and `delete`. It needs `create` if it has a Create page, and `update` if it has an Edit page or its policy has no `view`. If you forget one, the panel's test fails, and Laravel refuses the operation.

A resource that [reads from another service](../resources/custom-data-sources.md) only needs `viewAny`, `view` and the abilities for what its store can change.

### Reading a record, its history and the trash

You may add the other abilities when you need them. Here, the staff can't open an archived product, and nobody may delete a product for good:

```php title="app/Policies/ProductPolicy.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;

public function view(User $user, Product $product): bool
{
    return $user->isAdmin() || $product->status !== ProductStatus::Archived;
}

public function viewActivity(User $user, Product $product): bool
{
    return $user->isAdmin();
}

public function restore(User $user, Product $product): bool
{
    return $user->isAdmin();
}

public function forceDelete(User $user, Product $product): bool
{
    return false;
}
```

- `view` opens a record to read it. Without it, the users who may edit a record may also read it.
- `replicate` limits which records may be [copied](../actions/built-in-actions.md#copying-a-record). Without it, everyone who may read a record and create one may copy it. A copy always needs both of these.
- `viewActivity` shows the record's [history](../resources/activity-log.md). Without it, everyone who may read the record sees it.
- `restore` takes a record out of the trash, and `forceDelete` removes it for good. You need each one if your resource offers [its action](../resources/deleting-records.md).

### Working with the whole list

These abilities are about the list, so they don't receive a record:

```php title="app/Policies/CategoryPolicy.php"
public function reorder(User $user): bool
{
    return $user->isAdmin();
}

public function export(User $user): bool
{
    return $user->isAdmin();
}

public function import(User $user): bool
{
    return $user->isAdmin();
}

public function shareViews(User $user): bool
{
    return $user->isAdmin();
}
```

- `reorder` lets a user [drag the rows](../tables/reordering.md) into another order. You need it if the table is reorderable.
- `export` downloads the list as a [file](../resources/exporting.md). Without it, everyone who may see the list may export it. A user who can't see the list can never export it.
- `import` adds records from a [file](../resources/importing.md). Without it, the users who may create a record may import. If the import only updates records, the users who may see the list may run it.
- `shareViews` shares a [saved view](../tables/tabs-and-saved-views.md) with the team. Without it, nobody may share one.

An import also asks `create` or `update` for each row of the file. Its user must be able to see the list too.

### Discussing a record

If your team may [discuss a record](../panels/collaboration.md), you may choose who writes, and who looks after the messages:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use Illuminate\Auth\Access\Response;

public function discuss(User $user, Order $order): Response
{
    return $order->status->isOpen()
        ? Response::allow()
        : Response::deny('This order\'s discussion is closed.');
}

public function moderateDiscussion(User $user, Order $order): bool
{
    return $user->isAdmin();
}
```

- `discuss` posts a message or a reply. Without it, everyone who may read the record may write.
- `moderateDiscussion` edits and deletes the messages of others. Without it, nobody may.

### Revoking a colleague's AI access

If your users connect AI tools to the panel, you may let an admin see and revoke their [access tokens](../ai-and-api/access-tokens.md) and the AI tools that they connected. Add this ability to the policy of your users' resource:

```php title="app/Policies/UserPolicy.php"
public function revokeAiAccess(User $user, User $member): bool
{
    return $user->isAdmin();
}
```

The admin finds both on the user's View page. Without `revokeAiAccess`, nobody sees those of another user.

### Letting guests read

In a panel that is [open to guests](authorization.md#guest-access), `viewAny` and `view` may take a user who is missing, as a `?User`. The other abilities always need a user who is logged in.

## Access to pages

A page of your own asks two questions: who may open it, and who may save its form.

| Page | Open | Save |
|---|---|---|
| [Page with a form](../panels/custom-pages.md#access) | `ability` | `submitAbility` |
| [Page of a record](../resources/record-pages.md) | `ability`, after the resource's own check | `submitAbility` |
| [Page with your own component](../panels/custom-pages.md) | `ability` | A check in each handler |
| [Dashboard](../widgets/dashboards.md) | `ability` | |

To open a page, a user must pass its `ability`. Halogen asks the policy of the model in `abilityModel`, or a gate if the page names no model. A user who is refused doesn't see the page in the sidebar.

To save the form, they must also pass `submitAbility`. By default, everyone who may open the page may save it. On the page of a record, the default is the users who may edit the record. A user who may open the page but not save it sees the form and can't change it.

A handler only runs for a user who may also open the page.

If a page has a discussion, name the ability of its moderators in `moderateDiscussionAbility`. Without it, there are none.

## Access to actions

An [action](../actions/index.md) names an ability in its `ability` method, and Halogen asks the policy for it. The policy's method receives the user and what the action works on:

- An action on a row, or on a selection, receives each record.
- An action in a form receives the record. The Create page has no record, so an ability that takes one keeps the action off that page.
- An action of a page, a resource or the panel has no record.

This depends on the class that you extend:

| Where the action is | Class |
|---|---|
| A row | `Action` |
| A selection, one record at a time | `BulkAction` |
| A selection, all records together | `BulkCollectionAction` |
| A form | `FormAction` |
| A list, without a record | `ResourceAction` |
| A page of your own, or the user menu | `PageAction` |

An action without a record asks the policy of the resource's model. A `PageAction` names the model in `abilityModel`.

The built-in actions, such as Edit and Delete, already ask the policy. If your own action needs the same answer, name the same ability. This one empties the notes of an order, for the users who may edit it:

```php title="app/Admin/Actions/ClearNotes.php"
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class ClearNotes extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['notes' => null])->save();

        return ActionResult::success('The notes are gone.');
    }
}
```

## Access to other parts of the panel

Many parts have a `visibleFor` method that takes an ability. A user who is refused doesn't see the part, and its data isn't sent to the browser:

- [Fields](authorization.md#field-authorization), [columns](../tables/columns.md) and [entries](../infolists/entries.md)
- [Links in actions](../actions/index.md) and in the [navigation](../panels/navigation.md)
- [Widgets](../widgets/index.md)
- [Render hooks](../customization/render-hooks.md)
- The [assistant](../ai-and-api/assistant.md)

You may name any method of the policy, as [Authorization](authorization.md#field-authorization) shows. The assistant takes the name of a gate instead.

Two features have methods of their own. `shareScreensFor` chooses who may share an [assistant screen](../ai-and-api/assistant-screens.md), and `activityLogPageFor` chooses who may open the [activity log](../resources/activity-log.md). `activityLogExportFor` chooses who may export it.

## Available methods

Most resources need these:

| Option | Method | Does |
|---|---|---|
| List | `viewAny` | See the list. |
| Create | `create` | Add a record. |
| Edit | `update` | Change a record. |
| Delete | `delete` | Delete a record. |

These depend on what the resource offers:

| Option | Method | Without it |
|---|---|---|
| Trash | `restore`, `forceDelete` | Needed with soft deletes. |
| Order | `reorder` | Needed for a reorderable table. |
| View | `view` | Users who may edit may read. |
| Copy | `replicate` | Users who may read a record and create one may copy it. They always need both. |
| History | `viewActivity` | Users who may read may see it. |
| Export | `export` | Users who may list may export. They always need the list. |
| Import | `import` | Users who may create may import. If it only updates, users who may list may. |
| Sharing views | `shareViews` | Nobody. |
| Writing | `discuss` | Users who may read may write. |
| Moderating | `moderateDiscussion` | Nobody. |
| AI access | `revokeAiAccess` | Nobody. |
| Guests | `viewAny`, `view` | Guests see nothing. |
