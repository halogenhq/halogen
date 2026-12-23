<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Order;
use Illuminate\Support\Str;

/** Stands for a client of the carrier's system. */
final class CarrierKeys
{
    /** @return array{string, string} The key that the order had and the one that it has. */
    public static function rotate(Order $order): array
    {
        return ["{$order->number}-".Str::random(20), "{$order->number}-".Str::random(20)];
    }
}
