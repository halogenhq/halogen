<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Faults;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Seat> */
class SeatResource extends Resource
{
    protected string $model = Seat::class;

    public function form(Columns $seat): Form
    {
        return Form::make([]);
    }

    public function table(Columns $seat): Table
    {
        return Table::make([TextColumn::make($seat->price)]);
    }
}
