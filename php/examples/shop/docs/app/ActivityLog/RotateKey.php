<?php

declare(strict_types=1);

namespace Docs\ActivityLog;

use App\Models\Order;
use App\Services\CarrierKeys;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\Input;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class RotateKey extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'update';
    }

    // #region resources/activity-log/secret
    public function handle(Model $record, Input $input): ActionResult
    {
        [$old, $new] = CarrierKeys::rotate($record);
        $this->changed(ActionChange::make('carrier_key', 'Carrier key', $old, $new)->secret());

        return ActionResult::success('Key rotated.');
    }
    // #endregion resources/activity-log/secret
}
