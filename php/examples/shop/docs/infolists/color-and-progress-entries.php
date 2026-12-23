<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ColorEntry;
use Halogen\Entries\Infolist;

$product = new Columns(Product::class);

return [
    'infolists/icon-entry/color-entry-1' => Infolist::make([
        // #region infolists/icon-entry/color-entry-1
        ColorEntry::make($product->colors),
        // #endregion infolists/icon-entry/color-entry-1
    ]),
    'infolists/color-and-progress-entries/copyable' => Infolist::make([
        // #region infolists/color-and-progress-entries/copyable
        ColorEntry::make($product->colors)->copyable()->wrap(),
        // #endregion infolists/color-and-progress-entries/copyable
    ]),
];
