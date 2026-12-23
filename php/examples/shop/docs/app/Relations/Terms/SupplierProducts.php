<?php

declare(strict_types=1);

namespace Docs\Relations\Terms;

use App\Models\Product;
use Docs\Models\Supplier;
use Docs\Models\Supply;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\RelationManager;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Product> */
final class SupplierProducts extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->products;
    }

    // #region resources/managing-relationships/join-row
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function joinRowForm(): Form
    {
        $supply = new Columns(Supply::class);

        return Form::make([
            Toggle::make($supply->preferred),
            TextInput::make($supply->lead_time_days)->nullable()->minValue(0)->suffix('days'),
        ]);
    }

    public function table(Columns $product): Table
    {
        $supply = new Columns(Supply::class);

        return Table::make([
            TextColumn::make($product->name)->searchable(),
            IconColumn::boolean($supply->preferred),
            TextColumn::make($supply->lead_time_days)->suffix(' days'),
        ])->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([]);
    }

    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()];
    }
    // #endregion resources/managing-relationships/join-row
}
