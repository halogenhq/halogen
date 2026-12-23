<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/5
use App\Models\Product;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;

/** @extends Action<Product, Selection> */
final class CopyCategoryToSelected extends Action
{
    protected string $model = Product::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Copy category to selected')
            ->icon(Icon::FolderInput)
            ->requiresConfirmation()
            ->accessSelectedRecords(Selection::class, fn (Columns $input) => $input->products);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $copied = Product::query()
            ->whereIn('slug', $input->products)
            ->whereKeyNot($record->id)
            ->get()
            ->filter(fn (Product $product): bool => Gate::allows('update', $product))
            ->each(fn (Product $product) => $product->forceFill(['category_id' => $record->category_id])->save());

        return ActionResult::success("Products recategorized: {$copied->count()}.");
    }
}
// #endregion actions/bulk-actions/5
