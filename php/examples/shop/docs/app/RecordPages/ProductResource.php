<?php

declare(strict_types=1);

namespace Docs\RecordPages;

use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
class ProductResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }

    // #region resources/record-pages/register
    public function recordSubNavigation(): array
    {
        return [
            SubNavigationPage::view(),
            SubNavigationPage::edit(),
            SubNavigationPage::page(StockPage::class),
        ];
    }
    // #endregion resources/record-pages/register
}
