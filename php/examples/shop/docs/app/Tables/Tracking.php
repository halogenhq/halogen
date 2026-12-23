<?php

declare(strict_types=1);

namespace Docs\Tables;

// #region tables/relationship-columns/10
use App\Models\Order;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Http;

final class Tracking
{
    /**
     * @param  Collection<int, Order>  $orders
     * @return array<int, string|null>
     */
    public static function deliveries(Collection $orders): array
    {
        /** @var array<string, string> $answers */
        $answers = Http::post('https://api.carrier.example/tracking', ['numbers' => $orders->pluck('number')])->throw()->json();

        return $orders->mapWithKeys(fn (Order $order): array => [$order->id => $answers[$order->number] ?? null])->all();
    }
}
// #endregion tables/relationship-columns/10
