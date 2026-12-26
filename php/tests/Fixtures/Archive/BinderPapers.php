<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Archive;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Binder, Paper> */
final class BinderPapers extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->papers;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->title)->required(),
            // Smaller than the paper's own page takes.
            FileUpload::make($columns->cover)->disk('local')->directory('covers')->image()->maxSize(1)->downloadable(),
            // The paper's own form leaves it out.
            FileUpload::make($columns->receipt)->disk('local')->directory('receipts'),
        ]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->title)])->recordActions([ViewAction::make(), EditAction::make(), DeleteAction::make()]);
    }
}
