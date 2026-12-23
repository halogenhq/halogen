<?php

declare(strict_types=1);

namespace Docs\Events;

// #region reference/events/1
use App\Models\Product;
use Halogen\Events\RecordUpdated;

final class UnfeatureSoldOutProduct
{
    public function handle(RecordUpdated $event): void
    {
        $product = $event->record;
        if ($product instanceof Product && isset($event->changes['stock']) && $product->stock === 0 && $product->featured) {
            $product->forceFill(['featured' => false])->save();
        }
    }
}
// #endregion reference/events/1
