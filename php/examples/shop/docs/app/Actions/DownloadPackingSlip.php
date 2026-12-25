<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/results/3
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;

/** @extends Action<Order> */
final class DownloadPackingSlip extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Packing slip')->icon(Icon::Download)->downloads();
    }

    public function handle(Order $order): ActionResult
    {
        $items = $order->items()->with('product')->get();

        return ActionResult::download(response()->streamDownload(function () use ($order, $items): void {
            echo "Order,{$order->number}\nShip to,{$order->shipping_country}\n\nQuantity,SKU\n";
            foreach ($items as $item) {
                echo "{$item->quantity},{$item->product?->sku}\n";
            }
        }, "packing-slip-{$order->number}.csv", ['Content-Type' => 'text/csv']));
    }
}
// #endregion actions/results/3
