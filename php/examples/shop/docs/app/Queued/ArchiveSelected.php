<?php

declare(strict_types=1);

namespace Docs\Queued;

// #region actions/queued-actions/1
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Action\BulkAction;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends BulkAction<Product> */
final class ArchiveSelected extends BulkAction
{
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

    public function handle(Product $product): void
    {
        $product->forceFill(['status' => ProductStatus::Archived])->save();
    }
}
// #endregion actions/queued-actions/1
