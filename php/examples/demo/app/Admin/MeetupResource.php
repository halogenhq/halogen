<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Meetup;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    public function recordTitle(Columns $meetup): Column
    {
        return $meetup->title;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    public function form(Columns $meetup): Form
    {
        return Form::make([
            TextInput::make($meetup->title)->required()->maxLength(255),
            Toggle::make($meetup->online),
            Select::relationship($meetup->venue->name),
            TextInput::make($meetup->stream_url),
            TextInput::make($meetup->capacity),
            TextInput::make($meetup->reserved_seats),
        ]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->title),
            TextColumn::make($meetup->kind),
            TextColumn::relationship($meetup->venue->name),
            IconColumn::boolean($meetup->online),
            TextColumn::make($meetup->starts_at),
            TextColumn::make($meetup->ends_at),
        ]);
    }
}
