<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Festival;

use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Rider> */
final class RiderResource extends Resource
{
    protected string $model = Rider::class;

    public function recordTitle(Columns $rider): Column
    {
        return $rider->contact;
    }

    public function form(Columns $rider): Form
    {
        return Form::make([TextInput::make($rider->contact)->required()]);
    }

    public function table(Columns $rider): Table
    {
        return Table::make([TextColumn::make($rider->contact)]);
    }

    public function formLocked(Model $record): ?string
    {
        return $record->signed ? 'The band signed it.' : null;
    }
}
