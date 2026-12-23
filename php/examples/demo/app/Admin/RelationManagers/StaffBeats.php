<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

use App\Models\Beat;
use App\Models\Category;
use App\Models\User;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\DatePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<User, Category> */
final class StaffBeats extends RelationManager
{
    public function relationship(Columns $member): Relation
    {
        return $member->categories;
    }

    public function title(): string
    {
        return __('Beats');
    }

    public function icon(): Icon
    {
        return Icon::Folder;
    }

    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            TextInput::make($category->name)->required()->maxLength(255),
            TextInput::make($category->slug)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $category): Table
    {
        $beat = new Columns(Beat::class);

        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            IconColumn::boolean($beat->lead_editor),
            TextColumn::make($beat->since)->date()->placeholder(__('Not recorded')),
        ])->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);
    }

    public function joinRowForm(): Form
    {
        $beat = new Columns(Beat::class);

        return Form::make([
            Toggle::make($beat->lead_editor),
            DatePicker::make($beat->since)->label(__('Covering since')),
        ]);
    }

    public function headerActions(Columns $category): array
    {
        // Two sections under different parents may share a name, which the sections' own table tells apart by their slug.
        return [AttachAction::make()->preload()->pickFromTable()];
    }
}
