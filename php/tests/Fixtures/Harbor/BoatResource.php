<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Harbor;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<Boat> */
final class BoatResource extends Resource
{
    protected string $model = Boat::class;

    public function query(Builder $query): Builder
    {
        return $query->where('scrapped', false);
    }

    public function recordTitle(Columns $boat): Column
    {
        return $boat->name;
    }

    public function form(Columns $boat): Form
    {
        return Form::make([TextInput::make($boat->name)]);
    }

    public function infolist(Columns $boat): Infolist
    {
        return Infolist::make([
            TextEntry::make($boat->name),
            TextEntry::relationship($boat->pier->name)->peekUsing(Pier::class, fn (Columns $pier): array => [$pier->notes, $pier->name, 'boats_count']),
        ]);
    }

    public function table(Columns $boat): Table
    {
        return Table::make([
            TextColumn::make($boat->name),
            TextColumn::relationship($boat->pier->name)->urlToRelated()->peekUsing(Pier::class, fn (Columns $pier): array => [$pier->notes]),
        ]);
    }
}
