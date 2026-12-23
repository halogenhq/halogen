<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region getting-started/tutorial/quickstart-7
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
// #endregion getting-started/tutorial/quickstart-7

beforeEach(fn () => Quickstart::start());
