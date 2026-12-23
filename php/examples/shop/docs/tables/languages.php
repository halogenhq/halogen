<?php

declare(strict_types=1);

use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$order = new Columns(Order::class);

return [
    'panels/languages/time-zones-4' => Table::make([
        // #region panels/languages/time-zones-4
        TextColumn::make($order->placed_at)->dateTime()->timezone('America/New_York'),
        // #endregion panels/languages/time-zones-4
    ]),
];
