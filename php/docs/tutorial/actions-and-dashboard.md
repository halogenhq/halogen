# Actions and the Dashboard

Add a button that ships orders and a dashboard with the sales.

## Introduction

In the [last chapter](customers-and-orders.md) you gave each order a page. To ship one, Sam still has to open the form, choose a status and fill in the date. In this chapter you give him a button that does it in one click, and you build a dashboard with Olivia's sales.

## Shipping one order

An [action](../actions/index.md) is a button that runs your code. This one ships an order from its row in the list.

### Deciding who may ship

Anyone on the team may ship an order, as long as it is still open. Add this rule to `OrderPolicy`, and import `Illuminate\Auth\Access\Response` there:

```php title="app/Policies/OrderPolicy.php"
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function ship(User $user, Order $order): Response
{
    return $order->status->isOpen()
        ? Response::allow()
        : Response::deny('Only a pending or processing order ships.');
}
```

Halogen asks the rule when it draws the list, and again when someone clicks. If Olivia has just shipped the same order, Sam's click is refused, even though his list still says **Pending**.

### Writing the action

The action sets the status and the shipping date together, and then shows a message:

```sh
php artisan make:halogen-action MarkAsShipped --model=Order
```

```php title="app/Admin/Actions/MarkAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class MarkAsShipped extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Truck)->optimistic(
            fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped),
        );
    }

    public function handle(Order $order): ActionResult
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return ActionResult::success("Order #{$order->number} shipped.");
    }
}
```

The `optimistic` method changes the status on the screen at once, before the server answers. If the action is refused, the row goes back to what it was. You may read more in [Results and Undo](../actions/results-and-undo.md).

### Adding it to the list

Import the action from `App\Admin\Actions` in your order resource, and replace the `recordActions` call there. The action goes beside the menu, so it takes one click:

```php title="app/Admin/OrderResource.php" preview="An orders list where each row has a truck button that ships it, beside its menu."
use App\Admin\Actions\MarkAsShipped;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;

->recordActions([
    MarkAsShipped::class,
    ActionGroup::make([ViewAction::make(), EditAction::make(), DeleteAction::make()]),
])
```

Open **Orders** and ship a pending one. The message names the order, and you find it under **Shipped** with its shipping date filled in. Orders that have left the warehouse don't have the button.

## Shipping several orders

On a busy morning Sam wants to select twenty orders and ship them together. A [bulk action](../actions/bulk-actions.md) works on a selection. It checks the same rule for each order, ships those that pass and skips the rest:

```sh
php artisan make:halogen-action MarkSelectedAsShipped --model=Order --bulk
```

```php title="app/Admin/Actions/MarkSelectedAsShipped.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends BulkAction<Order> */
final class MarkSelectedAsShipped extends BulkAction
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Mark as shipped')
            ->icon(Icon::Truck)
            ->deselectRecordsAfterCompletion()
            ->optimistic(fn (Columns $order): RowPatch => RowPatch::make()->set($order->status, OrderStatus::Shipped));
    }

    public function handle(Order $order): void
    {
        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();
    }
}
```

Import it in your order resource too, with `DeleteBulkAction` from `Halogen\Action`. Then add this call to the table:

```php title="app/Admin/OrderResource.php" preview="An orders list with one row selected, and a toolbar offering Mark as shipped and Delete."
use App\Admin\Actions\MarkSelectedAsShipped;
use Halogen\Action\DeleteBulkAction;

->toolbarActions([MarkSelectedAsShipped::class, DeleteBulkAction::make()])
```

Go to **All** and select one pending order and one that is already delivered. Choose **Mark as shipped**. The message says that one order was shipped and one was skipped, and the delivered order hasn't changed.

The `deselectRecordsAfterCompletion` method clears the selection when the action is done.

## The dashboard

Olivia wants to see how the store is doing without opening each order. At the end of this section, her home page looks like this:

