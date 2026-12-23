<?php

declare(strict_types=1);

namespace Docs\Appearance;

// #region panels/branding/colors-5
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\CustomColor;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function form(Columns $product): Form
    {
        return Form::make([Toggle::make($product->featured)]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            IconColumn::make($product->featured)->trueColor(new CustomColor('teal')),
        ]);
    }
}
// #endregion panels/branding/colors-5
