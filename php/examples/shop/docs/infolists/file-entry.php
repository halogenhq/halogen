<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\FileEntry;
use Halogen\Entries\Infolist;
use Halogen\Files\FileVisibility;

$product = new Columns(Product::class);

return [
    'infolists/file-entry/manual' => Infolist::make([
        // #region infolists/file-entry/manual
        FileEntry::make($product->manual)->disk('public'),
        // #endregion infolists/file-entry/manual
    ]),
    'infolists/file-entry/list' => Infolist::make([
        // #region infolists/file-entry/list
        FileEntry::make($product->images)->disk('public'),
        // #endregion infolists/file-entry/list
    ]),
    'infolists/file-entry/file-names' => Infolist::make([
        // #region infolists/file-entry/file-names
        FileEntry::make($product->manual)->disk('public')->fileNames($product->manual_name),
        // #endregion infolists/file-entry/file-names
    ]),
    'infolists/file-entry/visibility' => Infolist::make([
        // #region infolists/file-entry/visibility
        FileEntry::make($product->manual)->disk('s3')->visibility(FileVisibility::Public),
        // #endregion infolists/file-entry/visibility
    ]),
];
