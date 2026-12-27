<?php

declare(strict_types=1);

use App\Admin\TagResource;
use App\Models\Order;
use App\Models\Product;
use Docs\Tables\DailyViews;
use Docs\Tables\ProductResource;
use Docs\Tables\ProductTags;
use Docs\Tables\StudioPhotos;
use Docs\Tables\Tracking;
use Halogen\Declarations;
use Halogen\Files\NamedImage;
use Illuminate\Http\Client\Request;
use Illuminate\Support\Facades\Http;

it('declares a column of the row that links a tag to a product', function () {
    app(Declarations::class)->checkWithSchema([new ProductResource, new TagResource]);
    expect((new ProductResource)->relationManagers())->toBe([ProductTags::class]);
});

it('asks once for the numbers of a page of products', function () {
    Http::fake(['api.analytics.example/daily-views' => Http::response([1 => [3, 5, 4]])]);
    $products = Product::query()->whereKey([1, 2])->get();

    expect(DailyViews::of($products))->toBe([1 => [3, 5, 4]]);
    Http::assertSentCount(1);
    Http::assertSent(fn (Request $request): bool => $request->data() === ['products' => $products->modelKeys()]);
});

it('asks once for the photos of a page of products', function () {
    Http::fake(['api.studio.example/photos' => Http::response([1 => [['name' => 'Front', 'url' => 'https://media.studio.example/front.jpg'], ['name' => 'Contract', 'url' => null]]])]);

    expect(StudioPhotos::of(Product::query()->whereKey([1, 2])->get()))->toEqual([1 => [new NamedImage('Front', 'https://media.studio.example/front.jpg'), new NamedImage('Contract')]]);
    Http::assertSentCount(1);
});

it("asks once where a page's orders are, and says nothing of one that the carrier doesn't know", function () {
    Http::fake(['api.carrier.example/tracking' => Http::response(['10264' => 'Out for delivery'])]);
    [$sent, $unknown] = [Order::query()->where('number', '10264')->firstOrFail(), Order::query()->where('number', '10263')->firstOrFail()];

    expect(Tracking::deliveries($sent->newCollection([$sent, $unknown])))->toBe([$sent->id => 'Out for delivery', $unknown->id => null]);
    Http::assertSentCount(1);
});
