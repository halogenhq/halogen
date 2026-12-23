<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);

// #region resources/pages/4
$orders = Table::make([TextColumn::make($order->number)])
    ->emptyStateHeading('No orders yet')
    ->emptyStateDescription('Orders show here once a customer checks out.')
    ->emptyStateIcon(Icon::ShoppingCart);
// #endregion resources/pages/4

return [
    'resources/pages/4' => $orders,
];
