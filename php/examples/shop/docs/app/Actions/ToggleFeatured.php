<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\Definition;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;

/** @extends Action<Product> */
final class ToggleFeatured extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    // #region actions/index/per-record
    public function definition(Definition $action): Definition
    {
        return $action
            ->labelUsing(fn (Product $product): string => $product->featured ? 'Unfeature' : 'Feature')
            ->iconUsing(fn (Product $product): Icon => $product->featured ? Icon::StarOff : Icon::Star)
            ->colorUsing(fn (Product $product): Color => $product->featured ? Color::Gray : Color::Warning)
            ->countBadgeUsing(fn (Product $product): ?NavigationBadge => $product->stock > 0 ? null : new NavigationBadge('Sold out'));
    }
    // #endregion actions/index/per-record

    public function handle(Product $product): null
    {
        $product->forceFill(['featured' => ! $product->featured])->save();

        return null;
    }
}
