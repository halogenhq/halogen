<?php

declare(strict_types=1);

namespace Docs\Forms\Totals;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Tab;
use Halogen\Form\Tabs;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    protected string $model = Order::class;

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    // #region forms/sections/tabs-9
    public function form(Columns $order): Form
    {
        return Form::make([
            Tabs::make([
                Tab::make('Order')->schema([
                    TextInput::make($order->number)->required(),
                ]),
                Tab::make('Totals')->visibleFor('viewTotal')->schema([
                    TextInput::make($order->total)->prefix('$')->required()->default(0),
                ]),
            ]),
        ]);
    }
    // #endregion forms/sections/tabs-9

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
