<?php

declare(strict_types=1);

namespace Docs\Stores;

// #region resources/record-stores/2
use App\Models\ProductPhoto;
use App\Stores\ProductPhotos;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/** @extends \Halogen\Resource<ProductPhoto> */
final class PhotoResource extends Resource
{
    protected string $model = ProductPhoto::class;

    protected ?string $recordStore = ProductPhotos::class;

    public function slug(): string
    {
        return 'photos';
    }

    public function modelLabel(): string
    {
        return 'photo';
    }

    public function pluralModelLabel(): string
    {
        return 'photos';
    }

    public function navigationLabel(): string
    {
        return 'Photos';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Images;
    }

    public function recordTitle(Columns $photo): Column
    {
        return $photo->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    // The product's form changes the photos.
    public function form(Columns $photo): Form
    {
        return Form::make([]);
    }

    public function table(Columns $photo): Table
    {
        return Table::make([
            TextColumn::make($photo->name)->label('File name')->sortable()->searchable(),
            TextColumn::make($photo->size)->numeric(0)->suffix(' bytes')->sortable(),
        ])->defaultSort($photo->size, SortDirection::Descending)->paginated([25, 50]);
    }
}
// #endregion resources/record-stores/2
