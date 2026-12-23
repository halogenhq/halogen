<?php

declare(strict_types=1);

namespace Docs\Navigation\Badge;

// #region panels/navigation/3
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource implements HasNavigationBadge
{
    protected string $model = Order::class;

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20)->unique(),
            Select::relationship($order->customer->name)->required(),
            TextInput::make($order->total)->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $pending = $this->scopedQuery()->where('status', OrderStatus::Pending)->count();

        return $pending === 0 ? null : new NavigationBadge((string) $pending, Color::Warning, 'Pending orders');
    }
}
// #endregion panels/navigation/3
