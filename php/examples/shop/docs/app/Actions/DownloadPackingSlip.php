<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/results/3
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Order> */
final class DownloadPackingSlip extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Packing slip')->icon(Icon::Download)->downloads();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $items = $record->items()->with('product')->get();

        return ActionResult::download(response()->streamDownload(function () use ($record, $items): void {
            echo "Order,{$record->number}\nShip to,{$record->shipping_country}\n\nQuantity,SKU\n";
            foreach ($items as $item) {
                echo "{$item->quantity},{$item->product?->sku}\n";
            }
        }, "packing-slip-{$record->number}.csv", ['Content-Type' => 'text/csv']));
    }
}
// #endregion actions/results/3
