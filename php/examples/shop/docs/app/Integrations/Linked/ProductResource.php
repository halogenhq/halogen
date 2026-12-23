<?php

declare(strict_types=1);

namespace Docs\Integrations\Linked;

use App\Models\Product;
use Docs\Integrations\ProductTags;
use Halogen\Ai\AiAccess;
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

    // #region integrations/resource-access/relationships
    public function relationManagers(): array
    {
        return [ProductTags::class];
    }

    public function ai(Columns $product): AiAccess
    {
        return AiAccess::read()->relationManager(ProductTags::class);
    }
    // #endregion integrations/resource-access/relationships

    // #region integrations/http-api/relationships
    public function api(Columns $product): ApiAccess
    {
        return ApiAccess::read()->relationManager(ProductTags::class);
    }
    // #endregion integrations/http-api/relationships
}
