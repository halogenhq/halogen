<?php

declare(strict_types=1);

namespace Docs\RecordPages;

// #region resources/record-pages/url
use App\Models\Product;

final class StockLinks
{
    public function to(Product $product): string
    {
        return StockPage::url($product);
    }
}
// #endregion resources/record-pages/url
