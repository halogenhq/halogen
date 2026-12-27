<?php

declare(strict_types=1);

namespace Docs\Library;

// #region resources/file-library/folders
use App\Models\Folder;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Folder> */
final class FolderResource extends Resource
{
    public function isSimple(): bool
    {
        return true;
    }

    public function navigationIcon(): Icon
    {
        return Icon::FolderTree;
    }

    public function recordTitle(Columns $folder): Column
    {
        return $folder->name;
    }

    public function form(Columns $folder): Form
    {
        return Form::make([
            TextInput::make($folder->name)->required()->maxLength(255),
            TreeSelect::relationship($folder->parent->name, $folder->parent->parent_id)->label('Inside')->nullable()->ignoreRecord(),
        ]);
    }

    public function table(Columns $folder): Table
    {
        return Table::make([
            TextColumn::make($folder->name)->searchable()->sortable(),
            TextColumn::relationship($folder->parent->name)->label('Inside')->placeholder('Top level'),
        ]);
    }
}
// #endregion resources/file-library/folders
