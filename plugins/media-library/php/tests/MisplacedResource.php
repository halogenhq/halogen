<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary\Tests;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\MediaLibrary\MediaCollection;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Member|Meetup> */
final class MisplacedResource extends Resource
{
    /** @var class-string<Member|Meetup> */
    public static string $of = Member::class;

    public static string $collection = '';

    public function __construct()
    {
        $this->model = self::$of;
    }

    public function form(Columns $record): Form
    {
        return Form::make([MediaCollection::make(self::$collection)->input($record->input('photos'))]);
    }

    public function table(Columns $record): Table
    {
        return Table::make([TextColumn::make($record->id)]);
    }
}
