<?php

declare(strict_types=1);

namespace Docs\Relations\Sales;

use App\Admin\RelationManagers\CustomerOrders;
use Docs\Relations;
use Docs\Relations\CustomerItems;
use Halogen\RelationGroup;
use Halogen\Schema\Icon;

final class CustomerResource extends Relations\CustomerResource
{
    // #region resources/managing-relationships/group
    public function relationManagers(): array
    {
        return [
            RelationGroup::make('Sales', [CustomerOrders::class, CustomerItems::class])->icon(Icon::ShoppingCart),
        ];
    }
    // #endregion resources/managing-relationships/group
}
