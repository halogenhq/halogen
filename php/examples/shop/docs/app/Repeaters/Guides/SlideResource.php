<?php

declare(strict_types=1);

namespace Docs\Repeaters\Guides;

use Docs\Models\Slide;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Slide> */
final class SlideResource extends Resource
{
    protected string $model = Slide::class;

    public function recordTitle(Columns $slide): Column
    {
        return $slide->heading;
    }

    public function form(Columns $slide): Form
    {
        return Form::make([
            TextInput::make($slide->heading)->required(),
        ]);
    }

    public function table(Columns $slide): Table
    {
        return Table::make([TextColumn::make($slide->heading)]);
    }
}
