<?php

declare(strict_types=1);

namespace Docs\Relations;

// #region resources/relation-managers/5
use App\Models\Product;
use Docs\Models\Supplier;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Product> */
class SupplierProducts extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->products;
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
            TextColumn::make($product->stock)->numeric(0),
        ])->recordActions([DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);
    }

    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()];
    }
}
// #endregion resources/relation-managers/5
