<?php

declare(strict_types=1);

namespace Docs\Repeaters\Guides;

use Docs\Models\Guide;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Guide> */
final class GuideResource extends Resource
{
    protected string $model = Guide::class;

    public function recordTitle(Columns $guide): Column
    {
        return $guide->title;
    }

    public function form(Columns $guide): Form
    {
        return Form::make([
            // #region forms/repeater/order-column
            Repeater::hasMany($guide->steps, fn (Columns $step): array => [
                TextInput::make($step->title)->required(),
            ])->orderColumn(fn (Columns $step) => $step->position),
            // #endregion forms/repeater/order-column
        ]);
    }

    public function table(Columns $guide): Table
    {
        return Table::make([TextColumn::make($guide->title)]);
    }
}
