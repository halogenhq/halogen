<?php

declare(strict_types=1);

namespace Docs\Languages;

use App\Models\Order;
use App\Models\Product;
use Halogen\I18n\Timezone;

final class Texts
{
    /** @return list<string> */
    public static function labels(Product $product, int $units): array
    {
        // #region panels/languages/label-with
        return [
            __('SKU :code', ['code' => $product->sku]),
            trans_choice(':count unit left|:count units left', $units),
        ];
        // #endregion panels/languages/label-with
    }

    // #region panels/languages/time-zones-5
    public static function placedOn(Order $order): string
    {
        return $order->placed_at->setTimezone(Timezone::current())->format('l j F');
    }
    // #endregion panels/languages/time-zones-5

    // #region panels/languages/10
    public static function lowStock(int $units): string
    {
        return trans_choice(':count unit left|:count units left', $units);
    }

    public static function sku(Product $product): string
    {
        return __('SKU :code', ['code' => $product->sku]);
    }
    // #endregion panels/languages/10
}
