<?php

declare(strict_types=1);

namespace Docs\Realtime\Badge;

// #region panels/realtime/live-data-7
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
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

    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $pending = $this->scopedQuery()->where('status', OrderStatus::Pending)->count();

        return $pending === 0 ? null : new NavigationBadge((string) $pending, Color::Warning);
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
            TextColumn::make($order->number),
        ]);
    }
}
// #endregion panels/realtime/live-data-7
