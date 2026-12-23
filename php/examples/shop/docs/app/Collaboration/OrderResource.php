<?php

declare(strict_types=1);

namespace Docs\Collaboration;

use App\Admin\OrderResource as ShopOrders;

final class OrderResource extends ShopOrders
{
    // #region panels/collaboration/discussions-3
    public function hasDiscussions(): bool
    {
        return true;
    }
    // #endregion panels/collaboration/discussions-3
}
