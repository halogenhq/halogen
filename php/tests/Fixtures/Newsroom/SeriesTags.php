<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\AttachAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/** @extends RelationManager<Series, Tag> */
final class SeriesTags extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->tags;
    }

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required()->unique()->maxLength(120)
            ->afterStateUpdated(fn (FormState $state) => $state->set($columns->name, trim((string) $state->get($columns->name), '#')))]);
    }

    public function createRecord(Model $record, array $inputs): Model
    {
        return Tag::query()->where('name', Str::slug($record->name))->first() ?? parent::createRecord($record, $inputs);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->name)->searchable()->sortable(), TextColumn::make((new Columns(SeriesTag::class))->source)->label('Added by')])
            ->recordActions([EditAction::make(), DetachAction::make()])
            ->toolbarActions([DetachBulkAction::make()]);
    }

    public function headerActions(Columns $columns): array
    {
        return [CreateAction::make(), AttachAction::make()->preload()->pickFromTable()];
    }

    public function joinRowForm(): Form
    {
        return Form::make([TextInput::make((new Columns(SeriesTag::class))->source)->required()->maxLength(20)]);
    }
}
