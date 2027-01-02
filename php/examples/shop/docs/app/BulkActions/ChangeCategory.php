<?php

declare(strict_types=1);

namespace Docs\BulkActions;

// #region actions/bulk-actions/change-a-field
use App\Models\Product;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\Select;
use Halogen\Schema\Icon;

/** @extends BulkAction<Product, ChangeCategoryInput> */
final class ChangeCategory extends BulkAction
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::FolderInput)
            ->schema(ChangeCategoryInput::class, fn (Columns $input, Columns $product): array => [
                Select::relationship($product->category->name)->label('Category')->searchable()->required(),
            ])
            ->deselectRecordsAfterCompletion();
    }

    public function handle(Product $product, ChangeCategoryInput $input): void
    {
        $product->forceFill(['category_id' => $input->category_id])->save();
    }
}
// #endregion actions/bulk-actions/change-a-field
