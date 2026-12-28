<?php

declare(strict_types=1);

use App\Enums\ContactChannel;
use App\Enums\OrderStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Tables\IconColumn\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\IconSize;
use Halogen\Table\IconColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);
$product = new Columns(Product::class);
$category = new Columns(Category::class);
$customer = new Columns(Customer::class);

return [
    'tables/icon-column/3' => (new OrderResource)->table($order),
    'tables/icon-column/6' => Table::make([
        // #region tables/icon-column/6
        IconColumn::boolean($product->featured),
        // #endregion tables/icon-column/6
    ]),
    'tables/icon-column/7' => Table::make([
        // #region tables/icon-column/7
        IconColumn::boolean($product->featured)->trueIcon(Icon::Star),
        // #endregion tables/icon-column/7
    ]),
    'tables/icon-column/8' => Table::make([
        // #region tables/icon-column/8
        IconColumn::boolean($product->featured)->falseIcon(Icon::Minus),
        // #endregion tables/icon-column/8
    ]),
    'tables/icon-column/9' => Table::make([
        // #region tables/icon-column/9
        IconColumn::boolean($product->featured)->trueColor(Color::Warning),
        // #endregion tables/icon-column/9
    ]),
    'tables/icon-column/10' => Table::make([
        // #region tables/icon-column/10
        IconColumn::boolean($product->featured)->falseColor(Color::Danger),
        // #endregion tables/icon-column/10
    ]),
    'tables/icon-column/labels' => Table::make([
        // #region tables/icon-column/labels
        IconColumn::boolean($product->featured)->labels([true => 'Featured', false => 'Standard']),
        // #endregion tables/icon-column/labels
    ]),
    'tables/icon-column/icon-only' => Table::make([
        // #region tables/icon-column/icon-only
        IconColumn::boolean($product->featured)
            ->labels([true => 'Featured', false => 'Standard'])
            ->iconOnly(),
        // #endregion tables/icon-column/icon-only
    ]),
    'tables/icon-column/1' => Table::make([
        // #region tables/icon-column/1
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->colors([
                'pending' => Color::Warning,
                'processing' => Color::Info,
                'shipped' => Color::Primary,
                'delivered' => Color::Success,
                'cancelled' => Color::Danger,
            ]),
        // #endregion tables/icon-column/1
    ]),
    'tables/icon-column/4' => Table::make([
        // #region tables/icon-column/4
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->colors(['pending' => Color::Warning]),
        // #endregion tables/icon-column/4
    ]),
    'tables/icon-column/14' => Table::make([
        // #region tables/icon-column/14
        IconColumn::make($order->status)->icons(OrderStatus::icons())->sortable(),
        // #endregion tables/icon-column/14
    ]),
    'tables/icon-column/stored' => Table::make([
        // #region tables/icon-column/stored
        IconColumn::make($category->icon),
        TextColumn::make($category->name),
        // #endregion tables/icon-column/stored
    ]),
    'tables/icon-column/17' => Table::make([
        TextColumn::make($customer->name),
        // #region tables/icon-column/17
        IconColumn::exists($customer->orders)->label('Has ordered'),
        // #endregion tables/icon-column/17
    ]),
    'tables/icon-column/11' => Table::make([
        // #region tables/icon-column/11
        // An order that waits on a note from the customer shows a speech bubble.
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->iconUsing(fn (Order $order): ?Icon => $order->status->isOpen() && $order->notes !== null ? Icon::MessageSquare : null),
        // #endregion tables/icon-column/11
    ]),
    'tables/icon-column/12' => Table::make([
        // #region tables/icon-column/12
        // An open order placed more than two days ago turns red.
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->colors([
                'pending' => Color::Warning,
                'processing' => Color::Info,
                'shipped' => Color::Primary,
                'delivered' => Color::Success,
                'cancelled' => Color::Danger,
            ])
            ->colorUsing(fn (Order $order): ?Color => $order->status->isOpen() && $order->placed_at < now()->subDays(2) ? Color::Danger : null),
        // #endregion tables/icon-column/12
    ]),
    'tables/icon-column/13' => Table::make([
        // #region tables/icon-column/13
        IconColumn::make($order->status)
            ->icons(OrderStatus::icons())
            ->tooltipUsing(fn (Order $order): string => $order->status->name),
        // #endregion tables/icon-column/13
    ]),
    'tables/icon-column/15' => Table::make([
        // #region tables/icon-column/15
        IconColumn::make($customer->contact_channels)
            ->label('Reach by')
            ->icons(ContactChannel::icons())
            ->size(IconSize::Sm),
        // #endregion tables/icon-column/15
    ]),
    'tables/icon-column/16' => Table::make([
        // #region tables/icon-column/16
        TextColumn::make($customer->name),
        IconColumn::make($customer->contact_channels)
            ->label('Via')
            ->icons(ContactChannel::icons())
            ->size(IconSize::TwoXl)
            ->width('1%')
            ->wrap(),
        // #endregion tables/icon-column/16
    ]),
    'tables/icon-column/5' => Table::make([
        // #region tables/icon-column/5
        IconColumn::make($order->status)->icons(OrderStatus::icons())->size(IconSize::Sm),
        // #endregion tables/icon-column/5
    ]),
];
