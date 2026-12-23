<?php

declare(strict_types=1);

namespace Docs\Relations;

use Docs\Models\Teammate;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Teammate> */
final class TeammateResource extends Resource
{
    protected string $model = Teammate::class;

    public function recordTitle(Columns $teammate): Column
    {
        return $teammate->name;
    }

    public function form(Columns $teammate): Form
    {
        return Form::make([TextInput::make($teammate->name)->required()->maxLength(255)]);
    }

    public function table(Columns $teammate): Table
    {
        return Table::make([TextColumn::make($teammate->name)->searchable()]);
    }

    public function relationManagers(): array
    {
        return [TeammatePhoneOrders::class];
    }
}
