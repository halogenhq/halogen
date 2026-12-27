<?php

declare(strict_types=1);

namespace Docs\Library;

// #region resources/file-library/assets
use App\Models\Asset;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TreeSelect;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\ImageColumn;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Asset> */
final class AssetResource extends Resource
{
    public function navigationLabel(): string
    {
        return 'Library';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Images;
    }

    public function recordTitle(Columns $asset): Column
    {
        return $asset->title;
    }

    public function form(Columns $asset): Form
    {
        return Form::make([
            TextInput::make($asset->title)->required()->maxLength(255),
            FileUpload::make($asset->file)->image()->disk('public')->directory('library')->required(),
            TreeSelect::relationship($asset->folder->name, $asset->folder->parent_id)->label('Folder')->nullable(),
        ]);
    }

    public function table(Columns $asset): Table
    {
        return Table::make([
            ImageColumn::make($asset->file)->label('Picture')->decorative()->disk('public'),
            TextColumn::make($asset->title)->searchable()->sortable(),
            TextColumn::relationship($asset->folder->name)->label('Folder')->placeholder('No folder'),
        ])->filters([SelectFilter::relationship($asset->folder->name)->label('Folder')]);
    }
}
// #endregion resources/file-library/assets
