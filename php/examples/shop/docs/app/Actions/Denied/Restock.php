<?php

declare(strict_types=1);

namespace Docs\Actions\Denied;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<Product> */
final class Restock extends Action
{
    // #region actions/modals/confirmation-5
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Receive ten units')
            ->icon(Icon::PackagePlus)
            ->authorizationTooltip()
            ->disabledUsing(fn (Product $product): bool => $product->status === ProductStatus::Archived)
            ->tooltipUsing(fn (Product $product): ?string => $product->status === ProductStatus::Archived ? 'An archived product takes no stock.' : null);
    }
    // #endregion actions/modals/confirmation-5

    public function handle(Product $product): ActionResult
    {
        $product->increment('stock', 10);

        return ActionResult::success("{$product->name} now has {$product->stock} units.");
    }
}
