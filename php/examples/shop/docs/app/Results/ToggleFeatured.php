<?php

declare(strict_types=1);

namespace Docs\Results;

// #region actions/results/optimistic-3
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;

/** @extends Action<Product> */
final class ToggleFeatured extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::Star)->optimisticUsing(
            fn (Product $product, Columns $columns): RowPatch => RowPatch::make()->set($columns->featured, ! $product->featured),
        );
    }

    public function handle(Product $product): ActionResult
    {
        $product->forceFill(['featured' => ! $product->featured])->save();

        return ActionResult::none();
    }
}
// #endregion actions/results/optimistic-3
