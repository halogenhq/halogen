<?php

declare(strict_types=1);

namespace Docs\Actions\Denied;

use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Product> */
final class Restock extends Action
{
    protected string $model = Product::class;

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
            ->tooltip('An archived product takes no stock.');
    }
    // #endregion actions/modals/confirmation-5

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->increment('stock', 10);

        return ActionResult::success("{$record->name} now has {$record->stock} units.");
    }
}
