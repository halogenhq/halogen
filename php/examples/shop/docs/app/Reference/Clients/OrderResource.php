<?php

declare(strict_types=1);

namespace Docs\Reference\Clients;

use App\Admin;
use App\Admin\Actions\MarkAsShipped;
use Halogen\Ai\AiAccess;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;

final class OrderResource extends Admin\OrderResource
{
    // #region resources/definition/3
    public function ai(Columns $order): AiAccess
    {
        return AiAccess::read()
            ->action(MarkAsShipped::class)
            ->withoutFields([$order->notes])
            ->description('The shop\'s orders, which the team ships.');
    }

    public function api(Columns $order): ApiAccess
    {
        return ApiAccess::read()->withoutFields([$order->notes]);
    }
    // #endregion resources/definition/3
}
