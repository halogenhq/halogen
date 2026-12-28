# Testing

Set up a test database, open a page as each role and check your whole panel with a few lines.

## Introduction

You may test a panel like any other part of your Laravel application. Send a request as a user, then check the response and the database. Halogen adds helpers for the parts of a panel, such as tables, forms and actions.

This test takes two orders and opens the **Pending** tab as a staff member. The tab should list only one of them:

```php title="tests/Feature/PendingOrdersTest.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('shows only the pending orders in the Pending tab', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $pending = Order::query()->where('status', OrderStatus::Pending)->latest('placed_at')->firstOrFail();
    $shipped = Order::query()->where('status', OrderStatus::Shipped)->latest('placed_at')->firstOrFail();

    $this->panel()->resource(OrderResource::class)
        ->tab('pending')
        ->index()
        ->assertTableColumnExists('number')
        ->assertCanSeeTableRecords($pending)
        ->assertCanNotSeeTableRecords($shipped);
});
```

Check which order is in the list, and not only how many there are. A test that only counts also passes when the list shows the wrong order.

## Setting up the tests

Write a base class for your tests. This one runs your migrations and your seeder, and undoes what each test writes:

```php title="tests/TestCase.php"
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;

abstract class TestCase extends BaseTestCase
{
    use InteractsWithPanels, RefreshDatabase;

    protected bool $seed = true;
}
```

Shop's tests use SQLite in memory. To use another database, set `DB_CONNECTION` and `DB_DATABASE` in `phpunit.xml`.

:::warning
`RefreshDatabase` starts with `migrate:fresh`, which deletes every table. Give your tests a database of their own.
:::

