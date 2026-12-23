<?php

declare(strict_types=1);

namespace Docs\Nested;

use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Navigation\SubNavigationPage;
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

    // #region resources/nested-resources/sub-navigation
    public function recordSubNavigation(): array
    {
        return [
            SubNavigationPage::view(),
            SubNavigationPage::edit(),
            SubNavigationPage::resource(OrderItemResource::class),
        ];
    }
    // #endregion resources/nested-resources/sub-navigation
}
