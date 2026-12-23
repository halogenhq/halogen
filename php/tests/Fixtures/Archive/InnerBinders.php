<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\FileEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Binder, Binder> */
final class InnerBinders extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->inner;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required(), FileEntry::make($columns->label)->disk('local')]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->name)])->recordActions([EditAction::make(), DeleteAction::make()]);
    }
}