![Shop's dashboard, with four figures, the revenue of each week and the orders by status.](../../art/dashboard-light.webp)

Each block on the dashboard is a [widget](../widgets/index.md). You will write three.

### Showing the key figures

The first one is a row of [stats](../widgets/stats.md): revenue, orders, new customers and the average order. Each compares the last 30 days with the 30 days before them:

```sh
php artisan make:halogen-widget ShopOverview --stats
```

```php title="app/Admin/Widgets/ShopOverview.php"
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\Interval;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;
use Halogen\Widgets\Trend;

class ShopOverview extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $order = new Columns(Order::class);
        $customer = new Columns(Customer::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $customers = $context->scope(Customer::query());
        $sales = Trend::of($paid, $order->placed_at)->per(Interval::Day)->last(30);
        $signups = Trend::of($customers, $customer->created_at)->per(Interval::Day)->last(30);

        return StatsOverview::make([
            Stat::sum('Revenue', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::DollarSign)
                ->chartColor(Color::Success)
                ->chart($sales->sum($order->total)),
            Stat::count('New orders', $paid)
                ->comparePrevious($order->placed_at, 30)
                ->icon(Icon::ShoppingCart)
                ->chartColor(Color::Primary)
                ->chart($sales->count()),
            Stat::count('New customers', $customers)
                ->comparePrevious($customer->created_at, 30)
                ->icon(Icon::UserPlus)
                ->chartColor(Color::Info)
                ->chart($signups->count()),
            Stat::avg('Average order', $paid, $order->total)
                ->comparePrevious($order->placed_at, 30)
                ->money('USD')
                ->icon(Icon::Receipt)
                ->chartColor(Color::Warning)
                ->chart($sales->avg($order->total)),
        ]);
    }
}
```

A cancelled order brings in no money, so the widget leaves those out. New customers count from the day they signed up, even if they haven't ordered yet. Every query starts from what the signed-in user may see.

Then put the widget on the dashboard:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
        ];
    }
}
```

By default, a widget loads after the page. The `eager` method sends these figures with the page, because they are the first thing Olivia looks at.

### Drawing the revenue

The second widget is a [chart](../widgets/charts.md) of the revenue in dollars, over 16 weeks. It counts each order in the week it was placed, and leaves out the cancelled ones:

```sh
php artisan make:halogen-widget RevenuePerWeek --chart
```

```php title="app/Admin/Widgets/RevenuePerWeek.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Curve;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Trend;

final class RevenuePerWeek extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Revenue per week';
    }

    public function description(Context $context): string
    {
        return 'The last 16 weeks, cancelled orders excluded.';
    }

    public function content(Context $context): Chart
    {
        $order = new Columns(Order::class);
        $paid = $context->scope(Order::query())->whereNot('status', OrderStatus::Cancelled);
        $weeks = Trend::of($paid, $order->placed_at)->per(Interval::Week)->last(16)->sum($order->total);

        return Chart::area()
            ->trend('Revenue', $weeks)
            ->curve(Curve::Smooth)
            ->yAxis(new NumberFormat(currency: 'USD', decimalPlaces: 0));
    }
}
```

Add it after the stats:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::class,
        ];
    }
}
```

A chart loads its data when it scrolls into view, so it doesn't slow down the rest of the page.

### Counting the orders by status

The last widget shows how many orders of the last 30 days are in each status. This one counts the cancelled orders too, and a status without any orders shows a zero:

```sh
php artisan make:halogen-widget OrdersByStatus --chart
```

```php title="app/Admin/Widgets/OrdersByStatus.php"
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Chart;
use Halogen\Widgets\ChartWidget;
use Halogen\Widgets\Context;
use Halogen\Widgets\Partition;

final class OrdersByStatus extends ChartWidget
{
    public function heading(Context $context): string
    {
        return 'Orders by status';
    }

    public function description(Context $context): string
    {
        return 'Placed in the last 30 days.';
    }

    public function content(Context $context): Chart
    {
        $orders = $context->scope(Order::query())->where('placed_at', '>=', now()->subDays(30));
        $statuses = Partition::by($orders, (new Columns(Order::class))->status)->count();

        return Chart::doughnut()->partition('Orders', $statuses);
    }
}
```

This is the finished dashboard:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

// The panel's home.
#[Slug('')]
class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [
            ShopOverview::make()->eager(),
            RevenuePerWeek::class,
            OrdersByStatus::class,
        ];
    }
}
```

Open `/admin`. Ship a pending order that was placed in the last 30 days and come back: **Pending** has one order less, and **Shipped** has one more. The revenue is the same, because a pending order already counted.

## Next steps

Shop does everything that Olivia and Sam asked for. In the last chapter, you [test it and ship it](testing-and-shipping.md).
