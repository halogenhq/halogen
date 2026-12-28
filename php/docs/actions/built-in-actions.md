# Built-in Actions

Use Halogen's own actions to view, edit, copy, delete, restore, import and export records.

## Introduction

Most resources need the same few actions, so Halogen comes with them. A built-in action already knows how to do its job and which policy to ask. You only have to list it.

For example, this row menu lets your team read an order in a side sheet, edit it or delete it:

```php title="app/Admin/OrderResource.php" preview="An order row with an open menu offering View, Edit and Delete."
use App\Models\Order;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ])->recordActions([
            ActionGroup::make([
                ViewAction::make()->inModal()->slideOver()->modalWidth(Width::Lg),
                EditAction::make(),
                DeleteAction::make(),
            ]),
        ]);
    }
}
```

## Choosing a built-in action

You'll find these classes in the `Halogen\Action` namespace. Each one asks your resource's [policy](../users/authorization.md) and hides when the user may not run it:

| Action | In code | Asks the policy for |
|---|---|---|
| View | `ViewAction` | `view`, or `update` if there is no view check |
| Edit | `EditAction` | `update` |
| Copy | `ReplicateAction` | `view` and `create`, then `replicate` if there is one |
| Delete | `DeleteAction`, `DeleteBulkAction` | `delete`, for each record |
| Restore | `RestoreAction`, `RestoreBulkAction` | `restore`, for each record |
| Delete for good | `ForceDeleteAction`, `ForceDeleteBulkAction` | `forceDelete`, for each record |

The names that contain `Bulk` go in the toolbar and run on the [selected records](bulk-actions.md). The others go in a row, a menu or the header of a record's page.

Some built-in actions belong to one feature. The page of that feature shows how to use them:

