<?php

declare(strict_types=1);

use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Entries\ImageEntry;
use Halogen\Entries\Infolist;
use Halogen\Files\FileVisibility;

$product = new Columns(Product::class);
$noPhoto = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='168' height='128'><rect width='168' height='128' fill='silver'/><path d='M14 104 62 46 92 78 112 58 154 104Z' fill='gray'/></svg>";

return [
    'infolists/icon-entry/image-entry-5' => Infolist::make([
        // #region infolists/icon-entry/image-entry-5
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public'),
        // #endregion infolists/icon-entry/image-entry-5
    ]),
    'infolists/icon-entry/image-entry-4' => Infolist::make([
        // #region infolists/icon-entry/image-entry-4
        ImageEntry::make($product->images)->decorative()->disk('public')->limit(1),
        // #endregion infolists/icon-entry/image-entry-4
    ]),
    'infolists/image-entry/visibility' => Infolist::make([
        // #region infolists/image-entry/visibility
        ImageEntry::make($product->images)
            ->alt('Photo of the product')
            ->disk('s3')
            ->visibility(FileVisibility::Public),
        // #endregion infolists/image-entry/visibility
    ]),
    'infolists/icon-entry/image-entry-6' => Infolist::make([
        // #region infolists/icon-entry/image-entry-6
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->checkFileExistence(),
        // #endregion infolists/icon-entry/image-entry-6
    ]),
    'infolists/icon-entry/image-entry-7' => Infolist::make([
        // #region infolists/icon-entry/image-entry-7
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->defaultUrl($noPhoto),
        // #endregion infolists/icon-entry/image-entry-7
    ]),
    'infolists/image-entry/size' => Infolist::make([
        // #region infolists/image-entry/size
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->size(64),
        // #endregion infolists/image-entry/size
    ]),
    'infolists/image-entry/width' => Infolist::make([
        // #region infolists/image-entry/width
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->size(64)->imageWidth(128),
        // #endregion infolists/image-entry/width
    ]),
    'infolists/image-entry/square' => Infolist::make([
        // #region infolists/image-entry/square
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->size(96)->square(),
        // #endregion infolists/image-entry/square
    ]),
    'infolists/image-entry/circular' => Infolist::make([
        // #region infolists/image-entry/circular
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->size(96)->circular(),
        // #endregion infolists/image-entry/circular
    ]),
    'infolists/icon-entry/image-entry-1' => Infolist::make([
        // #region infolists/icon-entry/image-entry-1
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->size(96)->stacked()->limit(2),
        // #endregion infolists/icon-entry/image-entry-1
    ]),
    'infolists/icon-entry/image-entry-8' => Infolist::make([
        // #region infolists/icon-entry/image-entry-8
        ImageEntry::make($product->images)
            ->alt('Photo of the product')
            ->disk('public')
            ->circular()
            ->stacked()
            ->ring(3)
            ->overlap(12),
        // #endregion infolists/icon-entry/image-entry-8
    ]),
    'infolists/image-entry/wrap' => Infolist::make([
        // #region infolists/image-entry/wrap
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->wrap(),
        // #endregion infolists/image-entry/wrap
    ]),
    'infolists/image-entry/openable' => Infolist::make([
        // #region infolists/image-entry/openable
        ImageEntry::make($product->images)->alt('Photo of the product')->disk('public')->openable(),
        // #endregion infolists/image-entry/openable
    ]),
];
