<?php

declare(strict_types=1);

namespace Docs\Results;

// #region actions/results/optimistic-3
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\RowPatch;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product> */
final class ToggleFeatured extends Action
{
    protected string $model = Product::class;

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

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['featured' => ! $record->featured])->save();

        return ActionResult::none();
    }
}
// #endregion actions/results/optimistic-3
