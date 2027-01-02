<?php

declare(strict_types=1);

namespace Docs\Hooks\Featured;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([Toggle::make($product->featured)]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }

    // #region resources/lifecycle-hooks/feature-alone
    private function featureAlone(Product $product): void
    {
        if ($product->featured) {
            Product::query()->where('featured', true)->whereKeyNot($product->id)->update(['featured' => false]);
        }
    }
    // #endregion resources/lifecycle-hooks/feature-alone

    // #region resources/lifecycle-hooks/one-record
    #[\Override]
    public function afterCreate(Model $product): void
    {
        $this->featureAlone($product);
    }

    #[\Override]
    public function afterSave(Model $product): void
    {
        $this->featureAlone($product);
    }
    // #endregion resources/lifecycle-hooks/one-record
}
