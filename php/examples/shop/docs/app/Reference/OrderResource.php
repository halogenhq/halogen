<?php

declare(strict_types=1);

namespace Docs\Reference;

// #region resources/definition/1
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Schema\Width;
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

    public function navigationIcon(): Icon
    {
        return Icon::ShoppingCart;
    }

    public function navigationGroup(): string
    {
        return 'Sales';
    }

    public function maxContentWidth(): Width
    {
        return Width::Full;
    }

    public function globalSearch(Columns $order): GlobalSearch
    {
        return GlobalSearch::make([$order->number, $order->customer->name]);
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
            Select::relationship($order->customer->name)->searchable()->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->sortable()->searchable(),
        ]);
    }
}
// #endregion resources/definition/1
