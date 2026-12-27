<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/results/download-selection
use App\Models\Order;
use Halogen\Action\ActionResult;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Collection;

/** @extends BulkCollectionAction<Order, NoInput> */
final class DownloadPickingList extends BulkCollectionAction
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Picking list')->icon(Icon::Download)->downloads();
    }

    /** @param Collection<int, Order> $records */
    public function handle(Collection $records): ActionResult
    {
        $orders = $records->load('items.product');
        if ($orders->every(fn (Order $order): bool => $order->items->isEmpty())) {
            return ActionResult::danger('These orders have no items.');
        }

        return ActionResult::download(response()->streamDownload(function () use ($orders): void {
            echo "Order,SKU,Quantity\n";
            foreach ($orders as $order) {
                foreach ($order->items as $item) {
                    echo "{$order->number},{$item->product?->sku},{$item->quantity}\n";
                }
            }
        }, 'picking-list.csv', ['Content-Type' => 'text/csv']));
    }
}
// #endregion actions/results/download-selection
