<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/index/call-a-service
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Illuminate\Support\Facades\Http;

/** @extends Action<Order> */
final class BookPickup extends Action
{
    public function ability(): string
    {
        return 'ship';
    }

    public function definition(Definition $action): Definition
    {
        return $action->withoutDatabaseTransactions();
    }

    public function handle(Order $order): ActionResult
    {
        // The carrier may take seconds to answer.
        $reference = Http::post('https://carrier.example/pickups', ['order' => $order->number])->throw()->body();
        $order->forceFill(['status' => OrderStatus::Processing, 'notes' => "Pickup {$reference}"])->save();

        return ActionResult::success('Pickup booked.');
    }
}
// #endregion actions/index/call-a-service
