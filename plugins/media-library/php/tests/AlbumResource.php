<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\MediaLibrary\MediaCollection;
use Halogen\MediaLibrary\MediaProperty;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Album> */
final class AlbumResource extends Resource
{
    protected string $model = Album::class;

    private static function photos(): MediaCollection
    {
        return MediaCollection::make('photos')->imageEditor()->existingMedia()->properties([
            MediaProperty::alternativeText()->required()->helperText('Say what the photo shows.'),
            MediaProperty::caption(),
            MediaProperty::credit(),
            MediaProperty::make('licence')->maxLength(10),
        ]);
    }

    private static function slides(): MediaCollection
    {
        return MediaCollection::make('slides')->properties([MediaProperty::alternativeText()->translatable()->required(), MediaProperty::credit()->key('photographer')]);
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function recordTitle(Columns $album): Column
    {
        return $album->title;
    }

    public function form(Columns $album): Form
    {
        return Form::make([
            TextInput::make($album->title)->required(),
            self::photos()->input($album->input('photos')),
            self::slides()->input($album->input('slides')),
        ]);
    }

    public function infolist(Columns $album): Infolist
    {
        return Infolist::make([self::photos()->entry('photo_wall'), self::slides()->entry('slide_wall')]);
    }

    public function table(Columns $album): Table
    {
        return Table::make([TextColumn::make($album->title)]);
    }

    public function ai(Columns $album): AiAccess
    {
        return AiAccess::read()->create()->update();
    }
}
