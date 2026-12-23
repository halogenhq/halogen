<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Admin;
use App\Admin\Actions\MarkAsShipped;
use App\Admin\Actions\MarkSelectedAsShipped;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;

final class OrderResource extends Admin\OrderResource
{
    // #region integrations/http-api/3
    public function api(Columns $order): ApiAccess
    {
        return ApiAccess::read()
            ->update()
            ->action(MarkAsShipped::class)
            ->bulkAction(MarkSelectedAsShipped::class)
            ->withoutFields([$order->user_id])
            ->description("The customers' orders, which the warehouse ships.");
    }
    // #endregion integrations/http-api/3
}
