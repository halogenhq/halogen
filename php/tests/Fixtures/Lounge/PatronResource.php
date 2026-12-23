<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lounge;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends resource<Patron> */
final class PatronResource extends Resource
{
    protected string $model = Patron::class;

    public function form(Columns $columns): Form
    {
        return Form::make([TextInput::make($columns->name)->required()]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([TextColumn::make($columns->name)])->recordActions([Promote::class])->toolbarActions([PromoteAll::class]);
    }
}
