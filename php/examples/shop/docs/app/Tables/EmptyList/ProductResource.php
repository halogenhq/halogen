<?php

declare(strict_types=1);

namespace Docs\Tables\EmptyList;

// #region tables/layout/empty-state-2
use App\Models\Product;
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

    public function form(Columns $product): Form
    {
        return Form::make([TextInput::make($product->name)->required()]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)])
            ->emptyStateActions(SyncSupplierCatalog::class);
    }

    public function indexHeaderActions(): array
    {
        return [SyncSupplierCatalog::class];
    }
}
// #endregion tables/layout/empty-state-2
