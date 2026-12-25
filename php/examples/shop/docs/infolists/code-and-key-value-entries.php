<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Infolists\CodeAndKeyValueEntries\ProductResource;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\Infolist;
use Halogen\Entries\KeyValueEntry;
use Halogen\Schema\Language;

$product = new Columns(Product::class);

return [
    'infolists/icon-entry/code-entry-1' => (new ProductResource)->infolist($product),
    'infolists/code-and-key-value-entries/copyable' => Infolist::make([
        // #region infolists/code-and-key-value-entries/copyable
        CodeEntry::make($product->structured_data)
            ->language(Language::Json)
            ->copyable(),
        // #endregion infolists/code-and-key-value-entries/copyable
    ]),
    'infolists/icon-entry/key-value-entry-1' => Infolist::make([
        // #region infolists/icon-entry/key-value-entry-1
        KeyValueEntry::make($product->specifications),
        // #endregion infolists/icon-entry/key-value-entry-1
    ]),
    'infolists/icon-entry/key-value-entry-4' => Infolist::make([
        // #region infolists/icon-entry/key-value-entry-4
        KeyValueEntry::make($product->specifications)
            ->keyLabel('Specification')
            ->valueLabel('Detail'),
        // #endregion infolists/icon-entry/key-value-entry-4
    ]),
];
