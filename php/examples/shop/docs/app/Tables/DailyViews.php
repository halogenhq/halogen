<?php

declare(strict_types=1);

namespace Docs\Tables;

// #region infolists/sparkline-entry/loaded
// #region tables/sparkline-column/loaded
use App\Models\Product;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Http;

final class DailyViews
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<int>>
     */
    public static function of(Collection $products): array
    {
        /** @var array<int, list<int>> */
        return Http::post('https://api.analytics.example/daily-views', ['products' => $products->modelKeys()])->throw()->json();
    }
}
// #endregion tables/sparkline-column/loaded
// #endregion infolists/sparkline-entry/loaded