The samples in this section use [Pest](https://pestphp.com). Tell Pest which class your tests extend with `pest()->extend(TestCase::class)->in('Feature')` in `tests/Pest.php`.

The samples take their records from Shop's seeder. You may create yours with factories instead.

### Adding the helpers

The helpers check that each answer has the shape that the browser expects. Install the package that they use for this:

```sh
composer require opis/json-schema --dev
```

Then add the trait `Halogen\Testing\InteractsWithPanels` to your tests, which gives them `$this->panel()`. Call `resource` on the panel, then open a page and check it:

```php title="tests/Feature/OrdersPageTest.php"
use App\Admin\OrderResource;
use App\Enums\Role;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('opens the orders for the team', function () {
    /** @var TestCase $this */
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    $this->panel()->resource(OrderResource::class)
        ->index()
        ->assertProp('resource.slug', 'orders')
        ->assertTableColumnExists('number');
});
```

The `@var` line tells your editor and PHPStan the type of `$this`. Your tests run without it.

If a page isn't part of a resource, open it by its path in the panel, as in `$this->panel()->get('settings')`. You may also read any response of Laravel's with `HalogenPage::from`.

Run your tests with `php artisan test`.

## Testing as each role

Open the same page as two roles, and check what each of them gets. In Shop, everyone may read the customers, but only an admin may delete one:

```php title="tests/Feature/CustomerRolesTest.php"
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Halogen\Schema\RecordAbility;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('lets only an admin delete a customer', function () {
    /** @var TestCase $this */
    $customer = Customer::query()->firstOrFail();
    $customers = $this->panel()->resource(CustomerResource::class)->search($customer->email);

    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());
    $customers->index()
        ->assertCanSeeTableRecords($customer)
        ->assertRecordForbidden(RecordAbility::Delete, $customer);

    session()->flush();
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $customers->index()->assertRecordAllowed(RecordAbility::Delete, $customer);
});
```

Without `actingAs`, the request comes from a guest. If one test changes the user, empty the session in between, because the session belongs to the first user.

### Testing another panel

If your application has several panels, choose one by its ID, as in `$this->panel('warehouse')`. If the panel has tenants, you must also name the store, as in `$this->panel(tenant: $store)`. The user must belong to that store.

## Checking the whole panel

### Starting the panel

One test can check everything that your panel declares. It finds mistakes such as two resources with the same address, or a filter on a column that doesn't exist. The installer writes this test for you:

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

If you have several panels, check each of them.

The test also compares your panel with your models, your policies and your migrated tables. If it fails, it lists every problem at once.

### Trying every page of a resource

You may try a whole resource with one helper, `assertWorks`. It sorts and filters the list, opens each tab, and opens the Create and Edit pages. Then it saves a record, deletes it and creates it again through the form:

```php title="tests/Feature/CustomerPagesTest.php"
use App\Admin\CustomerResource;
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Illuminate\Support\Str;
use Tests\TestCase;

it('lets an admin keep the customers that staff never delete', function () {
    /** @var TestCase $this */
    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $customer = fn (): Customer => Customer::query()->forceCreate(['name' => 'Mai Pham', 'email' => Str::random().'@example.com', 'country' => 'Vietnam']);

    $this->panel()->resource(CustomerResource::class)->assertWorks($admin, $customer, refusing: [$staff]);
});
```

Give the helper these users and this function:

- A user who may do everything with the resource.
- The users who may not. The helper checks that each of them is refused at least one thing.
- A function that creates a record. The helper calls it more than once, so a value that must be unique, such as an email address, has to differ each time.

The helper doesn't run your own actions, so test those yourself. If your resource [leaves out a page](../resources/index.md#leaving-out-pages), it skips that page. Without an Edit page, it doesn't create a record through the form either, because it reads the values from that page.

If a save answers `422`, your function makes a record that your own form doesn't accept. Compare its values with the form's rules.

For a [nested resource](../resources/nested-resources.md), call `under` with the parent first. Your function must then create records of that parent.

### Comparing the panel with the database

Your panel may need a column or an index that your migrations don't create. The [health checks](../production/health-checks.md) find this. You may run them in a test:

```php title="tests/Feature/HealthTest.php"
use Illuminate\Support\Facades\Artisan;

it('has the tables and the indexes that the panel asks for', function () {
    expect(Artisan::call('halogen:doctor', ['--strict' => true]))->toBe(0, Artisan::output());
});
```

## Testing in a browser

The tests above don't open a browser. To test the keyboard, the layout or a component of your own, you may use [Playwright](https://playwright.dev). Install it with a package that checks accessibility:

```sh
npm install --save-dev @playwright/test @axe-core/playwright
npx playwright install chromium
```

Create a database that only these tests use, and put its address in `E2E_DATABASE_URL`.

:::warning
The `migrate:fresh` command below deletes every table of that database. Check its name before you run the command.
:::

Build your application, fill the database and start the server:

```sh
npm run build
export DB_CONNECTION=pgsql DB_URL="${E2E_DATABASE_URL:?}"
php artisan migrate:fresh --seed --force
php artisan serve --port=8001
```

Set `baseURL` to `http://127.0.0.1:8001` in Playwright's configuration, then run the tests in another terminal:

```sh
npx playwright test --trace retain-on-failure
```

You may start from Shop's [test of an order](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/orders.spec.ts). It ships an order from the list, finds it under **Shipped** and checks the accessibility of the page.

### Starting the server from Playwright

Playwright may also start the server for you. Copy Shop's [configuration](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/docs/test-and-deploy/set-up-tests/e2e/playwright.config.ts), then build the application and fill the database as above. Leave out the command that starts the server. In your copy, replace the command with `php artisan serve --port=${port}`, and pass the database in `DB_CONNECTION` and `DB_URL`.

Pass the port and the database in two variables:

```sh
E2E_PORT=8001 E2E_DATABASE_URL="${E2E_DATABASE_URL:?}" npx playwright test
```

### Writing reliable browser tests

Follow these rules to get the same result on each run:

- Look for a message inside the region named **Notifications**. The page also announces it to screen readers, so its text is there twice.
- If several runs work at the same time, give each its own database and port.
- Compare screenshots only from the same browser with the same fonts.
- Write tests for the keyboard, because the accessibility check doesn't cover it.
- If a test fails, open its trace with `npx playwright show-trace` to see each request.

## What to test next

- [Resources](resources.md): lists, forms, permissions, exports, pages and widgets.
- [Actions and accounts](actions-and-accounts.md): actions, events, logins and tenants.
- [Plugins and APIs](plugins-and-apis.md): plugins, the MCP server, the HTTP API and the assistant.

## Available methods

| Option | Method | Does |
|---|---|---|
| Start a request | `$this->panel()` | Begin a request to the panel. |
| Another panel | `panel('warehouse')` | Choose the panel. |
| Tenant | `panel(tenant: $store)` | Choose the store. |
| Read a page | `get`, `resource`, `HalogenPage::from` | Check the page's shape and read it. |

| Panel | `assertPanelBoots` | Check that the panel starts. |

| Whole resource | `assertWorks` | List, create, edit and delete a record. |
| Nested resource | `under`, `assertWorks` | Do the same under a parent. |
