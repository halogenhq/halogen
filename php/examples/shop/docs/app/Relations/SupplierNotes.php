<?php

declare(strict_types=1);

namespace Docs\Relations;

// #region resources/relation-managers/supplier-notes
use Docs\Models\Note;
use Docs\Models\Supplier;
use Halogen\Action\AssociateAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Note> */
final class SupplierNotes extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->notes;
    }

    public function form(Columns $note): Form
    {
        return Form::make([
            Textarea::make($note->body)->required()->maxLength(2000),
        ]);
    }

    public function table(Columns $note): Table
    {
        return Table::make([
            TextColumn::make($note->body)->limit(80)->searchable(),
            TextColumn::make($note->created_at)->dateTime()->sortable(),
        ])->recordActions([EditAction::make(), DissociateAction::make()])->toolbarActions([]);
    }

    public function headerActions(Columns $note): array
    {
        return [CreateAction::make(), AssociateAction::make()];
    }
}
// #endregion resources/relation-managers/supplier-notes
