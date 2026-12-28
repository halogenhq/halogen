<?php

declare(strict_types=1);

use App\Admin\CustomerResource;
use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product as ShopProduct;
use App\Models\User;
use Docs\Introduction\CustomerResource as IntroductionResource;
use Docs\Quickstart\Product;
use Halogen\Action\DeleteAction;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Gate;
use Tests\Samples\Quickstart;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\assertModelMissing;

beforeEach(fn () => Quickstart::start());

it('draws the form and the table that the previews show', function () {
    /** @var TestCase $this */
    Gate::define('open-admin', fn (): bool => true);
    actingAs(User::factory()->create(['role' => Role::Admin]));
    $products = $this->panel()->resource(ProductResource::class);
    $form = decoded(json_decode((string) file_get_contents(scene('getting-started/quickstart/form'))));
    $table = decoded(json_decode((string) file_get_contents(scene('getting-started/quickstart/table'))));

    expect($products->create()->prop('resource.form'))->toEqual($form['form'])
        ->and($products->index()->prop('resource.table.columns'))->toEqual(Arr::get($table, 'resource.table.columns'));
});

it('draws the customers that the introduction shows', function () {
    /** @var TestCase $this */
    app()->bind(CustomerResource::class, IntroductionResource::class);
    ServesPanel::signIn(Role::Admin);
    $customers = $this->panel()->resource(CustomerResource::class);
    $scene = decoded(json_decode((string) file_get_contents(scene('getting-started/index/1'))));

    expect($customers->create()->prop('resource.form'))->toEqual(Arr::get($scene, 'resource.form'))
        ->and($customers->index()->prop('resource.table.columns'))->toEqual(Arr::get($scene, 'resource.table.columns'));
});

it('makes a product of the model', function () {
    $product = new Product()->forceFill(['name' => 'Desk Lamp', 'sku' => 'LAMP-01', 'price' => 25]);
    $product->save();
    $product->refresh();

    expect($product->price)->toBe('25.00')->and($product->stock)->toBe(0);
});

it('adds a product with a SKU of its own, and deletes it only once it has sold out', function () {
    /** @var TestCase $this */
    actingAs(User::factory()->create());
    $products = $this->panel()->resource(ProductResource::class);
    $input = ['name' => 'Desk Lamp', 'sku' => 'LAMP-01', 'price' => '25', 'stock' => 5];

    $products->store($input)->assertSaved();
    $products->store($input)->assertInvalid('sku');

    $lamp = ShopProduct::query()->firstOrFail();
    $products->callAction(DeleteAction::class, $lamp)->assertForbidden();
    $lamp->forceFill(['stock' => 0])->save();
    $products->callAction(DeleteAction::class, $lamp)->assertSaved();
    assertModelMissing($lamp);
});
