<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends RelationManager<Issue, Article> */
final class IssueArticles extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->articles;
    }

    public function icon(): Icon
    {
        return Icon::Newspaper;
    }

    public function isVisible(Model $owner): bool
    {
        return $owner->note !== 'embargoed';
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->title)->required()->unique()->maxLength(120),
            Select::relationship($columns->author->name)->required(),
        ]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([
            TextColumn::make($columns->title)->searchable()->sortable(),
            TextColumn::relationship($columns->author->name)->urlToRelated(),
        ])->recordActions([EditAction::make(), DeleteAction::make(), Move::class])->toolbarActions([DeleteBulkAction::make(), MoveSelected::class]);
    }
}
