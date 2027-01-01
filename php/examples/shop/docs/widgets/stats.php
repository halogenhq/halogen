<?php

declare(strict_types=1);

use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Carbon\CarbonInterval;
use Docs\Widgets\Written\Warehouses;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\Formatted;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatRange;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\Trend;
use Illuminate\Support\Carbon;

$context = new Context;
$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$stocktake = Carbon::parse('2026-12-01 09:00', 'UTC');
$pickup = Carbon::parse('2026-12-23 15:30', 'UTC');

return [
    'widgets/stats/2' => fn (): StatsOverview => (new Warehouses)->content($context),
    'widgets/stats/5' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/5
        Stat::count('Customers', $context->scope(Customer::query())),
        // #endregion widgets/stats/5
    ]),
    'widgets/stats/7' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/7
        Stat::count('Out of stock', $context->scope(Product::query())->where('stock', 0)),
        // #endregion widgets/stats/7
    ]),
    'widgets/stats/6' => function () use ($context): StatsOverview {
        // #region widgets/stats/6
        $order = new Columns(Order::class);
        $orders = $context->scope(Order::query());

        return StatsOverview::make([
            Stat::avg('Average order', $orders, $order->total)->money('USD'),
            Stat::max('Largest order', $orders, $order->total)->money('USD'),
        ]);
        // #endregion widgets/stats/6
    },
    'widgets/stats/4' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/4
        Stat::make('Carrier', 'Parcelway'),
        // #endregion widgets/stats/4
    ]),
    'widgets/stats/9' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/9
        Stat::make('Shipping, this month', 1250.5)->money('USD'),
        // #endregion widgets/stats/9
    ]),
    'widgets/stats/locale' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/locale
        Stat::make('Shipping, Germany', 1250.5)->money('EUR', 'de-DE'),
        // #endregion widgets/stats/locale
    ]),
    'widgets/stats/dates' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/dates
        Stat::make('Last stocktake', Formatted::date($stocktake)),
        Stat::make('Next pickup', Formatted::dateTime($pickup)),
        // #endregion widgets/stats/dates
    ]),
    'widgets/stats/since' => function (): StatsOverview {
        $order = (new Order)->forceFill(['placed_at' => Carbon::parse('2026-12-19 08:45', 'UTC')]);

        return StatsOverview::make([
            // #region widgets/stats/since
            Stat::make('Last order', Formatted::since($order->placed_at)),
            // #endregion widgets/stats/since
        ]);
    },
    'widgets/stats/formatted-values' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/formatted-values
        Stat::make('Product images', Formatted::bytes(1_250_000_000)),
        Stat::make('Time to ship', Formatted::duration(CarbonInterval::hours(31))),
        // #endregion widgets/stats/formatted-values
    ]),
    'widgets/stats/10' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/10
        Stat::make('Customers', 60)->icon(Icon::Users),
        // #endregion widgets/stats/10
    ]),
    'widgets/stats/11' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/11
        Stat::make('Returns', 4)->description('Last 30 days'),
        // #endregion widgets/stats/11
    ]),
    'widgets/stats/description-icon' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/description-icon
        Stat::make('Orders', 318)
            ->description('12 more than last month')
            ->descriptionIcon(Icon::TrendingUp)
            ->descriptionColor(Color::Success),
        // #endregion widgets/stats/description-icon
    ]),
    'widgets/stats/description-values' => function (): StatsOverview {
        $order = (new Order)->forceFill(['placed_at' => Carbon::parse('2026-12-22 08:45', 'UTC')]);

        return StatsOverview::make([
            // #region widgets/stats/description-values
            Stat::make('Orders today', 18)
                ->description('The last one at :placed')
                ->descriptionValue('placed', Formatted::time($order->placed_at)),
            // #endregion widgets/stats/description-values
        ]);
    },
    'widgets/stats/13' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/13
        Stat::make('Returns', 4)->description('Up from 1')->color(Color::Danger),
        // #endregion widgets/stats/13
    ]),
    'widgets/stats/8' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/8
        Stat::count('New customers', $context->scope(Customer::query()))
            ->comparePrevious($customer->created_at, 30),
        // #endregion widgets/stats/8
    ]),
    'widgets/stats/ranges' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/ranges
        Stat::count('New customers', $context->scope(Customer::query()))
            ->comparePrevious($customer->created_at, 30)
            ->ranges(
                StatRange::days(7),
                StatRange::days(30),
                StatRange::days(90),
                StatRange::monthToDate(),
                StatRange::yearToDate(),
            ),
        // #endregion widgets/stats/ranges
    ]),
    'widgets/stats/given-days' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/given-days
        Stat::count('New customers during the sale', $context->scope(Customer::query()))
            ->compareBetween($customer->created_at, Carbon::parse('2026-11-20'), Carbon::parse('2026-11-30')),
        // #endregion widgets/stats/given-days
    ]),
    'widgets/stats/sparkline' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/sparkline
        Stat::make('Orders, last 7 days', 318)
            ->chart([38, 41, 36, 44, 52, 49, 58])
            ->chartColor(Color::Success),
        // #endregion widgets/stats/sparkline
    ]),
    'widgets/stats/12' => function () use ($context): StatsOverview {
        // #region widgets/stats/12
        $orders = $context->scope(Order::query());
        $days = Trend::of($orders, (new Columns(Order::class))->placed_at)
            ->per(Interval::Day)
            ->last(30)
            ->count();

        $stat = Stat::count('Orders', $orders)->chart($days);
        // #endregion widgets/stats/12

        return StatsOverview::make([$stat]);
    },
    'widgets/stats/targets' => function () use ($context): StatsOverview {
        $order = new Columns(Order::class);

        return StatsOverview::make([
            // #region widgets/stats/targets
            Stat::sum('Revenue, last 30 days', $context->scope(Order::query()), $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->target(25_000),
            // #endregion widgets/stats/targets
        ]);
    },
    'widgets/stats/thresholds' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/thresholds
        Stat::make('Packed today', 34)
            ->target(60)
            ->color(Color::Danger)
            ->thresholds([50 => Color::Warning, 90 => Color::Success]),
        // #endregion widgets/stats/thresholds
    ]),
    'widgets/stats/target-colors' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/target-colors
        Stat::make('Shelves in use', 88)->target(100)->lowerIsBetter(),
        // #endregion widgets/stats/target-colors
    ]),
    'widgets/stats/14' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/14
        Stat::make('Pending', 12)->url('/admin/orders?tab=pending'),
        // #endregion widgets/stats/14
    ]),
    'widgets/stats/15' => fn (): StatsOverview => StatsOverview::make([
        // #region widgets/stats/15
        Stat::make('Pending', 12)
            ->url(ListUrl::to(OrderResource::class)->tab('pending')),
        Stat::make('Archived', 3)
            ->url(ListUrl::to(ProductResource::class)->filter($product->status, ProductStatus::Archived)),
        // #endregion widgets/stats/15
    ]),
    'widgets/stats/empty-state' => function (): StatsOverview {
        // #region widgets/stats/empty-state
        return StatsOverview::make([])->emptyState(
            EmptyState::make('No orders yet')
                ->description('What the customer spends shows here.')
                ->icon(Icon::ShoppingCart)
                ->action('New order', '/admin/orders/create'),
        );
        // #endregion widgets/stats/empty-state
    },
];
