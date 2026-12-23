<?php

declare(strict_types=1);

namespace Docs\QueuedActions;

// #region actions/queued-actions/1
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends BulkAction<Product> */
final class ArchiveSelected extends BulkAction
{
    protected string $model = Product::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Archive')
            ->icon(Icon::Archive)
            ->requiresConfirmation()
            ->visibleUsing(fn (Product $product): bool => $product->status !== ProductStatus::Archived)
            ->queued();
    }

    public function handle(Model $record, Input $input): void
    {
        $record->forceFill(['status' => ProductStatus::Archived])->save();
    }
}
// #endregion actions/queued-actions/1
