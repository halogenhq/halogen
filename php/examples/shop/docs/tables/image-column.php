<?php

declare(strict_types=1);

use App\Models\Product;
use Docs\Tables\ImageColumn\ProductResource;
use Docs\Tables\StudioPhotos;
use Halogen\Eloquent\Columns;
use Halogen\Files\FileVisibility;
use Halogen\Schema\Icon;
use Halogen\Table\ImageColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$product = new Columns(Product::class);
$noPhoto = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='48' height='40'><rect width='48' height='40' fill='silver'/><path d='M4 32 18 14 26 24 32 18 44 32Z' fill='gray'/></svg>";

return [
    'tables/icon-column/image-column-3' => (new ProductResource)->table($product),
    'tables/icon-column/image-column-4' => Table::make([
        // #region tables/icon-column/image-column-4
        ImageColumn::make($product->images)->decorative()->disk('public')->limit(1),
        // #endregion tables/icon-column/image-column-4
    ]),
    'tables/icon-column/image-column-6' => Table::make([
        // #region tables/icon-column/image-column-6
        ImageColumn::make($product->images)
            ->alt('Product photo')
            ->disk('s3')
            ->visibility(FileVisibility::Public),
        // #endregion tables/icon-column/image-column-6
    ]),
    'tables/icon-column/image-column-7' => Table::make([
        // #region tables/icon-column/image-column-7
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->defaultUrl($noPhoto),
        // #endregion tables/icon-column/image-column-7
    ]),
    'tables/image-column/dimensions' => Table::make([
        // #region tables/image-column/dimensions
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->imageHeight(48)->imageWidth(72),
        // #endregion tables/image-column/dimensions
    ]),
    'tables/icon-column/image-column-8' => Table::make([
        // #region tables/icon-column/image-column-8
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->imageSize(32)->limit(1),
        // #endregion tables/icon-column/image-column-8
    ]),
    'tables/icon-column/image-column-1' => Table::make([
        // #region tables/icon-column/image-column-1
        ImageColumn::make($product->images)
            ->label('Photos')
            ->alt('Product photo')
            ->disk('public')
            ->square()
            ->stacked()
            ->limit(2),
        // #endregion tables/icon-column/image-column-1
    ]),
    'tables/icon-column/image-column-9' => Table::make([
        // #region tables/icon-column/image-column-9
        ImageColumn::make($product->images)
            ->alt('Product photo')
            ->disk('public')
            ->circular()
            ->stacked()
            ->overlap(12)
            ->ring(3),
        // #endregion tables/icon-column/image-column-9
    ]),
    'tables/image-column/openable' => Table::make([
        // #region tables/image-column/openable
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->openable(),
        // #endregion tables/image-column/openable
    ]),
    'tables/image-column/url' => Table::make([
        // #region tables/image-column/url
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')
            ->urlUsing(fn (Product $product): string => "https://shop.example/products/{$product->slug}")
            ->openUrlInNewTab(),
        // #endregion tables/image-column/url
    ]),
    'tables/image-column/wrap' => Table::make([
        TextColumn::make($product->name),
        // #region tables/image-column/wrap
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->square()->width('8rem')->wrap(),
        // #endregion tables/image-column/wrap
    ]),
    'tables/image-column/related' => Table::make([
        // #region tables/image-column/related
        TextColumn::make($product->name),
        ImageColumn::loaded('studio_photos', StudioPhotos::of(...))->square()->limit(3),
        // #endregion tables/image-column/related
    ]),
    'tables/image-column/card' => Table::make([
        // #region tables/image-column/card
        ImageColumn::make($product->images)->alt('Product photo')->disk('public')->cardImage(),
        TextColumn::make($product->name)->cardTitle(),
        // #endregion tables/image-column/card
    ]),
];
