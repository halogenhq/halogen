<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Category;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Infolists\IconEntry\OrderResource;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\Infolist;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\IconSize;

$category = new Columns(Category::class);
$customer = new Columns(Customer::class);
$order = new Columns(Order::class);
$product = new Columns(Product::class);

return [
    'infolists/icon-entry/8' => (new OrderResource)->infolist($order),
    'infolists/icon-entry/4' => Infolist::make([
        // #region infolists/icon-entry/4
        IconEntry::boolean($product->featured),
        // #endregion infolists/icon-entry/4
    ]),
    'infolists/icon-entry/1' => Infolist::make([
        // #region infolists/icon-entry/1
        IconEntry::boolean($product->featured)
            ->labels([true => 'On the home page', false => 'Not featured']),
        // #endregion infolists/icon-entry/1
    ]),
    'infolists/icon-entry/5' => Infolist::make([
        // #region infolists/icon-entry/5
        IconEntry::boolean($product->featured)
            ->trueIcon(Icon::Star)
            ->falseIcon(Icon::Minus),
        // #endregion infolists/icon-entry/5
    ]),
    'infolists/icon-entry/6' => Infolist::make([
        // #region infolists/icon-entry/6
        IconEntry::boolean($product->featured)->trueColor(Color::Info),
        // #endregion infolists/icon-entry/6
    ]),
    'infolists/icon-entry/7' => Infolist::make([
        // #region infolists/icon-entry/7
        IconEntry::boolean($product->featured)->falseColor(Color::Danger),
        // #endregion infolists/icon-entry/7
    ]),
    'infolists/icon-entry/stored' => Infolist::make([
        // #region infolists/icon-entry/stored
        IconEntry::make($category->icon),
        // #endregion infolists/icon-entry/stored
    ]),
    'infolists/icon-entry/9' => Infolist::make([
        // #region infolists/icon-entry/9
        IconEntry::boolean($product->featured)->iconOnly(),
        // #endregion infolists/icon-entry/9
    ]),
    'infolists/icon-entry/10' => Infolist::make([
        // #region infolists/icon-entry/10
        IconEntry::boolean($product->featured)->size(IconSize::Md),
        // #endregion infolists/icon-entry/10
    ]),
    'infolists/icon-entry/of-record' => Infolist::make([
        // #region infolists/icon-entry/of-record
        // An open order with a note shows a red speech bubble.
        IconEntry::enum($order->status)
            ->icons(OrderStatus::icons())
            ->iconUsing(fn (Order $order): ?Icon => $order->status->isOpen() && $order->notes !== null ? Icon::MessageSquare : null)
            ->colorUsing(fn (Order $order): ?Color => $order->status->isOpen() && $order->notes !== null ? Color::Danger : null),
        // #endregion infolists/icon-entry/of-record
    ]),
    'infolists/icon-entry/11' => Infolist::make([
        // #region infolists/icon-entry/11
        IconEntry::enum($customer->contact_channels)
            ->wrap(),
        // #endregion infolists/icon-entry/11
    ]),
];
