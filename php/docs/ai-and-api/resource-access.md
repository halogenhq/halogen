# Choosing What AI Can Do

Choose which records, fields and actions the assistant and AI apps can use.

## Introduction

The [assistant](assistant.md) and the AI apps that connect to your [MCP server](mcp-server.md) reach only the resources you open to them. To open one, add the `ai` method to the resource and choose what AI may do there:

```php title="app/Admin/OrderResource.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Models\Order;
use Halogen\Action\DeleteAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Resource;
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
            Textarea::make($order->notes),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::make($order->status),
        ])
            ->recordActions([MarkAsShipped::class, DeleteAction::make()])
            ->toolbarActions([MarkSelectedAsShipped::class]);
    }

    public function ai(Columns $order): AiAccess
    {
        return AiAccess::read()
            ->description('Orders awaiting shipment or already with the carrier.')
            ->delete()
            ->action(MarkAsShipped::class)
            ->bulkAction(MarkSelectedAsShipped::class)
            ->withoutFields([$order->notes]);
    }
}
```

A user may then ask the assistant about the orders, and ask it to ship one or delete one. The order's notes stay hidden from AI, even if the user can read them on the page.

A resource without this method is closed. The assistant can't read its records, and a message can't share its list, its form or a page of a record. If a user asks about it, the assistant says that it isn't open.

This method covers the assistant and the MCP server together. The [HTTP API](http-api.md) has a method of its own. You may use both on a resource with [data from another source](../resources/custom-data-sources.md) too.

The user's own permissions still apply. Opening an operation here never lets a user do more than your [policies](../users/authorization.md) allow.

## Opening a resource

`AiAccess::read` opens the lists, the records and the search, and nothing that changes a record.

### Letting AI write records

To let AI write as well, add the `create`, `update` and `delete` methods you need. Here, AI may add and edit categories, but not delete them:

```php title="app/Admin/CategoryResource.php"
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;

public function ai(Columns $category): AiAccess
{
    return AiAccess::read()->create()->update();
}
```

AI writes through the resource's form, so your validation rules check every value. If the form requires something AI can't send, such as a file, AI can't create the record. It is told which field is the reason.

Before you open `delete`, the resource needs a delete button on its rows or in the header of a record's page. The default menu of a row has one.

### Opening the whole panel

If AI may read most of your panel, you may open every resource at once. Call `openToAi` in the panel's `resourcesUsing` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Resource;
use Halogen\ResourceAdditions;

return $panel->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi());
```

AI may then read every resource without an `ai` method, including those you add later. A resource with the method keeps what the method says.

### Closing a resource

In a panel that you opened as a whole, some resources may be none of AI's business. Start those from `AiAccess::none` and add nothing:

```php title="app/Admin/CustomerResource.php"
public function ai(Columns $customer): AiAccess
{
    return AiAccess::none();
}
```

You may also add single operations to it. For example, AI could run an action on a resource whose records it can't list.

:::warning
Turning off a resource's View page doesn't hide its records from AI. To hide some records, use the policy's `view` method. To hide all of them, close the resource.
:::

### Opening the resource of a plugin

A [plugin](../plugins/index.md) can't open its own resources, so you decide which ones AI may use. This panel opens the suppliers of a plugin and nothing else:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\SupplierResource;

return $panel->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $resource instanceof SupplierResource
    ? $additions->openToAi()
    : null);
```

If the plugin gave the resource an `ai` method, you open all that the method names, which may include writes and actions. The plugin's README should list them. Without the method, you open reading.

### Describing a resource

The model decides by itself which resource to look at. If the name isn't enough, use the `description` method to say what the resource holds. The first example on this page does so for orders.

## Hiding fields

AI sees the same fields as the user it works for. If `visibleFor` hides a field from a user, it hides the field from AI too. A field that shows a related record also needs that record to be visible.

