<?php

declare(strict_types=1);

use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use Docs\Widgets\Written\OrdersPerDay;
use Halogen\Eloquent\Columns;
use Halogen\Schema\ChartType;
use Halogen\Schema\Color;
use Halogen\Schema\Curve;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;
use Halogen\Widgets\Chart;
use Halogen\Widgets\Context;
use Halogen\Widgets\Dataset;
use Halogen\Widgets\EmptyState;
use Halogen\Widgets\ListUrl;
use Halogen\Widgets\Partition;
use Halogen\Widgets\Trend;

$context = new Context;
$type = ChartType::Line;

return [
    'widgets/charts/2' => fn (): Chart => (new OrdersPerDay)->content($context),
    'widgets/charts/chart-type' => function () use ($type): Chart {
        // #region widgets/charts/chart-type
        return Chart::make($type)
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Orders', [210, 244, 301]));
        // #endregion widgets/charts/chart-type
    },
    'widgets/charts/5' => function (): Chart {
        // #region widgets/charts/5
        return Chart::line()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Orders', [210, 244, 301])->color(Color::Primary))
            ->dataset(Dataset::make('Returns', [9, 12, 11])->color(Color::Danger));
        // #endregion widgets/charts/5
    },
    'widgets/charts/area' => function (): Chart {
        // #region widgets/charts/area
        return Chart::area()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Orders', [210, 244, 301]));
        // #endregion widgets/charts/area
    },
    'widgets/charts/slices' => function (): Chart {
        // #region widgets/charts/slices
        return Chart::pie()
            ->labels(['Standard', 'Express', 'Pickup'])
            ->dataset(Dataset::make('Orders', [182, 74, 45]));
        // #endregion widgets/charts/slices
    },
    'widgets/charts/polar-area' => function (): Chart {
        // #region widgets/charts/polar-area
        return Chart::polarArea()
            ->labels(['Standard', 'Express', 'Pickup'])
            ->dataset(Dataset::make('Orders', [182, 74, 45]));
        // #endregion widgets/charts/polar-area
    },
    'widgets/charts/radar' => function (): Chart {
        // #region widgets/charts/radar
        return Chart::radar()
            ->labels(['Price', 'Quality', 'Delivery', 'Packaging', 'Support'])
            ->dataset(Dataset::make('This year', [4.1, 4.6, 3.8, 4.4, 4.7]))
            ->dataset(Dataset::make('Last year', [4.3, 4.2, 3.1, 4.0, 4.5]));
        // #endregion widgets/charts/radar
    },
    'widgets/charts/4' => function (): Chart {
        // #region widgets/charts/4
        // Each product: its price, and the units sold last month.
        return Chart::scatter()->dataset(Dataset::points('Products', [[49, 120], [199, 31]]));
        // #endregion widgets/charts/4
    },
    'widgets/charts/bubbles' => function (): Chart {
        // #region widgets/charts/bubbles
        // Each category: its average price, the units sold and the products in it.
        return Chart::bubble()
            ->dataset(Dataset::bubbles('Categories', [[49, 120, 6], [89, 74, 3], [199, 31, 9]]));
        // #endregion widgets/charts/bubbles
    },
    'widgets/charts/stacked' => function (): Chart {
        // #region widgets/charts/stacked
        return Chart::bar()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Standard', [141, 158, 182]))
            ->dataset(Dataset::make('Express', [69, 86, 119]))
            ->stacked();
        // #endregion widgets/charts/stacked
    },
    'widgets/charts/horizontal' => function (): Chart {
        // #region widgets/charts/horizontal
        return Chart::bar()
            ->labels(['Aria Wireless Headphones', 'Ceramic Travel Mug', 'Felt Desk Mat'])
            ->dataset(Dataset::make('Units', [120, 96, 71]))
            ->horizontal();
        // #endregion widgets/charts/horizontal
    },
    'widgets/charts/6' => function () use ($context): Chart {
        // #region widgets/charts/6
        $customers = $context->scope(Customer::query());
        $months = Trend::of($customers, (new Columns(Customer::class))->created_at)
            ->per(Interval::Month)
            ->last(12)
            ->count();

        return Chart::bar()->trend('New customers', $months);
        // #endregion widgets/charts/6
    },
    'widgets/charts/between' => function () use ($context): Chart {
        // #region widgets/charts/between
        $orders = $context->scope(Order::query());
        // The weeks of the winter sale, each from Sunday to Saturday.
        $weeks = Trend::of($orders, (new Columns(Order::class))->placed_at)
            ->per(Interval::Week)
            ->firstDayOfWeek(WeekDay::Sunday)
            ->between(CarbonImmutable::parse('2026-11-29'), CarbonImmutable::parse('2026-12-26'))
            ->count();

        return Chart::bar()->trend('Orders', $weeks);
        // #endregion widgets/charts/between
    },
    'widgets/charts/7' => function () use ($context): Chart {
        // #region widgets/charts/7
        $chart = Chart::bar()->stacked();
        $customer = new Columns(Customer::class);

        foreach (['Germany', 'France'] as $country) {
            $customers = $context->scope(Customer::query())->where('country', $country);
            $weeks = Trend::of($customers, $customer->created_at)->per(Interval::Week)->last(8)->count();
            $chart->trend($country, $weeks);
        }

        return $chart;
        // #endregion widgets/charts/7
    },
    'widgets/charts/options' => function () use ($context): Chart {
        // #region widgets/charts/options
        $order = new Columns(Order::class);
        $methods = Partition::by($context->scope(Order::query()), $order->shipping_method)->count();

        return Chart::pie()->partition('Orders', $methods);
        // #endregion widgets/charts/options
    },
    'widgets/charts/trend-links' => function () use ($context): Chart {
        // #region widgets/charts/trend-links
        $order = new Columns(Order::class);
        $days = Trend::of($context->scope(Order::query()), $order->placed_at)
            ->last(14)
            ->urlUsing(fn (string $days): ListUrl => ListUrl::to(OrderResource::class)->filter($order->placed_at, $days))
            ->count();

        return Chart::bar()->trend('Orders', $days);
        // #endregion widgets/charts/trend-links
    },
    'widgets/charts/partition-links' => function () use ($context): Chart {
        // #region widgets/charts/partition-links
        $product = new Columns(Product::class);
        $statuses = Partition::by($context->scope(Product::query()), $product->status)
            ->urlUsing(fn (string $status): ListUrl => ListUrl::to(ProductResource::class)->filter($product->status, $status))
            ->count();

        return Chart::pie()->partition('Products', $statuses);
        // #endregion widgets/charts/partition-links
    },
    'widgets/charts/dataset-links' => function (): Chart {
        // #region widgets/charts/dataset-links
        return Chart::bar()
            ->labels(['Pending', 'Lost'])
            ->dataset(Dataset::make('Orders', [12, 3])->urls([ListUrl::to(OrderResource::class)->tab('pending'), null]));
        // #endregion widgets/charts/dataset-links
    },
    'widgets/charts/booleans' => function () use ($context): Chart {
        // #region widgets/charts/booleans
        $order = new Columns(Order::class);
        $wrapped = Partition::by($context->scope(Order::query()), $order->gift_wrap)->count();

        return Chart::pie()->partition('Gift wrap', $wrapped);
        // #endregion widgets/charts/booleans
    },
    'widgets/charts/9' => function (): Chart {
        // #region widgets/charts/9
        return Chart::bar()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Revenue', [12500, 9800, 14300]))
            ->yAxis(new NumberFormat(compact: true, currency: 'USD'));
        // #endregion widgets/charts/9
    },
    'widgets/charts/locale' => function (): Chart {
        // #region widgets/charts/locale
        return Chart::bar()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Umsatz', [12500, 9800, 14300]))
            ->locale('de-DE');
        // #endregion widgets/charts/locale
    },
    'widgets/charts/curve' => function (): Chart {
        // #region widgets/charts/curve
        return Chart::line()
            ->labels(['Mon', 'Tue', 'Wed', 'Thu', 'Fri'])
            ->dataset(Dataset::make('Visitors', [320, 410, 380, 520, 470]))
            ->curve(Curve::Smooth);
        // #endregion widgets/charts/curve
    },
    'widgets/charts/10' => function (): Chart {
        // #region widgets/charts/10
        return Chart::line()
            ->labels(['Oct', 'Nov', 'Dec'])
            ->dataset(Dataset::make('Orders', [210, 244, 301]))
            ->maxHeight(140);
        // #endregion widgets/charts/10
    },
    'widgets/charts/collapsible' => function (): Chart {
        // #region widgets/charts/collapsible
        return Chart::bar()
            ->labels(['Mon', 'Tue', 'Wed'])
            ->dataset(Dataset::make('Orders', [12, 9, 15]))
            ->collapsible();
        // #endregion widgets/charts/collapsible
    },
    'widgets/charts/11' => function (): Chart {
        // #region widgets/charts/11
        return Chart::bar()->emptyState(
            EmptyState::make('Nothing sold yet')
                ->description('Units show here once an order holds the product.')
                ->icon(Icon::Package),
        );
        // #endregion widgets/charts/11
    },
];
