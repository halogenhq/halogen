<?php

declare(strict_types=1);

namespace Docs\Relations\Sold;

use App\Enums\ProductStatus;
use Docs\Relations;
use Halogen\Action\AttachAction;
use Halogen\Eloquent\Columns;
use Illuminate\Database\Eloquent\Builder;

final class SupplierProducts extends Relations\SupplierProducts
{
    // #region resources/managing-relationships/query
    public function headerActions(Columns $product): array
    {
        return [
            AttachAction::make()->queryUsing(
                fn (Builder $products): Builder => $products->where('status', ProductStatus::Active),
            ),
        ];
    }
    // #endregion resources/managing-relationships/query
}
