<?php

declare(strict_types=1);

namespace Docs\Collaboration\Assistant;

use Docs\Collaboration\OrderResource as DiscussedOrders;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;

final class OrderResource extends DiscussedOrders
{
    // #region panels/collaboration/assistant
    public function ai(Columns $order): AiAccess
    {
        return AiAccess::read()->discussionFields([$order->status, $order->shipping_country]);
    }
    // #endregion panels/collaboration/assistant
}
