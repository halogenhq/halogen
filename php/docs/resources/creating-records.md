# Creating Records

Choose the fields, buttons, confirmation and destination for someone adding a record.

## Introduction

When someone adds a customer from the list, Halogen opens the resource's form. The policy's `create` ability decides who may do this. Halogen checks it when the page opens and again when the form is submitted.

You may choose the fields using the `form` method. A team that takes calls may only need a name, an email address and a country:

```php title="app/Admin/CustomerResource.php" preview="A Create customer page with Name, Email and Country fields, an All customers link and a single Create button beside Cancel."
use App\Models\Customer;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Width;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->country)->required()->maxLength(100),
        ])->maxWidth(Width::Lg);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }

    public function createHeaderActions(): array
    {
        return [UrlAction::make('All customers')->url(route('halogen.admin.customers.index'))];
    }
}
```

If the email address is already in use, the form shows an error beside it. You may give fields a [default value](../forms/fields.md) or [fill them from a link](labels-and-urls.md#prefill).

## Arranging the form

By default, the form is up to [48 rem wide](../forms/layout.md#limiting-the-width-of-the-form). The buttons stay at the bottom of the window, in a bar that also tells the user whether they have unsaved changes.

The example above makes the form narrower using the `maxWidth` method. To put the buttons at the end of the form instead, return `false` from the `hasStickyFormActions` method of your resource. Both settings also apply when [editing a record](editing-records.md).

### Adding a link above the form

The Create page has no header actions by default. You may add some using the `createHeaderActions` method. In the example above, **All customers** lets the user check the list before they enter another customer.

The customer doesn't exist yet, so the link must work without a record. Create it using `UrlAction::make` and build its address with `url`.

You may also add an [action](../actions/index.md) that runs on the resource.

## Creating several records in a row

The **Create and add another** button saves the record, clears the form and keeps the user on Create. It does this even if you choose a different page to open after saving.

If your team usually adds one record at a time, you may remove this button using the `withoutCreateAnother` method on the table. It also works in a [simple resource](listing-records.md#simple-resources).

## Adding your own buttons

You may add a button that creates the record with some fields set, such as **Publish** beside **Create**. Pass it to the `saveButtons` method of the form, as shown in [drafts and publishing](drafts-and-publishing.md).

## Choosing where to go after creation

By default, Halogen opens the record for editing. To go somewhere else, use the `createPageRedirect` method. It receives the customer you just created. This example returns to the list:

```php title="app/Admin/CustomerResource.php"
use Halogen\RedirectPage;
use Illuminate\Database\Eloquent\Model;

public function createPageRedirect(Model $customer): RedirectPage
{
    return RedirectPage::Index;
}
```

To choose a page for every resource, use the `resourceCreatePageRedirect` method on the panel. This example opens View after creation and returns to the list after an edit:

```php title="app/Providers/AdminPanelProvider.php"
->resourceCreatePageRedirect(RedirectPage::View)
->resourceEditPageRedirect(RedirectPage::Index);
```

A resource's own choice wins over the panel's. If the user can't open the page you chose, Halogen tries Edit, then View, then the list.

## Changing the confirmation

After creating a record, Halogen shows a success notification. You may write your own [notification](../panels/notifications.md), such as one with the customer's name. For example, you may build the message in a method that takes the customer's name:

```php title="app/Admin/CustomerResource.php" preview="A success notification titled Customer created with Ethan Carter underneath."
use Halogen\Notification;
use Halogen\Schema\Status;

public static function welcome(string $name): Notification
{
    return Notification::make('Customer created')->status(Status::Success)->body($name);
}
```

Return it from `createdNotification`, which receives the saved record. To show no notification at all, return `null`:

```php title="app/Admin/CustomerResource.php"
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function createdNotification(Model $customer, Notification $notification): Notification
{
    return self::welcome($customer->name);
}
```

To change the values before they are saved, use a [lifecycle hook](lifecycle-hooks.md).

## Available methods

These methods control the Create page and what happens after it.

| Option | Method | Does |
|---|---|---|
| Permission | `create` | Decide who may add a record. |
| Fields | `form` | Define the shared Create and Edit form. |
| Width | `maxWidth` | Set the width of the form. |
| Buttons | `hasStickyFormActions` | Keep the buttons at the end of the form. |
| Header | `createHeaderActions` | Offer actions above the form. |
| Link | `UrlAction::make`, `url` | Build a link without a record. |
| Repeat entry | `withoutCreateAnother` | Remove the second Create button. |
| Own buttons | `saveButtons` on a form | Create the record with some fields set. |
| Destination | `createPageRedirect`, `resourceCreatePageRedirect` | Choose a page for this resource or the whole panel. |
| Confirmation | `createdNotification` | Change or omit the success notification. |
