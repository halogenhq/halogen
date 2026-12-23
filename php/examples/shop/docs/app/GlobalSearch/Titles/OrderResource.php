<?php

declare(strict_types=1);

namespace Docs\GlobalSearch\Titles;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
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

    // #region resources/global-search/5
    public function globalSearch(Columns $order): GlobalSearch
    {
        return GlobalSearch::make([$order->number, $order->customer->name])
            ->titleUsing(fn (Order $order): string => "Order #{$order->number}")
            ->urlUsing(fn (Order $order): string => self::indexUrl(['search' => $order->number]));
    }
    // #endregion resources/global-search/5

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }
}
