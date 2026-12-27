<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\MediaLibrary\MediaCollection;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use RuntimeException;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    private static function photos(): MediaCollection
    {
        return MediaCollection::make('photos')->preview('thumb')->maxFiles(3)->maxSize(64)->reorderable()->imageEditor()->existingMedia();
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function recordTitle(Columns $meetup): Column
    {
        return $meetup->title;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required(),
            self::photos()->input($meetup->input('photos')),
            MediaCollection::make('cover')->existingMedia()->input($meetup->input('cover')),
            MediaCollection::make('papers')->preview('thumb')->input($meetup->input('papers')),
        ]);
    }

    public function infolist(Columns $meetup): Infolist
    {
        return Infolist::make([self::photos()->entry('photo_wall')]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([TextColumn::make($meetup->title), self::photos()->column('photo_wall')->limit(2)])
            ->recordActions([EditAction::make(), ReplicateAction::make()]);
    }

    public function ai(Columns $meetup): AiAccess
    {
        return AiAccess::read()->create()->update();
    }

    public function afterSave(Model $record): void
    {
        if ($record->title === 'Doomed') {
            throw new RuntimeException('The save fails late.');
        }
    }
}
