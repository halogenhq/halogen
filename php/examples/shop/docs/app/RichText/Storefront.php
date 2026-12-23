<?php

declare(strict_types=1);

namespace Docs\RichText;

use App\Models\Product;
use Halogen\Files\FileVisibility;
use Halogen\RichContent\RichContentExtension;
use Halogen\RichContent\RichContentRenderer;
use Halogen\RichContent\TextColor;
use Illuminate\Contracts\Support\Htmlable;

final class Storefront
{
    // #region forms/rich-editor/render-options
    /** The description's HTML, for the product's page on the store. */
    public function description(Product $product): Htmlable
    {
        return RichContentRenderer::make()
            ->customBlocks(ProductCard::class)
            ->textColors(TextColor::make('brand', '#3654d5', '#9aaef5'))
            ->linkProtocols('sms')
            ->extensions(RichContentExtension::make('callouts')->element('aside', 'data-tone')->node('callout', 'tone'))
            ->fileAttachmentsDisk('s3')
            ->fileAttachmentsVisibility(FileVisibility::Public)
            ->toHtml($product->description);
    }
    // #endregion forms/rich-editor/render-options
}
