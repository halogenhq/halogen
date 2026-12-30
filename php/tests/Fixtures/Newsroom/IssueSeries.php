<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Newsroom;

use Halogen\Action\AssociateAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** @extends RelationManager<Issue, Series> */
final class IssueSeries extends RelationManager
{
    public function relationship(Columns $owner): Relation
    {
        return $owner->series;
    }

    public function badge(Model $owner): NavigationBadge
    {
        return new NavigationBadge((string) $owner->series()->count());
    }

    public function form(Columns $columns): Form
    {
        return Form::make([
            TextInput::make($columns->title)->required()->maxLength(120),
            Select::belongsToMany($columns->tags->name)->createOptionForm(),
        ]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->title)->searchable()->sortable()])->paginated([1, 25])
            ->recordActions([ViewAction::make()->inModal(), EditAction::make(), DissociateAction::make()->visibleUsing(fn (Series $series): bool => $series->desk !== 'culture')])
            ->toolbarActions([DissociateBulkAction::make()]);
    }

    public function headerActions(Columns $columns): array
    {
        return [CreateAction::make(), AssociateAction::make()->queryUsing(fn (Builder $series): Builder => $series->where('title', '!=', 'Withdrawn')->orWhereNotNull('id'))];
    }
}
