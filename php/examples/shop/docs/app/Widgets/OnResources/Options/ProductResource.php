<?php

declare(strict_types=1);

namespace Docs\Widgets\OnResources\Options;

use App\Models\Product;
use Docs\Widgets\OnResources\StockLevels;
use Halogen\Action\Page;
use Halogen\Eloquent\Column;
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

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    // #region widgets/dashboards/widgets-3
    public function headerWidgets(): array
    {
        return [StockLevels::make()->on(Page::Index)->visibleFor('create')->poll(60)];
    }
    // #endregion widgets/dashboards/widgets-3

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()->maxLength(255)]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)]);
    }
}
