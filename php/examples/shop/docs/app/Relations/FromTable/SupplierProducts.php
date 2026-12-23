<?php

declare(strict_types=1);

namespace Docs\Relations\FromTable;

use Docs\Relations;
use Halogen\Action\AttachAction;
use Halogen\Eloquent\Columns;
use Halogen\Schema\Width;

final class SupplierProducts extends Relations\SupplierProducts
{
    // #region resources/relation-managers/6
    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()->pickFromTable()->modalWidth(Width::FourXl)];
    }
    // #endregion resources/relation-managers/6
}
