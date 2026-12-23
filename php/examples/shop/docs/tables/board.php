<?php

declare(strict_types=1);

use App\Enums\OrderStatus;
use App\Models\Order;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Columns;
use Halogen\Table\Board;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Auth\Access\Response;

$order = new Columns(Order::class);
$product = new Columns(Product::class);

// #region tables/board/columns
$openOrders = Table::make([
    TextColumn::make($order->number),
])->board(Board::enum($order->status)->only(OrderStatus::Pending, OrderStatus::Processing, OrderStatus::Shipped));
// #endregion tables/board/columns

// #region tables/board/relationship
$byCategory = Table::make([
    TextColumn::make($product->name),
])->board(Board::relationship($product->category->name));
// #endregion tables/board/relationship

// #region tables/board/colors
$colored = Table::make([
    TextColumn::make($order->number),
])->board(Board::enum($order->status)->colors(OrderStatus::colors()));
// #endregion tables/board/colors

// #region tables/board/icons
$withIcons = Table::make([
    TextColumn::make($order->number),
])->board(Board::enum($order->status)->icons(OrderStatus::icons()));
// #endregion tables/board/icons

// #region tables/board/can-move
$guarded = Table::make([
    TextColumn::make($order->number),
])->board(Board::enum($order->status)->canMoveUsing(
    fn (Order $order, OrderStatus $to, User $user): Response => $order->status === OrderStatus::Delivered && ! $user->isAdmin()
        ? Response::deny('Only an admin reopens a delivered order.')
        : Response::allow(),
));
// #endregion tables/board/can-move

return [
    'tables/board/columns' => $openOrders,
    'tables/board/relationship' => $byCategory,
    'tables/board/colors' => $colored,
    'tables/board/icons' => $withIcons,
    'tables/board/can-move' => $guarded,
];
