<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ReplicateAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tags\Tags;
use Spatie\Tags\Tag;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    private static function topics(): Tags
    {
        return Tags::ofType('topic');
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required(),
            self::topics()->input($meetup->input('topics'))->newTagsFor('create', Tag::class),
            Tags::ofType('language')->input($meetup->input('languages'))->newTagsFor('create', Tag::class),
            Tags::untyped()->input($meetup->input('labels')),
        ]);
    }

    public function infolist(Columns $meetup): Infolist
    {
        return Infolist::make([self::topics()->entry('topic_names')]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([TextColumn::make($meetup->title), self::topics()->column('topic_names')])
            ->filters([self::topics()->filter('topics'), self::topics()->filterMatchingAll('every_topic')])
            ->recordActions([EditAction::make(), ReplicateAction::make(), DeleteAction::make()]);
    }

    public function import(Columns $meetup): Importer
    {
        return Importer::make([ImportColumn::make($meetup->title), ImportColumn::make($meetup->input('topics'))]);
    }

    public function ai(Columns $meetup): AiAccess
    {
        return AiAccess::read()->create()->update();
    }
}
