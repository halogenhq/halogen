<?php

declare(strict_types=1);

namespace Docs\Queued\RateLimits;

// #region actions/queued-actions/rate-limits-1
use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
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
        return $action->icon(Icon::MailCheck)
            ->rateLimit(Limit::perHour(3))
            ->rateLimitedNotificationUsing(fn (int $seconds): Notification => Notification::make('Three confirmations an hour')
                ->body('Resend this one in '.(int) ceil($seconds / 60).' minutes.')
                ->status(Status::Warning));
    }

    public function handle(Order $order): ActionResult
    {
        if ($order->customer === null) {
            return ActionResult::danger('This order has no customer to write to.');
        }
        Mail::to($order->customer->email)->queue(new OrderConfirmation($order));

        return ActionResult::success("Confirmation sent to {$order->customer->email}.");
    }
}
// #endregion actions/queued-actions/rate-limits-1
