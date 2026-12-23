<?php

declare(strict_types=1);

namespace Docs\Relations\Searched;

use Docs\Relations;
use Halogen\Action\AttachAction;
use Halogen\Eloquent\Columns;

final class SupplierProducts extends Relations\SupplierProducts
{
    // #region resources/managing-relationships/search-columns
    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()->preload()->searchColumns($product->sku, $product->name)];
    }
    // #endregion resources/managing-relationships/search-columns
}
