<?php

declare(strict_types=1);

namespace App\Admin\RelationManagers;

// #region resources/relation-managers/3
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, Order> */
class CustomerOrders extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->orders;
    }

    public function icon(): Icon
    {
        return Icon::ShoppingCart;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->prefix('#')->searchable(),
            TextColumn::make($order->status)
                ->badge()
                ->labels(OrderStatus::labels())
                ->colors(OrderStatus::colors()),
            TextColumn::make($order->total)->money('USD'),
            TextColumn::make($order->placed_at)->dateTime()->sortable(),
        ]);
    }
}
// #endregion resources/relation-managers/3
