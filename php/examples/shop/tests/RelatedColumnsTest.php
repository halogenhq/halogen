<?php

declare(strict_types=1);

use App\Admin\TagResource;
use Docs\Tables\ProductResource;
use Docs\Tables\ProductTags;
use Halogen\Declarations;

it('declares a column of the row that links a tag to a product', function () {
    app(Declarations::class)->checkWithSchema([new ProductResource, new TagResource]);
    expect((new ProductResource)->relationManagers())->toBe([ProductTags::class]);
});
