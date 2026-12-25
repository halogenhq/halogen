<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Mail;

/** @extends Action<Order> */
final class ResendConfirmation extends Action
{
    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::MailCheck);
    }

    public function handle(Order $order): ActionResult
    {
        Mail::to($order->customer?->email)->queue(new OrderConfirmation($order));

        return ActionResult::success('Confirmation sent.');
    }
}
