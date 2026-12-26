<?php

declare(strict_types=1);

namespace Docs\Relations\Files;

use App\Models\Product;
use App\Models\Supplier;
use Halogen\Action\AttachAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Product> */
final class SupplierProducts extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->products;
    }

    // #region resources/managing-relationships/files
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
            FileUpload::make($product->manual)
                ->disk('public')
                ->directory('manuals')
                ->acceptedFileTypes('application/pdf'),
        ]);
    }
    // #endregion resources/managing-relationships/files

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)->searchable()])->recordActions([EditAction::make()]);
    }

    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()];
    }
}