To hide a column from AI for everyone, pass it to the `withoutFields` method, as the orders do with their notes. AI can't read, write, search, filter, sort, group or add up that column. The assistant doesn't receive it either when a user [shares a form](assistant.md#sharing-what-is-on-the-page).

On a resource where you hide a column, Halogen also removes what could give its value away:

- If you hide a foreign key, its relationship is hidden too.
- Columns and entries with a computed value are left out.
- A record is named by its `recordTitle` column or its key, and never by `recordTitleUsing`.
- Search results have no details.

Your own closures still see every column. If a filter, a tab or an action reads a field you hid, AI may learn something about its value from the results.

:::warning
The assistant sends what it reads to your AI provider, and an AI app sends it to the company that makes it. Hide every column that must not leave your application.
:::

### Naming what a discussion's answer reads

If the resource has a discussion, your team may ask the assistant there. Everyone who opens the record reads the answer, so it reads only the columns that you name with `discussionFields`. The page about collaboration explains [how to choose them](../panels/collaboration.md#discussion-fields).

## Opening actions

### Actions on a record or a selection

To let AI run an [action](../actions/index.md), pass it to the `action` method. For a [bulk action](../actions/bulk-actions.md), use `bulkAction`. The orders above open one of each, so AI can ship one order or many.

The resource must also show the action to your team. An action goes on the rows, in the header of a page or in the toolbar, and a bulk action goes in the toolbar. If you open one that the resource doesn't have, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The message says which.

AI can't run the action that [copies a record](../actions/built-in-actions.md#copying-a-record), and the panel says so if you open it. Open `create` instead, so AI can read a record and create another one like it.

The assistant asks the user before it runs an action, even one that changes nothing. If AI only has to look something up, such as where a parcel is, add a resource with [data from another source](../resources/custom-data-sources.md) and open it for reading. The assistant reads its records without asking.

### Explaining an action to the model

The model knows an action only by its label. If that isn't clear, use `actionTool` instead of `action`. It takes a tool from `ActionTool::make`, whose `description` method tells the model what the action does and when to run it:

```php title="app/Admin/ProductResource.php"
use App\Admin\Actions\Delivery;
use App\Admin\Actions\Restock;
use Halogen\Ai\ActionTool;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;

public function ai(Columns $product): AiAccess
{
    return AiAccess::read()->actionTool(
        Restock::class,
        ActionTool::make()
            ->description('Add a delivery to the stock. A carton holds 12 units.')
            ->input(fn (Delivery $delivery): array => ['quantity' => $delivery->cartons * 12]),
    );
}
```

This action opens a [modal](../actions/modals.md) that asks for a number of units. By default, the model fills in the same fields as the user. A delivery note counts cartons, so the example gives the model an input of its own with the tool's `input` method. You write a type for the input and convert it into what the modal takes:

```php title="app/Admin/Actions/Delivery.php"
use Halogen\Action\Input;

final readonly class Delivery implements Input
{
    public function __construct(public int $cartons) {}
}
```

The modal's rules then check the result, and the action still decides who may run it.

The closure takes your class and returns the modal's values by field. The call is refused if the model sends a value that your class doesn't have.

`actionTool` takes an action on a record or on the whole resource. For a bulk action, use `bulkAction` and choose a clear label.

### Linking related records

A [relation manager](../resources/managing-relationships.md) can link records that already exist, such as the tags of a product. To open it to AI, use the `relationManager` method:

```php title="app/Admin/ProductResource.php"
use App\Admin\RelationManagers\ProductTags;

public function relationManagers(): array
{
    return [ProductTags::class];
}

public function ai(Columns $product): AiAccess
{
    return AiAccess::read()->relationManager(ProductTags::class);
}
```

The resource must show the manager on its Edit page or as a [page of its own](../resources/record-pages.md). A manager that appears only on the View page stays closed to AI. Depending on the relationship, AI may then attach and detach records, or associate and dissociate them. If a link holds values of its own, AI fills in the fields of your `joinRowForm`.

The user must be allowed to edit the owner. The policy of the related resource also checks each record. An access token needs the `write` scope.

### Actions outside a resource

Some actions belong to no resource. One may be in the header of a [page or dashboard](../panels/custom-pages.md). Another may be in the user menu.

Open such an action with the `action` method of each service that may run it. This panel lets the assistant, AI apps and scripts cancel the unpaid orders, as its user menu does:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\CancelUnpaidOrders;
use Halogen\Api\Api;
use Halogen\Assistant\Assistant;
use Halogen\Mcp\Mcp;
use Halogen\Navigation\MenuItem;

return $panel
    ->userMenuItems([MenuItem::action(CancelUnpaidOrders::class)])
    ->assistant(Assistant::make()->action(CancelUnpaidOrders::class))
    ->mcp(Mcp::make()->action(CancelUnpaidOrders::class))
    ->api(Api::make()->action(CancelUnpaidOrders::class));
```

You write such an action like one of the [user menu](../panels/navigation.md#user-menu), because neither needs a record. For an action in a page's header, leave out the menu item and open it on the service alone. The user then needs access to that page too.

Each action must be in one place, either one page or the user menu. If you open an action that is in neither, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

## Available methods

| Option | Method | Does |
|---|---|---|
| Resource access | `Resource::ai` | Sets what the assistant and the MCP server may do. |
| Starting point | `AiAccess::read`, `AiAccess::none` | Opens reading, or nothing. |
| Many resources | `ResourceAdditions::openToAi` | Opens the resources of the panel or of a plugin. |
| Writes | `create`, `update`, `delete` | Opens each operation separately. |
| Description | `description` | Tells the model what the resource holds. |
| Hidden fields | `withoutFields` | Keeps columns out of everything AI reads and writes. |
| Discussions | `discussionFields` | Lets the assistant answer in a record's discussion, from the columns that you name. |
| Actions | `action`, `bulkAction` | Opens an action on a record, on a selection or on no record. |
| Action tool | `actionTool`, with `ActionTool::make`, `description` and `input` | Explains an action, or gives it a simpler input. |
| Relationships | `relationManager` | Opens linking and unlinking related records. |
| Panel action | `Panel::userMenuItems` | Adds an action that belongs to no resource. |
