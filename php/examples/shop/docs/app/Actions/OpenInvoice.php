<?php

declare(strict_types=1);

namespace Docs\Actions;

// #region actions/results/open-file
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Storage;

/** @extends Action<Order> */
final class OpenInvoice extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Invoice')->icon(Icon::FileText)->openable();
    }

    public function handle(Order $order): ActionResult
    {
        $invoice = "invoices/{$order->number}.pdf";
        if (Storage::disk('local')->missing($invoice)) {
            return ActionResult::danger('This order has no invoice yet.');
        }

        return ActionResult::download(Storage::disk('local')->download($invoice, "invoice-{$order->number}.pdf"));
    }
}
// #endregion actions/results/open-file
