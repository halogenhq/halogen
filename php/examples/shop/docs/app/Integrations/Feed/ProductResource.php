<?php

declare(strict_types=1);

namespace Docs\Integrations\Feed;

use App\Models\Product;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            TextInput::make($product->price)->required()->minValue(0),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }

    // #region integrations/http-api/6
    public function api(Columns $product): ApiAccess
    {
        return ApiAccess::read()
            ->update()
            ->representation(fn (Product $product): ProductFeedItem => new ProductFeedItem(
                $product->sku,
                $product->name,
                $product->price,
                inStock: $product->stock > 0,
            ))
            ->input(fn (PriceUpdate $update): array => ['price' => $update->price]);
    }
    // #endregion integrations/http-api/6
}
