<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Academy;

use Halogen\Action\DeleteAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\RedirectPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Context;

/** @extends \Halogen\Resource<Exercise> */
final class ExerciseResource extends Resource
{
    protected string $model = Exercise::class;

    public function parentRelationship(Columns $exercise): Relation
    {
        return $exercise->course;
    }

    public function recordTitle(Columns $exercise): Column
    {
        return $exercise->title;
    }

    public function form(Columns $exercise): Form
    {
        return Form::make([
            TextInput::make($exercise->title)->required()->maxLength(120),
            Toggle::make($exercise->input('remind'))->default(true),
        ]);
    }

    public function infolist(Columns $exercise): Infolist
    {
        return Infolist::make([TextEntry::make($exercise->title)]);
    }

    public function createPageRedirect(Model $exercise): RedirectPage
    {
        return RedirectPage::View;
    }

    public function onInputs(Model $exercise, array $inputs): void
    {
        Context::push('reminded', [$exercise->title, $exercise->wasRecentlyCreated, $inputs]);
    }

    public function table(Columns $exercise): Table
    {
        return Table::make([TextColumn::make($exercise->title)])
            ->filters([TrashedFilter::make()])
            ->recordActions([DeleteAction::make(), RestoreAction::make(), ForceDeleteAction::make()])
            ->toolbarActions([RestoreBulkAction::make(), ForceDeleteBulkAction::make()]);
    }
}