| Action | In code | Read more |
|---|---|---|
| Export | `ExportAction`, `ExportBulkAction` | [Exporting](../resources/exporting.md) |
| Import | `ImportAction` | [Importing](../resources/importing.md) |
| Save a section | `SaveSectionAction` | [Saving one section](../resources/editing-records.md#saving-one-section) |
| Sign in as a user | `ImpersonateAction` | [Impersonation](../users/impersonation.md) |
| Create a related record | `CreateAction` | [Relationships](../resources/managing-relationships.md) |
| Attach and detach | `AttachAction`, `DetachAction`, `DetachBulkAction` | [Relationships](../resources/managing-relationships.md) |
| Associate and dissociate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | [Relationships](../resources/managing-relationships.md) |

These actions check access in their own way:

- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `canImpersonate` on the person who does it and `canBeImpersonated` on the other user, who must also be allowed into the panel.

- Saving a section asks for `update`, as the whole edit page does.
- Creating a related record asks the related resource's policy for `create`.
- Attaching, detaching, associating and dissociating ask the related resource's policy for `update`, for each record.

## Viewing and editing

**View** and **Edit** open the record's own page. If your team should read a record without leaving the list, call `inModal` on the view action, as the first example does. You may also change its [side](modals.md#sliding-in-from-the-side) and [width](modals.md#customizing-the-modal), as for any modal.

If your resource [edits in a modal](../resources/listing-records.md#simple-resources), **Edit** opens that modal.

## Copying a record

If your team often adds a product that is almost the same as another, you may let them start from a copy using `ReplicateAction`. It goes on the product's own list and pages, not in a [relation manager](../resources/managing-relationships.md).

A slug and a product code must be unique, so the copy needs values of its own. Set them using `mutateRecordDataUsing`. To leave columns out of the copy, use `excludedAttributes`:

```php title="app/Admin/ProductResource.php" preview="A product row with an open menu offering Edit, Duplicate as a variant and Delete."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

return Table::make([
    TextColumn::make($product->name),
])->recordActions([
    ActionGroup::make([
        EditAction::make(),
        ReplicateAction::make()
            ->label('Duplicate as a variant')
            ->excludedAttributes([$product->images])
            ->mutateRecordDataUsing(fn (array $data, Product $product): array => [
                ...$data,
                'slug' => "{$product->slug}-variant",
                'sku' => "{$product->sku}-V",
                'status' => ProductStatus::Draft->value,
            ]),
        DeleteAction::make(),
    ]),
]);
```

Halogen creates the copy as if someone had filled in the create form. It validates the values, runs your [create hooks](../resources/lifecycle-hooks.md) and sends the `RecordCreated` event. If a unique value is already taken, the answer is `422` and nothing is saved.

To copy a record, a user must be allowed to read it and to create one. If some records shouldn't be copied, add a `replicate` check to the [policy](../users/policies.md#reading-a-record-its-history-and-the-trash).

Some values don't come along:

- Passwords start empty.
- Uploaded files stay with the original, so the copy starts without them.
- Fields that the user may not see or change aren't copied.

### Copying the items of a repeater

When a customer places the same order again, your team shouldn't have to type every item. By default, the items of a [related repeater](../forms/repeater.md#editing-related-records) stay with the original. To copy them too, pass the relationship to `copiedItems`:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;

ReplicateAction::make()
    ->label('Order again')
    ->copiedItems([$order->items])
    ->mutateRecordDataUsing(fn (array $data, Order $order): array => [
        ...$data,
        'number' => "{$order->number}-2",
        'status' => OrderStatus::Pending->value,
    ]),
```

Each item becomes a new record in the same order, along with the items of the repeaters inside it. A repeater that [edits a join table](../forms/repeater.md#editing-a-join-table) copies its links instead, with their values. You may list several relationships.

The [create form](../forms/index.md) needs a repeater for each relationship you name, or the panel reports an error.

To change the items or leave some out, change `$data['items']` in `mutateRecordDataUsing`.

The policy of the items' own resource decides who may create them. If it refuses the user, the copy is made without the items, and the message after it names what stayed behind, such as "10265-2 (not copied: Items)". To refuse the whole copy instead, say so in the `replicate` check of the order's policy.

### Leaving out tags and other choices

If a field lets your team choose several related records, such as the tags of a product, the copy has the same ones. To start without them, pass the relationship to `excludedAttributes`, as in `$product->input('tags')`.

A plugin may add a value that copies itself too, such as a set of files. Leave it out by its field's name, as in `$product->input('photos')`.

## Deleting and restoring

By default, **Delete** removes the record for good, so it asks for confirmation first. This is also true for a selection.

If your resource [keeps deleted records](../resources/deleting-records.md) and its policy has `restore`, **Delete** runs right away, because the toast offers to restore the record. You may also list actions that restore a record or delete it permanently. Put the ones for a single record in the row and the `Bulk` ones in the toolbar:

```php title="app/Admin/CustomerResource.php" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

public function table(Columns $customer): Table
{
    return Table::make([
        TextColumn::make($customer->name)->description($customer->email)->searchable(),
    ])
        ->filters([TrashedFilter::make()->label('Deleted customers')])
        ->recordActions([
            ActionGroup::make([
                EditAction::make(),
                DeleteAction::make(),
                RestoreAction::make(),
                ForceDeleteAction::make(),
            ]),
        ])
        ->toolbarActions([
            DeleteBulkAction::make(),
            RestoreBulkAction::make(),
            ForceDeleteBulkAction::make(),
        ]);
}
```

In a row, both appear only on deleted records, so add the [filter that finds them](../resources/deleting-records.md#trashed-filter).

**Restore** runs right away. A permanent delete always asks for confirmation. If someone selects every record that a list matches, they also have to type how many there are.

## Customizing a built-in action

A built-in action has the same methods as [your own](index.md#customizing-the-button). Call them on the listed action. For example, you may give a delete your own words and icon:

```php title="app/Admin/OrderResource.php" preview="A confirmation titled Discard this order, which says that its invoice stays, with a red Yes, discard it button beside Cancel."
use Halogen\Action\DeleteAction;
use Halogen\Schema\Icon;

DeleteAction::make()
    ->label('Discard')
    ->icon(Icon::PackageX)
    ->modalHeading('Discard this order?')
    ->modalDescription('Its invoice stays with your accountant.')
    ->modalSubmitActionLabel('Yes, discard it'),
```

What you don't set keeps Halogen's words, in the language of the user. If you only set a label, the modal uses it too, as in “Discard “10265””.

These words also work for an export and an import. Call the methods on `ExportAction` or `ImportAction`. An edit or a view that opens a page has no modal, so only its label and icon show.

To change the words of an action in the whole panel, use its [translations](../panels/languages.md).

### Showing it on some records

A built-in action may suit only some records. For example, your team may delete a product while it's a draft, but keep the ones that were on sale. Pass a check of the record to `visibleUsing`:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;

DeleteAction::make()->visibleUsing(fn (Product $product): bool => $product->status === ProductStatus::Draft),
```

The server checks the record again when the action runs. It refuses a hidden action, and a bulk action skips the records you hide it on.

:::warning
**View** and **Edit** open a page, and hiding the button doesn't close that page. To keep someone out of it, answer in the [policy](../users/authorization.md).
:::

Your policy decides who sees an action that has no record yet: creating, attaching, associating, importing and exporting.

### Replacing how it saves

Sometimes a row shouldn't be written or deleted in the usual way. You may give one action a function of its own:

- `CreateAction::createUsing` creates a related record.
- `EditAction::saveUsing` saves an edit made in a modal.
- `DeleteAction::deleteUsing` deletes the record. Give it to every Delete button of the record's row and pages.

Your policy, hooks and events still run around it. See [Changing one action](../resources/lifecycle-hooks.md#changing-one-action) for an example.

If the edit has a page of its own, use `saveRecord` on [the resource](../resources/lifecycle-hooks.md#updating-a-record) instead.

## Available methods

This table lists the methods that only built-in actions have. They also have the [methods every action shares](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Read in a modal | `inModal` | Open the view action over the list. |
| Copied values | `excludedAttributes` | Leave columns or related records out of a copy. |
| Copied items | `copiedItems` | Copy the items of a repeater over a relationship. |
| Changed values | `mutateRecordDataUsing` | Change the values of a copy before it's validated. |
| Creation | `CreateAction::createUsing` | Replace how a related record is created. |
| Modal edit | `EditAction::saveUsing` | Replace how an edit in a modal is saved. |
| Deletion | `DeleteAction::deleteUsing` | Replace how a record's Delete buttons delete. |
