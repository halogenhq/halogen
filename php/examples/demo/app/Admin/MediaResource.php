<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\MediaFile;
use App\Stores\MediaStore;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\PanelLayout;
use Halogen\Table\ImageColumn;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

/**
 * The images of the articles, which editors rename for what they show and delete once no article shows them. Images arrive
 * through the rich editor, and one has nothing to show beyond its row.
 *
 * @extends \Halogen\Resource<MediaFile>
 */
final class MediaResource extends Resource
{
    protected string $model = MediaFile::class;

    protected ?string $recordStore = MediaStore::class;

    public function slug(): string
    {
        return 'media';
    }

    public function modelLabel(): string
    {
        return __('image');
    }

    public function pluralModelLabel(): string
    {
        return __('images');
    }

    public function navigationLabel(): string
    {
        return __('Media');
    }

    public function navigationIcon(): Icon
    {
        return Icon::Images;
    }

    public function navigationGroup(): string
    {
        return Desk::Newsroom->value;
    }

    public function navigationSort(): int
    {
        return 3;
    }

    public function recordTitle(Columns $image): Column
    {
        return $image->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasViewPage(): bool
    {
        return false;
    }

    public function form(Columns $image): Form
    {
        return Form::make([
            // The editor of an article alone uploads the picture.
            FileUpload::make($image->image)->label(__('Image'))->image()->disk('local')->panelLayout(PanelLayout::Grid)->openable()->disabled()->withoutDeletingFilesWithRecord(),
            TextInput::make($image->name)->label(__('File name'))
                ->helperText(__('Name the image for what it shows, keeping its extension, as hanoi-meetup-stage.jpg.'))
                ->required()->maxLength(255),
        ]);
    }

    public function table(Columns $image): Table
    {
        return Table::make([
            ImageColumn::make($image->image)->decorative()->disk('local')->imageWidth(72)->imageHeight(48)->openable(),
            TextColumn::make($image->name)->label(__('File name'))->sortable()->searchable(),
            // In kilobytes of 1,000 bytes, as a photo is weighed for the web.
            TextColumn::make($image->size)->divideBy(1000)->numeric(1)->suffix(' kB')->sortable()->summarize(Sum::make()),
            TextColumn::make($image->modified_at)->label(__('Uploaded'))->since()->sortable(),
        ])->defaultSort($image->modified_at, SortDirection::Descending)->paginated([25, 50]);
    }

    /** The newsletter's layout script asks for each image by name, since an editor may have renamed or deleted it. */
    public function api(Columns $image): ApiAccess
    {
        return ApiAccess::read();
    }
}
