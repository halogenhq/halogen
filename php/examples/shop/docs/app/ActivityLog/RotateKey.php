<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Order;
use App\Services\CarrierKeys;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;

/** @extends Action<Order> */
final class RotateKey extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    // #region resources/activity-log/secret
    public function handle(Order $order): ActionResult
    {
        [$old, $new] = CarrierKeys::rotate($order);
        $this->changed(ActionChange::make('carrier_key', 'Carrier key', $old, $new)->secret());

        return ActionResult::success('Key rotated.');
    }
    // #endregion resources/activity-log/secret
}
