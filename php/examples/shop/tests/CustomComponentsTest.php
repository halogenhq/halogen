<?php

declare(strict_types=1);

use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use Docs\Components\Snippets;
use Tests\Samples\Stepper;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\get;

it('steps the stock in a component, and shows it as a bar', function () {
    /** @var TestCase $this */
    Stepper::serve();
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);

    $products->update($product, ['name' => $product->name, 'stock' => 40])->assertRedirect();
    $products->update($product, ['name' => $product->name, 'stock' => 'many'])->assertInvalid('stock');
    expect($product->refresh()->stock)->toBe(40);
    $products->index()->assertProp('resource.table.columns.1.props', ['reorderAt' => 10, 'fullAt' => 100]);
});

it('loads the scripts and styles of the panel', function () {
    ServesPanel::signIn(Role::Admin);
    Stepper::publish('build/halogen-extensions/extensions.js', 'css/print.css');
    ServesPanel::serve(Snippets::styled());
    get('/admin')->assertSee('/css/print.css?id=')->assertDontSee('extensions.js');

    ServesPanel::serve(Snippets::one());
    get('/admin')->assertSee('/build/halogen-extensions/extensions.js?id=')->assertDontSee('print.css');
});
