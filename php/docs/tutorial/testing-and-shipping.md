# Testing and Shipping

Test the store as each role, check its database and put it on a server.

## Introduction

In the [last chapter](actions-and-dashboard.md) you finished the features of Shop. In this one you write its tests, check its database and put it on a server.

## Testing the store

You write four tests: the panel starts, each resource works, only open orders ship, and each role sees what it should.

A new application runs its tests on SQLite in memory, so they leave your PostgreSQL database alone. Halogen's test helpers check each page against a JSON schema, and need a package for it:

```sh
composer require opis/json-schema --dev
```

### Checking that the panel starts

The installer wrote this test for you. It fails if two parts of the panel don't fit together:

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

```sh
php artisan test --filter=AdminPanelTest
```

### Walking through every resource

`assertWorks` opens the list, Create and Edit pages of a resource, and creates, edits and deletes a record as an admin. For the staff, it checks only that they are refused wherever the policy says no. Create the file with `php artisan make:test ResourcesTest --pest`:

```php title="tests/Feature/ResourcesTest.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\OrderItem;
use App\Models\Product;
use App\Models\User;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

uses(InteractsWithPanels::class, RefreshDatabase::class);

it('lets the team run the orders, which only an admin deletes', function () {
    /** @var TestCase $this */
    $this->panel()->resource(OrderResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Order => Order::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets the team keep the customers, whom only an admin deletes', function () {
    /** @var TestCase $this */
    $this->panel()->resource(CustomerResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Customer => Customer::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets an admin keep the products that the staff read', function () {
    /** @var TestCase $this */
    $this->panel()->resource(ProductResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Product => Product::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets an admin keep the categories that the staff read', function () {
    /** @var TestCase $this */
    $this->panel()->resource(CategoryResource::class)->assertWorks(
        User::factory()->create(),
        fn (): Category => Category::factory()->create(),
        refusing: [User::factory()->staff()->create()],
    );
});

it('lets the team change the items of an order', function () {
    /** @var TestCase $this */
    $this->panel()->resource(OrderItemResource::class)->assertWorks(
        User::factory()->create(),
        fn (): OrderItem => OrderItem::factory()->create(),
    );
});
```

```sh
php artisan test --filter=ResourcesTest
```

The `@var` lines tell your editor what `$this` is. The tests run without them.

Both roles may change the items of an order, so that test names no staff. The test doesn't try what the staff are allowed to do. [Testing Resources](../testing/resources.md) shows how to test those.

### Testing the shipping rule

You wrote the rule about shipping yourself, so test it too. This file ships a pending order, tries to ship a delivered one, and ships a selection that holds one of each. Create it with `php artisan make:test MarkAsShippedTest --pest`:

```php title="tests/Feature/MarkAsShippedTest.php"
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\User;
use Halogen\Schema\Status;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

uses(InteractsWithPanels::class, RefreshDatabase::class);

beforeEach(fn () => actingAs(User::factory()->staff()->create()));

it('ships a pending order', function () {
    /** @var TestCase $this */
    $order = Order::factory()->create();

    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertNotified(Status::Success, "Order #{$order->number} shipped.");

    expect($order->refresh()->status)->toBe(OrderStatus::Shipped)
        ->and($order->shipped_at)->not->toBeNull();
});

it('never ships a delivered order again', function () {
    /** @var TestCase $this */
    $order = Order::factory()->create(['status' => OrderStatus::Delivered]);

    $this->panel()->resource(OrderResource::class)
        ->callAction(MarkAsShipped::class, $order)
        ->assertForbidden();
});

it('ships the open orders of a selection', function () {
    /** @var TestCase $this */
    $pending = Order::factory()->create();
    $delivered = Order::factory()->create(['status' => OrderStatus::Delivered]);

    $this->panel()->resource(OrderResource::class)
        ->callBulkAction(MarkSelectedAsShipped::class, [$pending, $delivered])
        ->assertNotified(Status::Warning, 'Mark as shipped: done for 1, skipped 1');

    expect($pending->refresh()->status)->toBe(OrderStatus::Shipped);
});
```

```sh
php artisan test --filter=MarkAsShippedTest
```

### Keeping an eye on what each role sees

A snapshot is a file that holds the form, the table and the actions of a resource, as one role sees them. If a change shows a field to the wrong role, the file changes too, and you see it in review. Create one more test with `php artisan make:test OrderSnapshotTest --pest`:

