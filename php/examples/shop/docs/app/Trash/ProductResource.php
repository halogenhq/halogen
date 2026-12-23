<?php

declare(strict_types=1);

namespace Docs\Trash;

use Docs\Models\Product;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\RestoreAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\FiltersLayout;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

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
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    // #region resources/soft-deletes/trashed-filter-1
    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ])
            ->filtersLayout(FiltersLayout::AboveContent)
            ->filters([
                TrashedFilter::make()
                    ->name('deleted')
                    ->label('Deleted products')
                    ->alwaysVisible(),
            ])
            ->recordActions([
                ActionGroup::make([
                    DeleteAction::make(),
                    RestoreAction::make(),
                    ForceDeleteAction::make(),
                ]),
            ]);
    }
    // #endregion resources/soft-deletes/trashed-filter-1
}
