<?php

declare(strict_types=1);

namespace Docs\Widgets;

// #region widgets/stats/3
use App\Admin\OrderResource;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class CustomerSpend extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $customer = $context->record(Customer::class);
        $orders = $context->scope(Order::query())->whereBelongsTo($customer);

        if ($orders->doesntExist()) {
            return StatsOverview::make([])->emptyState(
                EmptyState::make('No orders yet')
                    ->description('What the customer spends shows here.')
                    ->icon(Icon::ShoppingCart)
                    ->action('New order', OrderResource::createUrl()),
            );
        }

        return StatsOverview::make([
            Stat::count('Orders', $orders),
            Stat::sum('Spent', $orders, (new Columns(Order::class))->total)->money('USD'),
        ]);
    }
}
// #endregion widgets/stats/3
