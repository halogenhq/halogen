<?php

declare(strict_types=1);

use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\User;
use Docs\Quickstart\Product;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Gate;
use Tests\Samples\Quickstart;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

beforeEach(fn () => Quickstart::start());

it('draws the form and the table that the previews show', function () {
    /** @var TestCase $this */
    Gate::define('view-panel', fn (): bool => true);
    actingAs(User::factory()->create(['role' => Role::Admin]));
    $products = $this->panel()->resource(ProductResource::class);
    $form = decoded(json_decode((string) file_get_contents(scene('getting-started/quickstart/form'))));
    $table = decoded(json_decode((string) file_get_contents(scene('getting-started/quickstart/table'))));

    expect($products->create()->prop('resource.form'))->toEqual($form['form'])
        ->and($products->index()->prop('resource.table.columns'))->toEqual(Arr::get($table, 'resource.table.columns'));
});

it('makes a product of the model', function () {
    $product = new Product()->forceFill(['name' => 'Desk Lamp', 'sku' => 'LAMP-01', 'price' => 25]);
    $product->save();
    $product->refresh();

    expect($product->price)->toBe('25.00')->and($product->stock)->toBe(0);
});
