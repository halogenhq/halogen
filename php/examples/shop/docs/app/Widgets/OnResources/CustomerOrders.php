<?php

declare(strict_types=1);

namespace Docs\Widgets\OnResources;

// #region widgets/dashboards/widgets-2
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class CustomerOrders extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $customer = $context->record(Customer::class);
        $paid = $context->scope(Order::query())
            ->whereBelongsTo($customer)
            ->whereNot('status', OrderStatus::Cancelled);

        return StatsOverview::make([
            Stat::count('Orders', $paid),
            Stat::sum('Spent', $paid, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
// #endregion widgets/dashboards/widgets-2
