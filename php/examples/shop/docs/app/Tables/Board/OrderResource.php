<?php

declare(strict_types=1);

namespace Docs\Tables\Board;

// #region tables/board/1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Resource;
use Halogen\Table\Board;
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

    public function form(Columns $order): Form
    {
        return Form::make([Select::enum($order->status)->required()]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->cardTitle(),
            TextColumn::make($order->shipping_country)->cardBadge(),
            TextColumn::make($order->total)->money('USD')->cardMeta(),
        ])->board(Board::enum($order->status));
    }
}
// #endregion tables/board/1
