<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\AgendaItem;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<AgendaItem> */
final class AgendaItemResource extends Resource
{
    protected string $model = AgendaItem::class;

    public function recordTitle(Columns $item): Column
    {
        return $item->title;
    }

    public function isScopedToTenant(): bool
    {
        return false;
    }

    /** A slot opens from its meetup. */
    public function hasNavigation(): bool
    {
        return false;
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            TextInput::make($item->title)->required()->maxLength(255)->columnSpanFull(),
            TimePicker::make($item->starts_at)->required()->minutesStep(5),
            TextInput::make($item->minutes)->minValue(5)->maxValue(240),
            Toggle::make($item->confirmed)->helperText(__('Agreed with its speaker: it can move, but not go.')),
        ])->columns(2);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::make($item->title)->searchable(),
            TextColumn::relationship($item->meetup->title)->label(__('Meetup')),
            TextColumn::make($item->starts_at)->sortable(),
            TextColumn::make($item->minutes),
            IconColumn::boolean($item->confirmed),
        ]);
    }
}
