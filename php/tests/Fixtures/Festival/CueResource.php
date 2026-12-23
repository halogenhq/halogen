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

/** @extends \Halogen\Resource<Cue> */
final class CueResource extends Resource
{
    protected string $model = Cue::class;

    public function recordTitle(Columns $cue): Column
    {
        return $cue->name;
    }

    public function form(Columns $cue): Form
    {
        return Form::make([TextInput::make($cue->name)->required()]);
    }

    public function table(Columns $cue): Table
    {
        return Table::make([TextColumn::make($cue->name)]);
    }
}