```php title="tests/Feature/OrderSnapshotTest.php"
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

uses(InteractsWithPanels::class, RefreshDatabase::class);

it('shows an admin the orders', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->create());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot('admin');
});

it('shows the staff the orders', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->staff()->create());

    $this->panel()->resource(OrderResource::class)->assertSchemaSnapshot('staff');
});
```

```sh
php artisan test --filter=OrderSnapshotTest
```

The user decides what the snapshot holds, and the name that you pass only names the file. The first run writes `orders.admin.json` and `orders.staff.json` to `tests/snapshots/` and fails, so that you look at them. Run it again and it passes. Commit both files, and then run all your tests with `php artisan test`.

When you change the resource on purpose, the test fails once more and writes the new version for you to review. [Testing](../testing/index.md) explains the other checks you may write.

## Checking the database

The tests don't tell you whether the store will be fast. The [doctor](../production/health-checks.md) compares your panel with your real database, and names the columns that need an index:

```sh
php artisan halogen:doctor
```

Counting a customer's orders gets slow without an index, and so does sorting products by price once the store has many. The doctor names the first kind right away, and the second when a table reaches 100,000 rows. Create a migration for both:

```sh
php artisan make:migration index_the_lists_and_relations
```

Leave out any index that your database already has:

```php title="database/migrations/index_the_lists_and_relations.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::table('orders', function (Blueprint $table) {
            $table->index('customer_id');
            $table->index('total');
        });
        Schema::table('order_items', function (Blueprint $table) {
            $table->index('order_id');
            $table->index('product_id');
        });
        Schema::table('products', function (Blueprint $table) {
            $table->index('category_id');
            $table->index('price');
            $table->index('stock');
            $table->index('status');
        });
        Schema::table('customers', function (Blueprint $table) {
            $table->index('country');
        });
        Schema::table('categories', function (Blueprint $table) {
            $table->index('parent_id');
            $table->index('name');
        });
    }
};
```

Run it and check again. With `--strict`, the command exits with status `1` if anything is left to fix, so you may use it in a script:

```sh
php artisan migrate
php artisan halogen:doctor --strict
```

## Putting the store on a server

### Building the application

Copy the application to the server without its `vendor` directory. Then install the packages there, without those that only the tests need:

```sh
composer install --no-dev --optimize-autoloader
php artisan vendor:publish --tag=halogen-assets --force
```

The second command copies the panel's scripts and styles to `public/vendor`, so that your web server sends them without starting PHP. Point the web server at the `public/` directory.

The product photos are uploaded to storage, not built. Keep that directory from one release to the next, and run `php artisan storage:link` on the server.

### Setting the environment

Generate a key for the server, once:

```sh
php artisan key:generate --show
```

Set it as `APP_KEY`, and use the same key for every release. Anything encrypted with the old key can't be read with another one.

Then set the `DB_` variables and these values:

```ini
APP_NAME=Shop
APP_ENV=production
APP_DEBUG=false
APP_URL=https://shop.example.com
QUEUE_CONNECTION=database
```

Laravel's [deployment guide](https://laravel.com/docs/deployment) explains how to set up the web server.

### Starting the store

Create the tables, cache the configuration and the panel, and run the doctor on the server:

```sh
php artisan migrate --force
php artisan optimize
php artisan halogen:doctor --strict
```

Shipping an order runs in the request itself. Work that you queue, such as an import, needs a worker beside the web server:

```sh
php artisan queue:work
```

Let a process manager run it, so that it starts again after a crash. Run `php artisan queue:restart` each time you deploy.

:::warning
Never run the seeders or `migrate:fresh` on the server. Create a real account for each person, with a password of their own and the right role. The `make:halogen-user` command does this, as in `php artisan make:halogen-user --set=role=admin --verified`.
:::

### Signing in

Open `https://shop.example.com/admin` and sign in as an admin. Look at the dashboard, open an order and check its items. Then sign in as a member of the staff and open `/admin/products/create`. The answer should be `403`.

## Next steps

The store is running. These pages take you further:

- [Deployment](../production/deployment.md) covers backups, storage and monitoring.
- [Global Search](../resources/global-search.md) finds any record from anywhere in the panel.
- [Importing](../resources/importing.md) and [Exporting](../resources/exporting.md) move records in and out.
- [Multi-Factor Authentication](../users/multi-factor-authentication.md) protects the accounts of your team.
