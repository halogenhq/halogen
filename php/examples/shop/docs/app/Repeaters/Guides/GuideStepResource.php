<?php

declare(strict_types=1);

namespace Docs\Repeaters\Guides;

use Docs\Models\GuideStep;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<GuideStep> */
final class GuideStepResource extends Resource
{
    protected string $model = GuideStep::class;

    public function recordTitle(Columns $step): Column
    {
        return $step->title;
    }

    public function form(Columns $step): Form
    {
        return Form::make([
            TextInput::make($step->title)->required(),
        ]);
    }

    public function table(Columns $step): Table
    {
        return Table::make([TextColumn::make($step->title)]);
    }
}
