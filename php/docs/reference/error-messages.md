# Error Messages

Read the report of a panel that doesn't start, and the errors you see while you write its code.

## Introduction

Halogen checks your panel before anyone opens it. If something can't work, a message names the part and what is wrong with it. This page shows how to read these messages.

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

- **While you write the code.** PHPStan knows the columns of your model, so it refuses `$order->custmer`.
- **When the panel is checked.** Halogen knows every resource of the panel, so it tells you if none manages the customers. This runs in the panel's test, in `halogen:cache` and, while `APP_DEBUG` is on, with each request. The test also compares every resource with its tables, and a request looks there for misspelled columns of the resource it opens.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.

The last check has no message. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem, and most end with what to do about it:

```text
The panel can't boot:
- App\Admin\ProductResource::form(): [sku] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.
- App\Admin\ProductResource::table() asks for the ability [reorder], which App\Policies\ProductPolicy lacks. Add the method.
```

A line starts with the class and the method to change. A few mistakes stop the panel before the others are checked, such as two resources with one address. You then see that message alone.

Fix them all, then run the test again.

The installer writes a test that checks the panel. It shows you the same report before you deploy:

```php title="tests/Feature/AdminPanelTest.php"
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class AdminPanelTest extends TestCase
{
    use InteractsWithPanels, RefreshDatabase;

    // Each field and column against its model, its policy and the migrated tables.
    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots('admin');
    }
}
```

## Messages of PHPStan

PHPStan reads your resources without running them. This needs Larastan, which `halogen:install` offers to install and sets up for you.

| Message | What to do |
|---|---|
| `Access to an undefined property` … `Columns` | Check the spelling of the column. Larastan reads the columns of a table from your migrations, so a column needs one. |
| `extends generic class Halogen\Resource but does not specify its types` | Name the model above the class of your resource, as in `@extends \Halogen\Resource<Product>`. |

PHPStan also refuses a field that doesn't suit the type of its column, such as a toggle on a name. The message starts with `Parameter #1 $column` and ends with the types that the field expects and the one it was given.
