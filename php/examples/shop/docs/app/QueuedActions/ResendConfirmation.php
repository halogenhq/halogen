<?php

declare(strict_types=1);

namespace Docs\QueuedActions;

// #region actions/queued-actions/rate-limits-1
use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;

/** @extends Action<Order> */
final class ResendConfirmation extends Action
{
    protected string $model = Order::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->icon(Icon::MailCheck)
            ->rateLimit(Limit::perHour(3))
            ->rateLimitedNotificationUsing(fn (int $seconds): Notification => self::tooSoon((int) ceil($seconds / 60)));
    }

    public static function tooSoon(int $minutes): Notification
    {
        return Notification::make('Three confirmations an hour')
            ->body("Resend this one in {$minutes} minutes.")
            ->status(Status::Warning);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        if ($record->customer === null) {
            return ActionResult::danger('This order has no customer to write to.');
        }
        Mail::to($record->customer->email)->queue(new OrderConfirmation($record));

        return ActionResult::success("Confirmation sent to {$record->customer->email}.");
    }
}
// #endregion actions/queued-actions/rate-limits-1
