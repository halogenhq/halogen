# Quickstart

Add a product list and form to your panel, from the database table to a passing test.

## Introduction

In this guide you add products to a panel. Your team will be able to list, search, create, edit and delete them. You need an application with [Halogen installed](installation.md) and no `products` table.

If you would rather build a whole store, start with the [tutorial](../tutorial/catalog.md). It has a products table of its own, so use a separate application for it.

## Creating the model

First, create the model, with a migration for its table and a factory:

```sh
php artisan make:model Product --migration --factory
```

Describe the table in the migration:

```php title="database/migrations/2026_12_10_090000_create_products_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('products', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->string('sku', 32)->unique();
            $table->decimal('price', 10, 2);
            $table->integer('stock')->default(0);
            $table->timestamps();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('products');
    }
};
```

Then run it:

```sh
php artisan migrate
```

Next, fill in the model and the factory, which your test will use to make products:

```php title="app/Models/Product.php"
use Database\Factories\ProductFactory;
use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;

class Product extends Model
{
    /** @use HasFactory<ProductFactory> */
    use HasFactory;

    protected function casts(): array
    {
        return [
            'price' => 'decimal:2',
            'stock' => 'integer',
        ];
    }
}
```

```php title="database/factories/ProductFactory.php"
use App\Models\Product;
use Illuminate\Database\Eloquent\Factories\Factory;
use Illuminate\Support\Str;

/** @extends Factory<Product> */
class ProductFactory extends Factory
{
    public function definition(): array
    {
        return [
            'name' => Str::headline(Str::random(8)),
            'sku' => 'SKU-'.Str::upper(Str::random(6)),
            'price' => random_int(5, 500),
            'stock' => 0,
        ];
    }
}
```

## Generating the resource

A [resource](../resources/index.md) gives a model its pages in the panel. The command reads your model and its table, and writes the fields and columns for you. It leaves out of the form what a user never fills in, such as the ID and the dates:

```sh
php artisan make:halogen-resource Product
```

The command writes the resource in `app/Admin/ProductResource.php`, where your panel finds it, and a test. The model has no policy, so the command asks who may manage the products and writes the answer in `app/Policies/ProductPolicy.php`. Choose **Everyone who may open the panel**.

Start your application with `php artisan serve`, open `/admin` and choose **Products**. The list is empty, and the form already works.

## Changing the form

Change the generated form so that the price has a dollar sign, the stock has a unit and neither can be negative:

```php title="app/Admin/ProductResource.php" preview="An empty form with a name, an SKU, a price with a dollar sign and a stock field with a units suffix."
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $product): Form
{
    return Form::make([
        TextInput::make($product->name)->required()->maxLength(255),
        TextInput::make($product->sku)->label('SKU')->required()->maxLength(32)->unique(),
        TextInput::make($product->price)->prefix('$')->required()->minValue(0),
        TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
    ]);
}
```

Each field comes from the model. The `price` column is a decimal, so Halogen accepts only numbers and keeps every digit as it was typed. A user who saves the form without a price sees an error under that field.

[Forms](../forms/index.md) lists the other fields you may use.

## Changing the table

Next, decide what the list shows. This table puts the SKU under the name, formats the price and lets your team sort and search:

```php title="app/Admin/ProductResource.php" preview="A list of three products with the SKU under each name, prices in dollars and the units in stock."
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

public function table(Columns $product): Table
{
    return Table::make([
        TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
        TextColumn::make($product->price)->money('USD')->sortable(),
        TextColumn::make($product->stock)->numeric(0)->sortable(),
    ]);
}
```

Create a product called "Desk Lamp" with the SKU `LAMP-01`, a price of 25 and 5 in stock. Then try a second product with the same SKU. The form keeps what you typed and says that the SKU is taken.

## Choosing who may do what

A resource asks its [policy](../users/policies.md) before every page and every change. Yours says yes to everything. Change it so that a product can only be deleted once it has sold out:

```php title="app/Policies/ProductPolicy.php"
use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Product $product): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Product $product): bool
    {
        return true;
    }

    // A product leaves the catalog once it has sold out.
    public function delete(User $user, Product $product): Response
    {
        return $product->stock === 0
            ? Response::allow()
            : Response::deny('Sell out a product before you delete it.');
    }
}
```

Open the row menu of the desk lamp. **Delete** is missing, because the policy refuses it. Edit the lamp, set its stock to 0, and **Delete** is there.

The policy is also asked when a request arrives, so nobody can delete the product by calling its address.

## Running the test

A test keeps the panel working while you change it. This one uses [Pest](https://pestphp.com). If your application doesn't have it, add it with its Laravel plugin:

```sh
composer require pestphp/pest pestphp/pest-plugin-laravel --dev --with-all-dependencies
vendor/bin/pest --init
```

Halogen's test helpers check each page that they open against a JSON schema, and need a package for it:

```sh
composer require opis/json-schema --dev
```

Then create the test:

```sh
php artisan make:test ProductResourceTest --pest
```

This one adds a product, tries its SKU a second time, and deletes a product once it has sold out:

```php title="tests/Feature/ProductResourceTest.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Action\DeleteAction;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertModelMissing;

uses(InteractsWithPanels::class, RefreshDatabase::class);

beforeEach(fn () => actingAs(User::factory()->create()));

it('adds a product with a SKU of its own', function () {
    /** @var TestCase $this */
    $products = $this->panel()->resource(ProductResource::class);
    $input = ['name' => 'Desk Lamp', 'sku' => 'LAMP-01', 'price' => '25', 'stock' => 5];

    $products->store($input)->assertSaved();
    $products->index()->assertCanSeeTableRecords(Product::query()->firstOrFail());

    $products->store($input)->assertInvalid('sku');
});

it('deletes a product only once it has sold out', function () {
    /** @var TestCase $this */
    $products = $this->panel()->resource(ProductResource::class);
    $lamp = Product::factory()->create(['stock' => 5]);

    $products->callAction(DeleteAction::class, $lamp)->assertForbidden();

    $lamp->forceFill(['stock' => 0])->save();
    $products->callAction(DeleteAction::class, $lamp)->assertSaved();
    assertModelMissing($lamp);
});
```

Run it:

```sh
php artisan test --filter=ProductResourceTest
```

[Testing](../testing/index.md) shows what else you may check.

## Next steps

- The [tutorial](../tutorial/catalog.md) builds a store with photos, categories, orders and a dashboard.
- [Fields](../forms/fields.md) and [Columns](../tables/columns.md) explain what every field and column can do.
- [How It Works](how-it-works.md) follows a request through the panel.
