<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Tag> */
class TagResource extends Resource
{
    protected string $model = Tag::class;

    public function isSimple(): bool
    {
        return true;
    }

    public function tenantOwnershipRelationship(Columns $tag): Relation
    {
        return $tag->publication;
    }

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function formLocked(Model $tag): ?string
    {
        return $tag->name === 'Archived' ? 'It is in the archive.' : null;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required()->unique()->maxLength(120),
            Select::relationship($tag->parent->name),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([
            TextColumn::make($tag->name)->searchable()->sortable(),
            TextColumn::relationship($tag->parent->name)->searchable()->sortable(),
        ])->filters([
            TernaryFilter::make($tag->featured),
            // It lets everything through, which the tenant's scope still keeps.
            SelectFilter::relationship($tag->parent->name)->emptyOption()->queryUsing(fn (Builder $tags) => $tags->where('name', '!=', 'Retired')->orWhereNotNull('id')),
        ])->recordActions([ViewAction::make()->inModal(), EditAction::make(), DeleteAction::make(), ReplicateAction::make()]);
    }
}
