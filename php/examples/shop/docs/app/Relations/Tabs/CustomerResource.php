<?php

declare(strict_types=1);

namespace Docs\Relations\Tabs;

use Docs\Relations;

final class CustomerResource extends Relations\CustomerResource
{
    // #region resources/managing-relationships/several
    public function relationManagers(): array
    {
        return [CustomerOrders::class, CustomerItems::class];
    }
    // #endregion resources/managing-relationships/several

    // #region resources/managing-relationships/combine
    public function hasCombinedRelationManagers(): bool
    {
        return true;
    }
    // #endregion resources/managing-relationships/combine
}
