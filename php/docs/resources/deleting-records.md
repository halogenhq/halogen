# Deleting Records

Move records to the trash, find deleted records and decide who may restore or permanently delete them.

## Introduction

By default, deleting a record removes it from the database. If your team might delete the wrong customer, you may keep deleted records in a trash instead. This is called soft deleting.

Halogen does so for every model that uses Laravel's `SoftDeletes` trait. To let your team find deleted customers again, add a `TrashedFilter::make` to the table:

```php title="app/Admin/CustomerResource.php" preview="The Customers list with Filters open and a Deleted customers filter above two customer names and email addresses."
use App\Models\Customer;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
        ]);
    }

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
}
```

Deleting a customer sets the timestamp and takes the customer off the usual list. The row and its files stay. Restoring the customer clears the timestamp.

## Storing the deletion time

Add a nullable timestamp to the customers table in a migration:

```php title="database/migrations/2026_12_24_000002_add_deleted_at_to_customers_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('customers', function (Blueprint $table): void {
            $table->softDeletes();
        });
    }

    public function down(): void
    {
        Schema::table('customers', function (Blueprint $table): void {
            $table->dropSoftDeletes();
        });
    }
};
```

Then add the trait to the model. The resource needs no setting of its own:

```php title="app/Models/Customer.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\SoftDeletes;

class Customer extends Model
{
    use SoftDeletes;
}
```

## Deciding who can delete and restore records

Three abilities of the policy control the trash. `delete` decides who may move a customer there, `restore` who may bring one back, and `forceDelete` who may remove one for good. In this example, all three are for admins:

```php title="app/Policies/CustomerPolicy.php"
use App\Models\Customer;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class CustomerPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Customer $customer): bool
    {
        return true;
    }

    public function delete(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin deletes a customer.');
    }

    public function restore(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin restores a customer.');
    }

    public function forceDelete(User $user, Customer $customer): Response
    {
        return $this->admin($user, 'Only an admin deletes a customer for good.');
    }

    private function admin(User $user, string $denial): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny($denial);
    }
}
```

The panel's test fails if a resource offers one of these actions and its policy lacks the ability.

## Offering actions on the list

You may choose the actions of each row using the `recordActions` method, and those of a selection using `toolbarActions`. The first example offers three pairs:

- `DeleteAction` and `DeleteBulkAction` move customers to the trash.
- `RestoreAction` and `RestoreBulkAction` bring deleted customers back.
- `ForceDeleteAction` and `ForceDeleteBulkAction` permanently remove customers that are already in the trash.

:::warning
Permanent deletion also removes the record's files, unless another record uses them. Your team can't undo it.
:::

To keep an upload after its record is gone, call `withoutDeletingFilesWithRecord` on the [file field](../forms/file-upload.md#keep-or-remove-stored-files). If the disk fails to delete a file, Halogen dispatches [`FilesNotDeleted`](../reference/events.md).

After a delete, the [notification](../actions/results-and-undo.md) offers **Restore** to a user who may restore the customer. Deleting a record dispatches `RecordDeleted`, and restoring it dispatches `RecordUpdated`. You may [listen for these events](../reference/events.md) in your application.

If you [replace the delete](lifecycle-hooks.md#replacing-writes) with a write of your own, that write also decides whether to set the timestamp.

A deleted customer keeps their email address in the table, so a [unique rule](../forms/validation.md) still refuses it for someone else.

## When other records still use one

Your database may refuse a delete. For example, each order belongs to a customer. Unless the foreign key says what to do with the orders, the database keeps the customer.

Your team then sees "Other records use it. Change those first." and nothing changes. In a selection, the other records are deleted, and the message names the ones that stayed. An AI app gets the same reason with the error `refused`, and a script gets it with the status `409`.

You choose this behavior in the migration:

- To protect a record that others need, leave the foreign key without a rule or restrict it.
- To delete the other records too, use `cascadeOnDelete`.
- To empty their column instead, use `nullOnDelete`.

To explain what your team should do first, check it in a `beforeDelete` [hook](lifecycle-hooks.md) or in your policy. The foreign key only matters for a permanent delete. A soft delete keeps the row.

## Finding deleted records

The trash filter reads the column of the trait. If you add it to a resource whose model lacks the trait, the panel's test fails.

You may change the filter's label using `label`, and its key in the address using `name`. The `filtersLayout` method puts the [filters](../tables/filters.md) above the table, and `alwaysVisible` shows this one even when the user hasn't picked it:

```php title="app/Admin/ProductResource.php" preview="A Products list with the Deleted products filter open and set to Without deleted records."
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\RestoreAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\FiltersLayout;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name)->searchable(),
    ])
        ->filtersLayout(FiltersLayout::AboveContent)
        ->filters([
            TrashedFilter::make()
                ->name('deleted')
                ->label('Deleted products')
                ->alwaysVisible(),
        ])
        ->recordActions([
            ActionGroup::make([
                DeleteAction::make(),
                RestoreAction::make(),
                ForceDeleteAction::make(),
            ]),
        ]);
}
```

On a narrow screen, the filters open from the **Filters** button.

The list always starts with active records, and you can't change that. To link to deleted ones, add the filter to the address. Its key is `filter[trashed]`, or `filter[deleted]` in this example:

| Value | Records shown |
|---|---|
| Missing or unrecognized | Active records |
| `1` or `true` | Active and deleted records |
| `0` or `false` | Deleted records only |

As with customers, the product policy decides who may restore and permanently delete:

```php title="app/Policies/ProductPolicy.php"
use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function restore(User $user, Product $product): Response
{
    return $this->keepsCatalog($user);
}

public function forceDelete(User $user, Product $product): Response
{
    return $this->keepsCatalog($user);
}
```

## Keeping deleted records out of related data

An order still shows the name of a deleted customer, so your team knows who placed it. But nobody can choose that customer for another order.

Relationship selects, relation managers and [columns that list several related records](../tables/relationship-columns.md) leave out deleted records. So do columns that count, check, total or average them: `TextColumn::count`, `IconColumn::exists`, `TextColumn::sum` and `TextColumn::avg`. To get the same result in your own code, use the [scoped query](../users/authorization.md).

A [nested resource](nested-resources.md) keeps a trash for each parent record. Its trash filter finds the deleted records of the parent you opened. While the parent itself is in the trash, its own page still opens, but its nested pages and its [record pages](record-pages.md) answer `404` until you restore it.

A [record store](custom-data-sources.md) decides how to delete its own records.

## Available methods

These methods control which records your team can delete, find and restore.

| Option | Method | Does |
|---|---|---|
| Timestamp | `SoftDeletes` | Keep the record and set its deletion time. |
| Permissions | `delete`, `restore`, `forceDelete` | Authorize each operation separately. |
| Placement | `recordActions`, `toolbarActions` | Offer actions for one row or a selection. |
| Trash | `DeleteAction`, `DeleteBulkAction` | Move active records to the trash. |
| Recovery | `RestoreAction`, `RestoreBulkAction` | Clear the deletion time. |
| Permanent deletion | `ForceDeleteAction`, `ForceDeleteBulkAction` | Remove deleted records and their files. |
| Files | `withoutDeletingFilesWithRecord` | Keep an upload after permanent deletion. |
| Filter | `TrashedFilter::make` | Show active records, deleted records or both. |
| Filter display | `name`, `label`, `filtersLayout`, `alwaysVisible` | Set the key, label and placement. |
| Related records | `TextColumn::count`, `IconColumn::exists` | Count active records or check for one. |
| Related values | `TextColumn::sum`, `avg`, `max`, `min` | Total, average or compare active records' values. |
